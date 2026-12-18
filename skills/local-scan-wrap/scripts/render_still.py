#!/usr/bin/env python3
"""Render one construction-class still of a character GLB (front 3/4).

Usage: blender -b --factory-startup -noaudio --python render_still.py -- \
    IN.glb OUT.png
"""
import bpy, math, os, sys
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:]
src, out = argv[0], argv[1]

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src)
meshes = [o for o in bpy.context.scene.objects if o.type == "MESH"]
mins = Vector((1e9,) * 3); maxs = Vector((-1e9,) * 3)
for o in meshes:
    for c in o.bound_box:
        w = o.matrix_world @ Vector(c)
        mins = Vector(map(min, mins, w)); maxs = Vector(map(max, maxs, w))
centre = (mins + maxs) / 2
height = maxs.z - mins.z

for az, energy in ((20, 3.0), (140, 2.2), (260, 2.2)):
    bpy.ops.object.light_add(type="SUN", rotation=(math.radians(55), 0, math.radians(az)))
    bpy.context.active_object.data.energy = energy
    bpy.context.active_object.data.angle = 0.6

cam_data = bpy.data.cameras.new("still_cam")
cam_data.lens = 50; cam_data.sensor_width = 36
cam = bpy.data.objects.new("still_cam", cam_data)
bpy.context.scene.collection.objects.link(cam)
bpy.context.scene.camera = cam
target = Vector((centre.x, centre.y, centre.z))
dist = height * 1.55
a = math.radians(35); el = math.radians(10)
pos = target + Vector((dist * math.cos(el) * math.cos(a),
                       dist * math.cos(el) * math.sin(a),
                       dist * math.sin(el)))
cam.location = pos
cam.rotation_euler = (target - pos).to_track_quat("-Z", "Y").to_euler()

scene = bpy.context.scene
scene.render.engine = "BLENDER_EEVEE"
scene.render.resolution_x = 600; scene.render.resolution_y = 800
scene.render.image_settings.file_format = "PNG"
scene.world = bpy.data.worlds.new("w") if not bpy.data.worlds else bpy.data.worlds[0]
scene.world.use_nodes = True
scene.world.node_tree.nodes["Background"].inputs[0].default_value = (0.35, 0.36, 0.38, 1)
scene.render.filepath = out
bpy.ops.render.render(write_still=True)
print("STILL_DONE", out)
