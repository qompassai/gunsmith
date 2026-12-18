#!/usr/bin/env python3
"""Render a synthetic photogrammetry photo set of an estate character GLB.

Orbit rings with a procedural speckle material override (projected-speckle
analogue: flat toon surfaces starve SfM feature extraction) plus a textured
ground disc for camera-solve anchoring. Renders only; subject file untouched.

Usage (Blender official, headless):
  blender -b --factory-startup -noaudio --python render_photos.py -- \
      SUBJECT.glb OUTDIR [NVIEWS_PER_RING]
Writes photos/img_NNN.png + photo_meta.json (camera ground truth per view).
"""
import bpy, json, math, os, sys
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:]
subject, outdir = argv[0], argv[1]
per_ring = int(argv[2]) if len(argv) > 2 else 24
os.makedirs(outdir, exist_ok=True)

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=subject)

# --- speckle material override (world-space noise so features stick to form)
def speckle_mat(name, scale, contrast_lo=0.25):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    tex = nt.nodes.new("ShaderNodeTexCoord")
    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = scale
    noise.inputs["Detail"].default_value = 6.0
    noise.inputs["Roughness"].default_value = 0.9
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].position = contrast_lo
    ramp.color_ramp.elements[0].color = (0.08, 0.08, 0.09, 1)
    ramp.color_ramp.elements[1].position = 0.75
    ramp.color_ramp.elements[1].color = (0.95, 0.93, 0.9, 1)
    nt.links.new(tex.outputs["Object"], noise.inputs["Vector"])
    nt.links.new(noise.outputs["Fac"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.85
    return m

char_mat = speckle_mat("scan_speckle_char", 14.0)
ground_mat = speckle_mat("scan_speckle_ground", 3.0, 0.35)

meshes = [o for o in bpy.context.scene.objects if o.type == "MESH"]
for o in meshes:
    o.data.materials.clear()
    o.data.materials.append(char_mat)

# bounds / centre from all meshes
mins = Vector((1e9,) * 3); maxs = Vector((-1e9,) * 3)
for o in meshes:
    for c in o.bound_box:
        w = o.matrix_world @ Vector(c)
        mins = Vector(map(min, mins, w)); maxs = Vector(map(max, maxs, w))
centre = (mins + maxs) / 2
height = maxs.z - mins.z
radius = max(maxs.x - mins.x, maxs.y - mins.y)

bpy.ops.mesh.primitive_circle_add(vertices=96, radius=radius * 2.6,
                                  fill_type="NGON", location=(centre.x, centre.y, mins.z - 0.001))
gnd = bpy.context.active_object
gnd.data.materials.append(ground_mat)

# lights: three soft suns so every azimuth is lit (scan-stage analogue)
for az, energy in ((20, 3.0), (140, 2.2), (260, 2.2)):
    bpy.ops.object.light_add(type="SUN", rotation=(math.radians(55), 0, math.radians(az)))
    bpy.context.active_object.data.energy = energy
    bpy.context.active_object.data.angle = 0.6

cam_data = bpy.data.cameras.new("scan_cam")
cam_data.lens = 50; cam_data.sensor_width = 36
cam = bpy.data.objects.new("scan_cam", cam_data)
bpy.context.scene.collection.objects.link(cam)
bpy.context.scene.camera = cam

target = Vector((centre.x, centre.y, centre.z))
dist = height * 1.55
scene = bpy.context.scene
scene.render.engine = "BLENDER_EEVEE"
scene.render.resolution_x = 900; scene.render.resolution_y = 1100
scene.render.image_settings.file_format = "PNG"
scene.render.film_transparent = False
scene.world = bpy.data.worlds.new("scan_world") if not bpy.data.worlds else bpy.data.worlds[0]
scene.world.use_nodes = True
scene.world.node_tree.nodes["Background"].inputs[0].default_value = (0.35, 0.36, 0.38, 1)
scene.world.node_tree.nodes["Background"].inputs[1].default_value = 1.0

views = []
rings = [(8, per_ring), (32, per_ring), (58, max(8, per_ring // 2))]
idx = 0
for elev_deg, n in rings:
    for i in range(n):
        az = 360.0 * i / n
        el = math.radians(elev_deg); a = math.radians(az)
        pos = target + Vector((dist * math.cos(el) * math.cos(a),
                               dist * math.cos(el) * math.sin(a),
                               dist * math.sin(el)))
        cam.location = pos
        d = target - pos
        cam.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
        fn = f"img_{idx:03d}.png"
        scene.render.filepath = os.path.join(outdir, fn)
        bpy.ops.render.render(write_still=True)
        views.append({"file": fn, "elev_deg": elev_deg, "az_deg": az,
                      "cam_pos": [round(v, 4) for v in pos],
                      "target": [round(v, 4) for v in target], "dist": round(dist, 4)})
        idx += 1
        print(f"SCANWRAP_RENDER {idx}/{sum(n for _, n in rings)}", flush=True)

meta = {"subject": subject, "n_views": idx, "centre": list(centre),
        "height": height, "views": views,
        "renderer": "Blender 5.3.0 official, Eevee, 900x1100, 50mm/36mm sensor, speckle override"}
with open(os.path.join(outdir, "..", "photo_meta.json"), "w") as f:
    json.dump(meta, f, indent=1)
print("SCANWRAP_RENDER_DONE", idx)
