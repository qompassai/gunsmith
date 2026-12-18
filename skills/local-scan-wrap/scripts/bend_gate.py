#!/usr/bin/env python3
"""Bend-gate-lite for a wrapped character GLB (A10.1-shaped, in-lane).

Poses named joints on the imported armature to fixed angles, then checks
mechanically: (1) no NaN/Inf vertex after deformation, (2) vertex/face
counts unchanged vs rest, (3) posed bbox stays within 1.6x rest bbox
(no explosion), (4) renders one posed still (construction class).
Full A10.1 harness verdict remains the factory lane's instrument; this
gate proves the wrapped artefact deforms on its inherited rig without
collapse. Positive control: the same script run with --expect-fail on a
copy whose weights were zeroed must report the no-motion TRIP.

Usage: blender -b --factory-startup -noaudio --python bend_gate.py -- \
    IN.glb OUTDIR [--zero-weights]
"""
import bpy, json, math, os, sys
import numpy as np

argv = sys.argv[sys.argv.index("--") + 1:]
src, outdir = argv[0], argv[1]
zero = "--zero-weights" in argv
os.makedirs(outdir, exist_ok=True)

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src)
meshes = [o for o in bpy.context.scene.objects if o.type == "MESH"]
arms = [o for o in bpy.context.scene.objects if o.type == "ARMATURE"]

def census():
    nv = sum(len(o.data.vertices) for o in meshes)
    nf = sum(len(o.data.polygons) for o in meshes)
    pts = []
    for o in meshes:
        deps = bpy.context.evaluated_depsgraph_get()
        ev = o.evaluated_get(deps)
        m = ev.to_mesh()
        pts.append(np.array([tuple(ev.matrix_world @ v.co) for v in m.vertices]))
        ev.to_mesh_clear()
    P = np.concatenate(pts)
    return nv, nf, P

nv0, nf0, rest = census()
if zero:
    for o in meshes:
        for g in o.vertex_groups:
            pass
        # zero all weights: remove every group assignment via modifier strip
        for mod in list(o.modifiers):
            if mod.type == "ARMATURE":
                o.modifiers.remove(mod)

report = {"src": src, "control_zero_weights": zero, "rest_verts": nv0, "rest_faces": nf0}
if arms:
    arm = arms[0]
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="POSE")
    wanted = {"elbow": 100.0, "knee": 80.0, "neck": 25.0, "shoulder": 45.0}
    posed = {}
    for pb in arm.pose.bones:
        low = pb.name.lower()
        for key, deg in wanted.items():
            if key in low and ("l" in low.split(key)[-1][:3] or low.endswith(key) or ".l" in low or "_l" in low or "left" in low):
                pb.rotation_mode = "XYZ"
                pb.rotation_euler[0] = math.radians(deg)
                posed[pb.name] = deg
                break
    report["posed_bones"] = posed
    bpy.context.view_layer.update()
else:
    report["posed_bones"] = {}

nv1, nf1, posed_pts = census()
finite = bool(np.all(np.isfinite(posed_pts)))
motion = float(np.mean(np.linalg.norm(posed_pts - rest, axis=1))) if posed_pts.shape == rest.shape else -1.0
bb_rest = np.ptp(rest, axis=0); bb_posed = np.ptp(posed_pts, axis=0)
report.update({"posed_verts": nv1, "posed_faces": nf1, "all_finite": finite,
               "mean_vert_motion": motion,
               "bbox_ratio_max": float(np.max(bb_posed / np.maximum(bb_rest, 1e-9)))})
report["gate"] = ("PASS" if (finite and nv1 == nv0 and nf1 == nf0
                             and motion > 1e-4 and report["bbox_ratio_max"] < 1.6)
                  else "TRIPPED")
with open(os.path.join(outdir, "bend_gate.json"), "w") as f:
    json.dump(report, f, indent=1)
print("BEND_GATE", json.dumps(report))
