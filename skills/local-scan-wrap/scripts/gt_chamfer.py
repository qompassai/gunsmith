#!/usr/bin/env python3
"""Symmetric Chamfer between two meshes (wrapped result vs ground truth).

Mechanical count only: KD-tree nearest distances on a fixed-seed sample,
same convention as wrap.py. Both inputs are assumed to share a frame
(the wrapped artefact inherits the basemesh frame; the ground-truth
subject was rendered from that same factory frame family — height and
centroid are reported so a frame mismatch is visible, not hidden).

Usage: blender -b --factory-startup -noaudio --python gt_chamfer.py -- \
    A.glb B.glb OUT.json
"""
import bpy, json, sys
import numpy as np
from mathutils import kdtree as mkdtree

argv = sys.argv[sys.argv.index("--") + 1:]
A, B, OUT = argv[0], argv[1], argv[2]
rng = np.random.default_rng(20261204)

def load(path):
    before = set(bpy.data.objects)
    if path.lower().endswith((".glb", ".gltf")):
        bpy.ops.import_scene.gltf(filepath=path)
    else:
        bpy.ops.wm.obj_import(filepath=path)
    return [o for o in bpy.data.objects if o not in before and o.type == "MESH"]

def verts(objs):
    return np.concatenate([np.array([tuple(o.matrix_world @ v.co)
                                     for v in o.data.vertices], dtype=np.float64)
                           for o in objs])

def build_kd(points):
    kd = mkdtree.KDTree(len(points))
    for i, p in enumerate(points):
        kd.insert(p, i)
    kd.balance()
    return kd

def nearest(kd, queries):
    d = np.empty(len(queries))
    for i, q in enumerate(queries):
        _, _, dist = kd.find(q)
        d[i] = dist
    return d

bpy.ops.wm.read_factory_settings(use_empty=True)
pa = verts(load(A))
objs_b = load(B)
pb = verts(objs_b)
ka, kb = build_kd(pa), build_kd(pb)

def one_way(kd, pts, sample=20000):
    idx = rng.choice(len(pts), size=min(sample, len(pts)), replace=False)
    d = nearest(kd, pts[idx])
    return float(np.mean(d)), float(np.sqrt(np.mean(d ** 2))), float(np.percentile(d, 95))

ab = one_way(kb, pa); ba = one_way(ka, pb)
rep = {"a": A, "b": B,
       "a_verts": int(len(pa)), "b_verts": int(len(pb)),
       "a_height": float(np.ptp(pa[:, 2])), "b_height": float(np.ptp(pb[:, 2])),
       "a_centroid": [float(x) for x in pa.mean(axis=0)],
       "b_centroid": [float(x) for x in pb.mean(axis=0)],
       "mean_a_to_b": ab[0], "rms_a_to_b": ab[1], "p95_a_to_b": ab[2],
       "mean_b_to_a": ba[0], "rms_b_to_a": ba[1], "p95_b_to_a": ba[2],
       "sym_mean": 0.5 * (ab[0] + ba[0])}
with open(OUT, "w") as f:
    json.dump(rep, f, indent=1)
print("GT_CHAMFER", json.dumps(rep))
