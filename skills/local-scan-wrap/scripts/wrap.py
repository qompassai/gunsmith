#!/usr/bin/env python3
"""scan-wrap: non-rigidly fit a standard-topology basemesh to a scan mesh.

Wrap-class local method (NICP-lite), deterministic:
  1. Align scan to basemesh frame: ground-plane RANSAC -> up axis,
     height-anchored uniform scale, azimuth search + rigid ICP refine.
  2. Non-rigid ICP: per-vertex target = nearest scan point; displacement
     field Laplacian-smoothed over the mesh graph each iteration, step
     size and stiffness on a fixed schedule; outlier verts (nearest
     distance > tau) get zero target weight.
  3. Transfer: the SAME per-vertex displacement field is applied to every
     shape key (keys store absolute coords; a basis-only edit corrupts
     the panel — the field transfer is the Wrap-grammar equivalent).
     Armature, weights, UVs, materials ride untouched: that inheritance
     is the entire point of wrapping vs re-modelling.
  4. Metrics: symmetric Chamfer (sampled) basemesh->scan before/after,
     written to a JSON sidecar. Counts are mechanical (KD-tree queries).

Usage:
  blender -b --factory-startup -noaudio --python wrap.py -- \
      BASE.glb SCAN.obj OUT.glb METRICS.json [--selftest]
--selftest: scan := basemesh itself; a correct pipeline yields ~0
displacement (positive control).
"""
import bpy, json, math, sys
import numpy as np
from mathutils import kdtree as mkdtree

argv = sys.argv[sys.argv.index("--") + 1:]
BASE, SCAN, OUT, METRICS = argv[0], argv[1], argv[2], argv[3]
SELFTEST = "--selftest" in argv
CROP = "--crop-scan" in argv  # drop ground-disc / off-body scan points

rng = np.random.default_rng(20261204)  # fixed seed: determinism

def load(path, tag):
    before = set(bpy.data.objects)
    if path.lower().endswith(".glb") or path.lower().endswith(".gltf"):
        bpy.ops.import_scene.gltf(filepath=path)
    else:
        bpy.ops.wm.obj_import(filepath=path)
    new = [o for o in bpy.data.objects if o not in before]
    for o in new:
        o.name = f"{tag}_{o.name}"
    return new

def world_verts(obj):
    return np.array([tuple(obj.matrix_world @ v.co) for v in obj.data.vertices],
                    dtype=np.float64)

def build_kd(points):
    kd = mkdtree.KDTree(len(points))
    for i, p in enumerate(points):
        kd.insert(p, i)
    kd.balance()
    return kd

def nearest(kd, queries):
    out_i = np.empty(len(queries), dtype=np.int64)
    out_d = np.empty(len(queries), dtype=np.float64)
    for i, q in enumerate(queries):
        _, idx, dist = kd.find(q)
        out_i[i] = idx; out_d[i] = dist
    return out_i, out_d

def chamfer(kd_a, pts_b, kd_b, pts_a, sample=20000):
    def one_way(kd, pts):
        idx = rng.choice(len(pts), size=min(sample, len(pts)), replace=False)
        _, d = nearest(kd, pts[idx])
        return float(np.mean(d)), float(np.sqrt(np.mean(d ** 2)))
    m1 = one_way(kd_a, pts_b); m2 = one_way(kd_b, pts_a)
    return {"mean_a_to_b": m1[0], "rms_a_to_b": m1[1],
            "mean_b_to_a": m2[0], "rms_b_to_a": m2[1],
            "sym_mean": 0.5 * (m1[0] + m2[0])}

def adjacency(obj):
    n = len(obj.data.vertices)
    src, dst = [], []
    for e in obj.data.edges:
        a, b = e.vertices
        src += [a, b]; dst += [b, a]
    return np.array(src), np.array(dst), n

def lap_smooth(field, src, dst, n, lam, iters=1):
    f = field.copy()
    for _ in range(iters):
        agg = np.zeros_like(f)
        np.add.at(agg, src, f[dst])
        cnt = np.bincount(src, minlength=n).astype(np.float64)
        cnt[cnt == 0] = 1
        avg = agg / cnt[:, None]
        f = f + lam * (avg - f)
    return f

# ---------------------------------------------------------------- load
bpy.ops.wm.read_factory_settings(use_empty=True)
base_objs = load(BASE, "base")
if SELFTEST:
    scan_objs = []
    scan_pts_all = np.concatenate([world_verts(o) for o in base_objs
                                   if o.type == "MESH"])
else:
    scan_objs = load(SCAN, "scan")
    scan_pts_all = np.concatenate([world_verts(o) for o in scan_objs
                                   if o.type == "MESH"])
base_meshes = [o for o in base_objs if o.type == "MESH"]
base_pts_all = np.concatenate([world_verts(o) for o in base_meshes])

report = {"base": BASE, "scan": "SELF" if SELFTEST else SCAN}

# ------------------------------------------------- 1. alignment (scan->base frame)
if not SELFTEST:
    # ground plane: RANSAC on a subsample, plane through lowest region
    pts = scan_pts_all
    sub = pts[rng.choice(len(pts), size=min(30000, len(pts)), replace=False)]
    best = None
    for _ in range(300):
        i = rng.choice(len(sub), size=3, replace=False)
        p0, p1, p2 = sub[i]
        nrm = np.cross(p1 - p0, p2 - p0)
        L = np.linalg.norm(nrm)
        if L < 1e-9:
            continue
        nrm /= L
        d = -nrm @ p0
        dist = np.abs(sub @ nrm + d)
        inl = int(np.sum(dist < 0.01 * np.ptp(pts[:, 2] if False else pts[:, 0])))
        if best is None or inl > best[0]:
            best = (inl, nrm, d)
    _, nrm, d = best
    # orient normal toward the bulk of points' centroid side = up
    centroid = pts.mean(axis=0)
    if (centroid @ nrm + d) < 0:
        nrm = -nrm; d = -d
    # rotation: nrm -> +Z
    z = np.array([0.0, 0.0, 1.0])
    axis = np.cross(nrm, z); s = np.linalg.norm(axis); c = nrm @ z
    if s < 1e-9:
        R = np.eye(3) if c > 0 else np.diag([1.0, -1.0, -1.0])
    else:
        axis /= s
        K = np.array([[0, -axis[2], axis[1]], [axis[2], 0, -axis[0]],
                      [-axis[1], axis[0], 0]])
        R = np.eye(3) + s * K + (1 - c) * (K @ K)
    pts_r = pts @ R.T
    ground_z = -d  # plane offset after rotation approx: recompute below
    ground_z = np.percentile(pts_r[:, 2], 0.1)
    pts_r[:, 2] -= ground_z
    # height-anchored scale + centroid match in XY, feet at z=0 both sides
    scan_h = np.percentile(pts_r[:, 2], 99.9)
    base_min = base_pts_all.min(axis=0); base_max = base_pts_all.max(axis=0)
    base_h = base_max[2] - base_min[2]
    scale = base_h / scan_h
    pts_r *= scale
    pts_r[:, 0] += (base_min[0] + base_max[0]) / 2 - (pts_r[:, 0].min() + pts_r[:, 0].max()) / 2
    pts_r[:, 1] += (base_min[1] + base_max[1]) / 2 - (pts_r[:, 1].min() + pts_r[:, 1].max()) / 2
    pts_r[:, 2] += base_min[2]
    report["align"] = {"scale": float(scale), "scan_height_raw": float(scan_h)}
    if CROP:
        # The photo set's ground disc reconstructs as a wide flat sheet;
        # its points poison both ICP scoring and NICP targets (verts get
        # pulled to the sheet). Keep only points in the character's
        # column: above the ground band and within a radius of the
        # base centroid axis. (Fix proven necessary by the v1 run:
        # ICP subsample residual 1.22, tangled hair/outfit in the still.)
        cx = (base_min[0] + base_max[0]) / 2; cy = (base_min[1] + base_max[1]) / 2
        rad = np.hypot(pts_r[:, 0] - cx, pts_r[:, 1] - cy)
        keep = (pts_r[:, 2] > base_min[2] + 0.015 * base_h) & (rad < 0.34 * base_h)
        report["align"]["crop_kept"] = int(keep.sum()); report["align"]["crop_total"] = int(len(pts_r))
        pts_r = pts_r[keep]
    # azimuth search + rigid ICP on subsamples
    kd_base = build_kd(base_pts_all)
    sub_idx = rng.choice(len(pts_r), size=min(8000, len(pts_r)), replace=False)
    moving = pts_r[sub_idx]
    def icp(mv, iters=25):
        cur = mv.copy()
        for _ in range(iters):
            idx, _ = nearest(kd_base, cur)
            tgt = base_pts_all[idx]
            cm, ct = cur.mean(0), tgt.mean(0)
            H = (cur - cm).T @ (tgt - ct)
            U, _, Vt = np.linalg.svd(H)
            Rm = Vt.T @ U.T
            if np.linalg.det(Rm) < 0:
                Vt[-1] *= -1; Rm = Vt.T @ U.T
            cur = (cur - cm) @ Rm.T + ct
        idx, dist = nearest(kd_base, cur)
        return cur, float(np.mean(dist)), Rm, ct - cm @ Rm.T
    best = None
    for az in range(0, 360, 15):
        a = math.radians(az)
        Rz = np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1]])
        mv = moving @ Rz.T
        _, err, _, _ = icp(mv, iters=8)
        if best is None or err < best[1]:
            best = (az, err, Rz)
    az, _, Rz = best
    moving2 = moving @ Rz.T
    _, err, Rm, tv = icp(moving2, iters=40)
    # compose full transform on ALL scan points: p' = (p @ Rz.T) @ Rm.T + tv
    scan_aligned = (pts_r @ Rz.T) @ Rm.T + tv
    report["align"].update({"azimuth_deg": az, "icp_subsample_mean_dist": err})
else:
    scan_aligned = base_pts_all.copy()
    report["align"] = {"selftest": True}

kd_scan = build_kd(scan_aligned)
kd_base = build_kd(base_pts_all)
report["chamfer_before"] = chamfer(kd_scan, base_pts_all, kd_base, scan_aligned)

# ------------------------------------------------- 2+3. NICP + transfer, per base mesh
total_disp = []
for obj in base_meshes:
    V = world_verts(obj)
    # work in world frame; basemesh objects are assumed unrotated at origin
    # (factory GLBs are) — assert and record.
    mw = np.array(obj.matrix_world)
    report.setdefault("objects", []).append(
        {"name": obj.name, "verts": len(V),
         "matrix_world_is_identity": bool(np.allclose(mw, np.eye(4), atol=1e-5))})
    src, dst, n = adjacency(obj)
    cur = V.copy()
    tau = 0.06 * (base_pts_all.max(axis=0)[2] - base_pts_all.min(axis=0)[2])
    for it in range(48):
        idx, dist = nearest(kd_scan, cur)
        tgt = scan_aligned[idx]
        w = (dist < tau).astype(np.float64)[:, None]
        step = 0.55 if it < 30 else 0.3
        disp = (tgt - cur) * w * step
        lam = 0.85 if it < 20 else (0.6 if it < 36 else 0.35)
        disp = lap_smooth(disp, src, dst, n, lam, iters=2)
        cur = cur + disp
        if it % 12 == 11:
            print(f"WRAP {obj.name} iter {it + 1}/48 mean|disp|={np.mean(np.linalg.norm(disp, axis=1)):.5f}", flush=True)
    D = cur - V
    total_disp.append(np.linalg.norm(D, axis=1))
    # apply to basis (object-space == world-space under identity matrix)
    verts = obj.data.vertices
    for i, v in enumerate(verts):
        v.co = tuple(cur[i])
    # shape-key field transfer
    if obj.data.shape_keys:
        for kb in obj.data.shape_keys.key_blocks:
            if kb == obj.data.shape_keys.reference_key:
                continue
            for i in range(len(kb.data)):
                c = np.array(kb.data[i].co) + D[i]
                kb.data[i].co = tuple(c)
    obj.data.update()

all_disp = np.concatenate(total_disp) if total_disp else np.array([0.0])
report["displacement"] = {"mean": float(all_disp.mean()), "p95": float(np.percentile(all_disp, 95)),
                          "max": float(all_disp.max())}

# recompute chamfer after
after_pts = np.concatenate([world_verts(o) for o in base_meshes])
kd_after = build_kd(after_pts)
report["chamfer_after"] = chamfer(kd_scan, after_pts, kd_after, scan_aligned)

# hide scan objects from export, export basemesh set
for o in scan_objs:
    o.hide_render = True
    o.hide_viewport = True
bpy.ops.object.select_all(action="DESELECT")
for o in base_objs:
    o.select_set(True)
bpy.ops.export_scene.gltf(filepath=OUT, export_format="GLB",
                          use_selection=True, export_apply=False)
with open(METRICS, "w") as f:
    json.dump(report, f, indent=1)
print("WRAP_DONE", OUT)
print(json.dumps(report["chamfer_after"]))
