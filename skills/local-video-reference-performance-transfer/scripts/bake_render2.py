#!/usr/bin/env python3
"""Bake + render v2: toon presentation per RESEARCH.md section 4.

Keys the computed pose (all clip-driven joints) + face morph weights
onto the character, validates posed joint positions against the
numpy FK targets, and renders with an estate toon material set
built from the hoyo_toon spec (MMDX12 study), NOT copied nodes:

  - material classes by name: face (Skin on the body mesh, Lip,
    Brow, Lash), eye (Sclera, Iris, Pupil, Heart), hair (Hair),
    body (everything else);
  - two-step half-Lambert ramp (soft ~0.1 transition) via
    Diffuse -> ShaderToRGB -> ramp, warm rosy shadow tint;
  - NO self-shadowing: the sun casts no shadows; shading is from
    light direction only;
  - face shadow = GEOMETRIC SWEEP (no painted SDF): a boundary in
    armature space whose normal is the head bone's anatomical right
    vector and whose offset tracks the head-space light azimuth —
    R (right vector) and T (threshold) are scalar node values
    keyframed from the posed head bone every 2 frames;
  - eyes keep a lit floor (readable in shadow); hair gets a stepped
    specular band; rim is an in-shader Fresnel on non-face classes
    (the game's compositing rim is the documented alternative —
    backlog, see the record).

Usage: blender -b --factory-startup -noaudio --python
  bake_render2.py -- --char CHAR.json --keys KEYS.json --fk FK.json
  --out DIR [--validate-only|--render|--stills 30,415,...|--probe|
             --sweep-test]
"""
import json
import math
import os
import sys

import bpy
import numpy as np
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:]


def arg(name, default=None):
    return argv[argv.index(name) + 1] if name in argv else default


CHAR = json.load(open(arg("--char")))
KEYS = json.load(open(arg("--keys")))
FK = json.load(open(arg("--fk")))
OUT = arg("--out")
os.makedirs(OUT, exist_ok=True)
GLB = CHAR["glb"]
CAMCFG = CHAR["camera"]
MODE = ("orbit" if "--orbit" in argv else
        "overview" if "--overview" in argv else
        "probe" if "--probe" in argv else
        "sweep-test" if "--sweep-test" in argv else
        "stills" if "--stills" in argv else
        "render" if "--render" in argv else "validate")

P = np.array(FK["P"])
NFRAMES = KEYS["frames"]
JOINTS = list(KEYS["joints"].keys())
FACE = KEYS.get("face", {})

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=GLB)
arm = next(o for o in bpy.data.objects if o.type == "ARMATURE")
meshes = [o for o in bpy.data.objects if o.type == "MESH"]

# ---------------- toon materials ----------------
SHADOW_TINT = (0.64, 0.50, 0.49)     # warm rosy shadow multiplier
RIM_COL = (0.85, 0.92, 1.0)
FACE_MATS = {"Lip", "Brow", "Lash"}
EYE_MATS = {"Sclera", "Iris", "Pupil", "Heart"}
sweep_nodes = {}   # material -> (rx, ry, rz, t value nodes)


def mesh_vc_name(mesh_obj):
    attrs = [a.name for a in mesh_obj.data.color_attributes]
    if "COLOR_2" in attrs:
        return "COLOR_2"
    return next((a for a in attrs if "2" in a),
                attrs[-1] if attrs else None)


def base_color_nodes(nt, mat, orig_image, vc_name, cls):
    # Only the hair class keeps an image texture (its atlas). Every
    # other material's imported tree carries the shared vc RAMP in
    # a texture slot — that ramp is an encoding, not an albedo
    # (the v1 finding); the authored tint is the vertex colour.
    if cls == "hair" and orig_image is not None:
        tex = nt.nodes.new("ShaderNodeTexImage")
        tex.image = orig_image
        return tex.outputs["Color"]
    vc = nt.nodes.new("ShaderNodeVertexColor")
    vc.layer_name = vc_name
    return vc.outputs["Color"]


def ramp_multiplier(nt, factor_node_out):
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].position = 0.42
    ramp.color_ramp.elements[0].color = (*SHADOW_TINT, 1.0)
    ramp.color_ramp.elements[1].position = 0.55
    ramp.color_ramp.elements[1].color = (1.0, 1.0, 1.0, 1.0)
    nt.links.new(factor_node_out, ramp.inputs["Fac"])
    return ramp.outputs["Color"]


def ndotl_factor(nt):
    diff = nt.nodes.new("ShaderNodeBsdfDiffuse")
    diff.inputs["Color"].default_value = (1, 1, 1, 1)
    diff.inputs["Roughness"].default_value = 1.0
    s2r = nt.nodes.new("ShaderNodeShaderToRGB")
    nt.links.new(diff.outputs["BSDF"], s2r.inputs["Shader"])
    sep = nt.nodes.new("ShaderNodeSeparateColor")
    sep.mode = "RGB"
    nt.links.new(s2r.outputs["Color"], sep.inputs["Color"])
    return sep.outputs["Red"]


def vmath(nt, op, a, b):
    n = nt.nodes.new("ShaderNodeVectorMath")
    n.operation = op
    nt.links.new(a, n.inputs[0])
    nt.links.new(b, n.inputs[1])
    return n.outputs[0]


def smath(nt, op, a, bval=None, blink=None):
    n = nt.nodes.new("ShaderNodeMath")
    n.operation = op
    if isinstance(a, (int, float)):
        n.inputs[0].default_value = a
    else:
        nt.links.new(a, n.inputs[0])
    if blink is not None:
        nt.links.new(blink, n.inputs[1])
    elif bval is not None:
        n.inputs[1].default_value = bval
    return n.outputs[0]


def const_rgb(nt, rgb):
    n = nt.nodes.new("ShaderNodeRGB")
    n.outputs[0].default_value = (*rgb, 1.0)
    return n.outputs[0]


def build_toon(mat, cls, vc_name):
    orig_image = None
    if mat.use_nodes:
        # Walk from the Principled Base Color back through Mix nodes
        # to the albedo texture; prefer an *Atlas* image. Picking the
        # first TEX_IMAGE in node order can grab a mask/data texture
        # (measured: Hair's Image_3 mask made her hair render white).
        princ = next((n for n in mat.node_tree.nodes
                      if n.type == "BSDF_PRINCIPLED"), None)
        cands = []
        if princ is not None:
            # Estate fleet materials carry their painted albedo in
            # the EMISSION texture (Base Color is a vc/default Mix) —
            # walk both inputs (measured on Wrenna's Hair material).
            stack = [princ.inputs["Base Color"],
                     princ.inputs["Emission Color"]]
            seen = set()
            while stack:
                sock = stack.pop()
                for lk in sock.links:
                    fn = lk.from_node
                    if id(fn) in seen:
                        continue
                    seen.add(id(fn))
                    if fn.type == "TEX_IMAGE" and fn.image:
                        cands.append(fn.image)
                    else:
                        stack.extend(fn.inputs)
        if cands:
            orig_image = next((im for im in cands
                               if "atlas" in im.name.lower()),
                              cands[0])
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    base = base_color_nodes(nt, mat, orig_image, vc_name, cls)
    if cls == "face":
        tc = nt.nodes.new("ShaderNodeTexCoord")
        tc.object = arm
        sep = nt.nodes.new("ShaderNodeSeparateXYZ")
        nt.links.new(tc.outputs["Object"], sep.inputs["Vector"])
        vals = {}
        terms = []
        for axis in ("X", "Y", "Z"):
            v = nt.nodes.new("ShaderNodeValue")
            v.name = "Sweep" + axis
            terms.append(smath(nt, "MULTIPLY", sep.outputs[axis],
                               blink=v.outputs[0]))
            vals[axis] = v
        dot = smath(nt, "ADD", terms[0], blink=terms[1])
        dot = smath(nt, "ADD", dot, blink=terms[2])
        tv = nt.nodes.new("ShaderNodeValue")
        tv.name = "SweepT"
        sub = smath(nt, "SUBTRACT", dot, blink=tv.outputs[0])
        mr = nt.nodes.new("ShaderNodeMapRange")
        mr.inputs["From Min"].default_value = -0.012
        mr.inputs["From Max"].default_value = 0.012
        mr.inputs["To Min"].default_value = 0.0
        mr.inputs["To Max"].default_value = 1.0
        mr.clamp = True
        nt.links.new(sub, mr.inputs["Value"])
        nd = ndotl_factor(nt)
        fac = smath(nt, "ADD",
                    smath(nt, "MULTIPLY", mr.outputs["Result"], 0.78),
                    blink=smath(nt, "MULTIPLY", nd, 0.22))
        mult = ramp_multiplier(nt, fac)
        sweep_nodes[mat.name] = (vals["X"], vals["Y"], vals["Z"], tv)
    elif cls == "eye":
        nd = ndotl_factor(nt)
        fac = smath(nt, "ADD", smath(nt, "MULTIPLY", nd, 0.45), 0.55)
        mult = ramp_multiplier(nt, fac)
    else:
        mult = ramp_multiplier(nt, ndotl_factor(nt))
    result = vmath(nt, "MULTIPLY", base, mult)
    if cls == "hair":
        glo = nt.nodes.new("ShaderNodeBsdfGlossy")
        glo.inputs["Roughness"].default_value = 0.35
        s2r = nt.nodes.new("ShaderNodeShaderToRGB")
        nt.links.new(glo.outputs["BSDF"], s2r.inputs["Shader"])
        band = nt.nodes.new("ShaderNodeValToRGB")
        band.color_ramp.elements[0].position = 0.45
        band.color_ramp.elements[0].color = (0, 0, 0, 1)
        band.color_ramp.elements[1].position = 0.55
        band.color_ramp.elements[1].color = (0.38, 0.38, 0.38, 1)
        sep = nt.nodes.new("ShaderNodeSeparateColor")
        sep.mode = "RGB"
        nt.links.new(s2r.outputs["Color"], sep.inputs["Color"])
        nt.links.new(sep.outputs["Red"], band.inputs["Fac"])
        result = vmath(nt, "ADD", result, band.outputs["Color"])
    if cls != "face":
        fres = nt.nodes.new("ShaderNodeFresnel")
        fres.inputs["IOR"].default_value = 1.45
        fp = smath(nt, "POWER", fres.outputs["Fac"], 3.0)
        sc = smath(nt, "MULTIPLY", fp,
                   0.38 if cls == "hair" else 0.30)
        comb = nt.nodes.new("ShaderNodeCombineColor")
        comb.mode = "RGB"
        for ch in ("Red", "Green", "Blue"):
            nt.links.new(sc, comb.inputs[ch])
        rim = vmath(nt, "MULTIPLY", comb.outputs["Color"],
                    const_rgb(nt, RIM_COL))
        result = vmath(nt, "ADD", result, rim)
    emi = nt.nodes.new("ShaderNodeEmission")
    nt.links.new(result, emi.inputs["Color"])
    emi.inputs["Strength"].default_value = 1.0
    nt.links.new(emi.outputs["Emission"], out.inputs["Surface"])
    return mat


# material classes; the body mesh's Skin slot gets a face-class
# copy. Materials are built per (mesh, slot): a shared material
# name across meshes still gets one build per mesh, because the
# vertex-colour attribute choice is per-mesh data (v1 discipline).
body_obj = next(o for o in meshes if o.name == "Wrenna_Body")
for slot in body_obj.material_slots:
    if slot.material and slot.material.name == "Skin":
        slot.material = slot.material.copy()
        slot.material.name = "Skin_Face"
done = {}
for o in meshes:
    vc_name = mesh_vc_name(o)
    for slot in o.material_slots:
        m = slot.material
        if m is None:
            continue
        if m.name == "Skin_Face" or m.name in FACE_MATS:
            cls = "face"
        elif m.name in EYE_MATS:
            cls = "eye"
        elif m.name == "Hair":
            cls = "hair"
        else:
            cls = "body"
        slot.material = m.copy()
        build_toon(slot.material, cls, vc_name)
        done.setdefault(m.name, cls)
print("toon materials:", done)

# ---------------- keying ----------------
arm.animation_data_create()
act = bpy.data.actions.new("bake-v2")
arm.animation_data.action = act


def set_fcurve(datablock, data_path, index, values, frames):
    """Blender 5.x: the action must be assigned to the datablock
    first; fcurve_ensure_for_datablock then creates the layered
    action plumbing (layer/strip/slot/channelbag) as needed."""
    act = datablock.animation_data.action
    fc = act.fcurve_ensure_for_datablock(datablock,
                                         data_path=data_path,
                                         index=index)
    fc.keyframe_points.add(count=len(frames))
    co = np.empty(2 * len(frames), dtype=np.float32)
    co[0::2] = frames
    co[1::2] = values
    fc.keyframe_points.foreach_set("co", co)
    return fc


frames = list(range(1, NFRAMES + 1))
for name, qs in KEYS["joints"].items():
    pb = arm.pose.bones[name]
    pb.rotation_mode = "QUATERNION"
    arr = np.array(qs, dtype=np.float64)     # (N, 4) wxyz
    for idx in range(4):
        set_fcurve(arm, f'pose.bones["{name}"].rotation_quaternion',
                   idx, arr[:, idx].astype(np.float32), frames)
hips = arm.pose.bones["mixamorig:Hips"]
hloc = np.array(KEYS["hips_loc"], dtype=np.float64)
for idx in range(3):
    set_fcurve(arm, 'pose.bones["mixamorig:Hips"].location', idx,
               hloc[:, idx].astype(np.float32), frames)

# face shape keys on every mesh that carries them
for o in meshes:
    if not o.data.shape_keys:
        continue
    kb = o.data.shape_keys.key_blocks
    present = [m for m in FACE if m in kb]
    if not present:
        continue
    o.data.shape_keys.animation_data_create()
    sact = bpy.data.actions.new(f"face-{o.name}")
    o.data.shape_keys.animation_data.action = sact
    for m in present:
        set_fcurve(o.data.shape_keys, f'key_blocks["{m}"].value', 0,
                   np.array(FACE[m], dtype=np.float32), frames)
print("keyed joints:", len(KEYS["joints"]), "face morphs:", len(FACE))

scene = bpy.context.scene
scene.frame_start = 1
scene.frame_end = NFRAMES
scene.render.fps = 30
scene.render.fps_base = 1.0

# ---------------- FK validation ----------------
expected = FK["positions"]
test_frames = [0, 90, 200, 320, 470, 560, 640]
worst = {}
for f in test_frames:
    scene.frame_set(f + 1)
    bpy.context.view_layer.update()
    for name in JOINTS:
        pb = arm.pose.bones[name]
        got = np.array(pb.matrix.translation)
        want = P @ np.array(expected[name][f])
        err = float(np.linalg.norm(got - want))
        worst[name] = max(worst.get(name, 0.0), err)
maxerr = max(worst.values())
print("FK VALIDATION max joint error (m):", round(maxerr, 5))
for n, e in sorted(worst.items(), key=lambda kv: -kv[1])[:6]:
    print("  ", n, round(e, 5))
json.dump({"max_err_m": maxerr, "per_joint_max_m": worst,
           "test_frames": test_frames},
          open(os.path.join(OUT, "fk_validation.json"), "w"), indent=1)
if maxerr > 0.02:
    print("FK VALIDATION FAILED (>2 cm)")
    sys.exit(2)
print("FK VALIDATION PASS")
if MODE == "validate":
    sys.exit(0)

# ---------------- stage, lights, camera ----------------
def plain_mat(name, rgb, rough=0.95, emission=0.0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = (*rgb, 1.0)
    bsdf.inputs["Roughness"].default_value = rough
    if emission:
        bsdf.inputs["Emission Color"].default_value = (*rgb, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission
    return m


bpy.ops.mesh.primitive_plane_add(size=30, location=(0, 0, 0))
bpy.context.object.data.materials.append(
    plain_mat("stage_floor", (0.60, 0.70, 0.77)))
bpy.ops.mesh.primitive_plane_add(size=30, location=(0, 4.2, 4.0),
                                 rotation=(math.radians(90), 0, 0))
bpy.context.object.data.materials.append(
    plain_mat("stage_back", (0.76, 0.72, 0.84)))
for i, z in enumerate((1.1, 1.9)):
    bpy.ops.mesh.primitive_plane_add(
        size=1, location=(0.0, 4.15, z),
        rotation=(math.radians(90), 0, 0))
    s = bpy.context.object
    s.scale = (15.0, 0.09, 1.0)
    s.data.materials.append(plain_mat(f"strip{i}", (0.92, 0.95, 0.98),
                                      0.6, emission=0.7))
world = bpy.data.worlds.get("World") or bpy.data.worlds.new("World")
scene.world = world
world.use_nodes = True
world.node_tree.nodes["Background"].inputs[0].default_value = \
    (0.82, 0.85, 0.92, 1.0)
world.node_tree.nodes["Background"].inputs[1].default_value = 0.55

bpy.ops.object.light_add(type="SUN", location=(2.5, -3.5, 4.5),
                         rotation=(math.radians(52), math.radians(8),
                                   math.radians(32)))
sun = bpy.context.object
sun.data.energy = 2.6
sun.data.use_shadow = False          # no self-shadowing (spec 4.1)
# direction TO the light, in armature space (from sun rotation)
SUN_DIR = np.array(sun.matrix_world.to_3x3() @ Vector((0, 0, -1)))
SUN_DIR = SUN_DIR / np.linalg.norm(SUN_DIR)
bpy.ops.object.light_add(type="AREA", location=(-3.0, -2.5, 1.6),
                         rotation=(math.radians(80), 0,
                                   math.radians(-50)))
fill = bpy.context.object
fill.data.energy = 250.0
fill.data.shape = "DISK"
fill.data.size = 3.0
fill.data.use_shadow = False

cam_data = bpy.data.cameras.new("cam")
cam = bpy.data.objects.new("cam", cam_data)
bpy.context.collection.objects.link(cam)
scene.camera = cam
cam_data.angle_y = math.radians(25.5)
TARGET = Vector((0, 0, 0.92))


def cam_pose(loc, tgt):
    d = tgt - loc
    cam.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
    cam.location = loc


def cam_key(fr, loc, tgt):
    cam_pose(loc, tgt)
    cam.keyframe_insert("location", frame=fr)
    cam.keyframe_insert("rotation_euler", frame=fr)


def head_b(f):
    v = P @ np.array(FK["positions"]["mixamorig:Head"][f])
    return Vector((float(v[0]), float(v[1]), float(v[2])))


def head_face(f):
    """Face centre from the POSED head bone in Blender: head origin
    + along-bone (local Y) x 0.11 m. Follows head tilt, unlike a
    fixed world-space offset from the joint origin."""
    scene.frame_set(f + 1)
    bpy.context.view_layer.update()
    M = arm.matrix_world @ arm.pose.bones["mixamorig:Head"].matrix
    up = M.to_3x3() @ Vector((0, 1, 0))
    up.normalize()
    facing = M.to_3x3() @ Vector((0, 0, 1))
    facing.normalize()
    return M.translation + up * 0.11, facing


FULL = CAMCFG["full_dist_m"]
CU = CAMCFG["closeup_dist_m"]
cu0, cu1 = CAMCFG["closeup_frames"]
cam_key(1, Vector((0.0, -FULL, 1.02)), TARGET)
cam_key(CAMCFG["push_start"] + 1, Vector((0.0, -FULL, 1.02)), TARGET)
for cf in (cu0, cu1):
    fc, fa = head_face(cf)
    # Audience-side placement (world -Y, slightly raised): the
    # orbit test at f415 showed facing-axis placement lands inside
    # the hair mass when the solved head is pitched down.
    cam_key(cf + 1, fc + Vector((0.0, -CU, 0.10)), fc)
cam_key(CAMCFG["push_end"] + 1, Vector((0.0, -FULL, 1.02)), TARGET)
cam_key(NFRAMES, Vector((0.0, -FULL, 1.02)), TARGET)

# ---------------- face sweep keyframing ----------------
# Anatomical right of the head, expressed in head-bone local space,
# calibrated at rest so it equals armature +X at rest.
head_pb = arm.pose.bones["mixamorig:Head"]
rest_head = arm.data.bones["mixamorig:Head"].matrix_local.to_3x3()
local_right = rest_head.inverted() @ Vector((1, 0, 0))
local_right.normalize()
SWEEP_HALF = 0.055
sweep_series = []
for f in range(0, NFRAMES, 2):
    scene.frame_set(f + 1)
    bpy.context.view_layer.update()
    M = arm.matrix_world @ head_pb.matrix
    right = M.to_3x3() @ local_right
    right.normalize()
    head_pos = M.translation
    s = float(np.dot(np.array(right), SUN_DIR))
    t_val = float(np.dot(np.array(head_pos), np.array(right))) \
        - s * SWEEP_HALF
    sweep_series.append((f + 1, np.array(right), t_val))
for mat_name, (vx, vy, vz, tv) in sweep_nodes.items():
    mat = bpy.data.materials[mat_name]
    mat.node_tree.animation_data_create()
    mact = bpy.data.actions.new(f"sweep-{mat_name}")
    mat.node_tree.animation_data.action = mact
    frs = [s[0] for s in sweep_series]
    for node, idx in ((vx, 0), (vy, 1), (vz, 2)):
        vals = np.array([s[1][idx] for s in sweep_series],
                        dtype=np.float32)
        set_fcurve(mat.node_tree,
                   f'nodes["{node.name}"].inputs[0].default_value',
                   0, vals, frs)
    set_fcurve(mat.node_tree,
               f'nodes["{tv.name}"].inputs[0].default_value', 0,
               np.array([s[2] for s in sweep_series], dtype=np.float32),
               frs)
print("sweep keyed on", len(sweep_nodes), "materials,",
      len(sweep_series), "samples")

scene.render.engine = "BLENDER_EEVEE"
if hasattr(scene.eevee, "taa_render_samples"):
    scene.eevee.taa_render_samples = 16
scene.render.resolution_x = 720
scene.render.resolution_y = 1280
scene.render.resolution_percentage = 100
scene.render.image_settings.file_format = "PNG"

if MODE == "sweep-test":
    # frame 415 (close-up): three renders with the sweep threshold
    # forced low / as-computed / high — the boundary must visibly
    # sweep across the face, proving the mechanism before the run.
    f = 415
    scene.frame_set(f + 1)
    bpy.context.view_layer.update()
    fc, fa = head_face(f)
    cam_pose(fc - fa * CU + Vector((0.0, 0.0, 0.02)), fc)
    import bisect
    frs = [s[0] for s in sweep_series]
    i = bisect.bisect_left(frs, f + 1)
    i = min(i, len(sweep_series) - 1)
    _, right, t0 = sweep_series[i]
    for mat_name in list(sweep_nodes):
        bpy.data.materials[mat_name].node_tree.animation_data.action = None
    for tag, dtv in (("lit", -0.09), ("mid", 0.0), ("shadow", 0.09)):
        for mat_name, (vx, vy, vz, tv) in sweep_nodes.items():
            vx.outputs[0].default_value = float(right[0])
            vy.outputs[0].default_value = float(right[1])
            vz.outputs[0].default_value = float(right[2])
            tv.outputs[0].default_value = float(t0 + dtv)
        scene.render.filepath = os.path.join(
            OUT, f"sweep_{tag}_{f}")
        bpy.ops.render.render(write_still=True)
    print("SWEEP TEST DONE")
    sys.exit(0)

if MODE == "probe":
    os.makedirs(os.path.join(OUT, "probe"), exist_ok=True)
    # finger-flexion peak frame from the baked keys
    finger_names = [n for n in JOINTS if "Hand" in n
                    and not n.endswith(":Hand")
                    and "HandIndex" not in n or "Hand" in n]
    finger_names = [n for n in JOINTS
                    if ("HandThumb" in n or "HandIndex" in n
                        or "HandMiddle" in n or "HandRing" in n
                        or "HandPinky" in n)]
    dev = np.zeros(NFRAMES)
    for n in finger_names:
        q = np.array(KEYS["joints"][n])   # wxyz
        d = 1.0 - np.abs(q @ q[0])
        dev += d
    fstar = int(np.argmax(dev))
    print("finger flexion peak frame:", fstar)
    for hand in ("LeftHand", "RightHand"):
        jn = f"mixamorig:{hand}"
        for f in (0, fstar):
            scene.frame_set(f + 1)
            bpy.context.view_layer.update()
            v = P @ np.array(FK["positions"][jn][f])
            hv = Vector((float(v[0]), float(v[1]), float(v[2])))
            cam_pose(hv + Vector((0.0, -0.5, 0.12)),
                     hv + Vector((0.0, 0.0, 0.02)))
            scene.render.filepath = os.path.join(
                OUT, "probe", f"hand_{hand}_{f:04d}")
            bpy.ops.render.render(write_still=True)
    # morph solo grid at the close-up frame
    scene.render.resolution_x = 360
    scene.render.resolution_y = 640
    f = 415
    scene.frame_set(f + 1)
    bpy.context.view_layer.update()
    fc, fa = head_face(f)
    cam_pose(fc - fa * CU + Vector((0.0, 0.0, 0.02)), fc)
    for m in sorted(FACE.keys()):
        for o in meshes:
            if not o.data.shape_keys:
                continue
            for kb in o.data.shape_keys.key_blocks:
                if kb.name.startswith("Fac_"):
                    kb.value = 1.0 if kb.name == m else 0.0
        bpy.context.view_layer.update()
        scene.render.filepath = os.path.join(
            OUT, "probe", f"morph_{m}")
        bpy.ops.render.render(write_still=True)
    print("PROBE DONE")
    sys.exit(0)

if MODE == "orbit":
    f = int(argv[argv.index("--orbit") + 1])
    cam.animation_data_clear()
    os.makedirs(os.path.join(OUT, "orbit"), exist_ok=True)
    fc, fa = head_face(f)
    print("ORBIT face:", tuple(round(x, 2) for x in fc),
          "facing:", tuple(round(x, 2) for x in fa))
    import math as _m
    for name, off in (("frontY", Vector((0.0, -CU, 0.02))),
                      ("facing", -fa * CU + Vector((0, 0, 0.02))),
                      ("az45", Vector((CU * 0.68, -CU * 0.68, 0.02))),
                      ("az-45", Vector((-CU * 0.68, -CU * 0.68, 0.02)))):
        scene.frame_set(f + 1)
        bpy.context.view_layer.update()
        cam_pose(fc + off, fc)
        scene.render.filepath = os.path.join(OUT, "orbit",
                                             f"orb_{name}_{f}")
        bpy.ops.render.render(write_still=True)
    print("ORBIT DONE")
    sys.exit(0)

if MODE == "overview":
    os.makedirs(os.path.join(OUT, "overview"), exist_ok=True)
    for fr in (100, 210, 333, 415, 500, 615):
        scene.frame_set(fr + 1)
        bpy.context.view_layer.update()
        cam_pose(Vector((0.0, -FULL, 1.02)), TARGET)
        scene.render.filepath = os.path.join(
            OUT, "overview", f"ov_{fr:04d}")
        bpy.ops.render.render(write_still=True)
    print("OVERVIEW DONE")
    sys.exit(0)

if MODE == "stills":
    want = [int(x) for x in arg("--stills").split(",")]
    os.makedirs(os.path.join(OUT, "stills"), exist_ok=True)
    for fr in want:
        scene.frame_set(fr + 1)
        scene.render.filepath = os.path.join(
            OUT, "stills", f"s_{fr:04d}")
        bpy.ops.render.render(write_still=True)
    print("STILLS DONE")
    sys.exit(0)

# full render
frames_dir = os.path.join(OUT, "frames")
os.makedirs(frames_dir, exist_ok=True)
scene.render.filepath = os.path.join(frames_dir, "f_")
bpy.ops.render.render(animation=True)
print("RENDER DONE")
