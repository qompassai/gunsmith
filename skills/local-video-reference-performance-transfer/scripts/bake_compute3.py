#!/usr/bin/env python3
"""Bake compute v3: clip (torogao-motion-clip/2, possibly sparse
keys, extended rig) -> Blender bone keys + face morph weights.

Generalizes bake_compute2 (the F_b conjugation law, L-262) from the
20 body joints to EVERY joint the clip drives that exists on the
character's GLB (body + fingers + hair/cloth chains), and adds the
face: mocapface parameter channels -> Fac_ morph weights via
facebind.bind (the documented map; cheekPuff unbound by design).

Channels may be sparse (decimated): sampling is nlerp between
bracketing keys, the same interpolation the decimation bounded.

Usage: bake_compute3.py CHAR_CONFIG RIG_JSON CLIP_JSON OUT_DIR
Outputs: bake_keys.json (joints wxyz per frame, hips_loc, face),
fk_expected.json, bake_report.json in OUT_DIR.
"""
import json
import os
import struct
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import facebind  # noqa: E402


def quat_to_mat(q):
    x, y, z, w = q
    n = np.sqrt(x * x + y * y + z * z + w * w)
    x, y, z, w = x / n, y / n, z / n, w / n
    return np.array([
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def mat_to_quat_xyzw(R):
    t = np.trace(R)
    if t > 0:
        s = np.sqrt(t + 1.0) * 2
        w = 0.25 * s
        x = (R[2, 1] - R[1, 2]) / s
        y = (R[0, 2] - R[2, 0]) / s
        z = (R[1, 0] - R[0, 1]) / s
    elif R[0, 0] > R[1, 1] and R[0, 0] > R[2, 2]:
        s = np.sqrt(1.0 + R[0, 0] - R[1, 1] - R[2, 2]) * 2
        w = (R[2, 1] - R[1, 2]) / s
        x = 0.25 * s
        y = (R[0, 1] + R[1, 0]) / s
        z = (R[0, 2] + R[2, 0]) / s
    elif R[1, 1] > R[2, 2]:
        s = np.sqrt(1.0 + R[1, 1] - R[0, 0] - R[2, 2]) * 2
        w = (R[0, 2] - R[2, 0]) / s
        x = (R[0, 1] + R[1, 0]) / s
        y = 0.25 * s
        z = (R[1, 2] + R[2, 1]) / s
    else:
        s = np.sqrt(1.0 + R[2, 2] - R[0, 0] - R[1, 1]) * 2
        w = (R[1, 0] - R[0, 1]) / s
        x = (R[0, 2] + R[2, 0]) / s
        y = (R[1, 2] + R[2, 1]) / s
        z = 0.25 * s
    q = np.array([x, y, z, w])
    return q / np.linalg.norm(q)


def load_glb(path):
    d = open(path, "rb").read()
    ln = struct.unpack("<I", d[12:16])[0]
    g = json.loads(d[20:20 + ln])
    off = 20 + ln
    bln = struct.unpack("<I", d[off:off + 4])[0]
    return g, d[off + 8:off + 8 + bln]


def read_accessor(g, binchunk, idx):
    acc = g["accessors"][idx]
    ncomp = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4,
             "MAT4": 16}[acc["type"]]
    dt = {5126: np.float32, 5123: np.uint16, 5125: np.uint32}[acc["componentType"]]
    if "bufferView" not in acc:
        return np.zeros((acc["count"], ncomp))
    bv = g["bufferViews"][acc["bufferView"]]
    start = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
    arr = np.frombuffer(binchunk, dtype=dt,
                        count=acc["count"] * ncomp, offset=start)
    return arr.reshape(acc["count"], ncomp) if ncomp > 1 else arr


def node_local_matrix(node):
    if "matrix" in node:
        return np.array(node["matrix"], dtype=np.float64).reshape(4, 4).T
    t = node.get("translation", [0, 0, 0])
    r = node.get("rotation", [0, 0, 0, 1])
    s = node.get("scale", [1, 1, 1])
    M = np.eye(4)
    M[:3, :3] = quat_to_mat(np.array(r, dtype=np.float64)) * np.array(s)[None, :]
    M[:3, 3] = t
    return M


def ortho(R):
    U, _, Vt = np.linalg.svd(R)
    return U @ Vt


def sample_keys(keys, nframes, quat=True):
    """Dense-sample a (possibly sparse) key list. Quats: nlerp with
    sign alignment; scalars/vectors: lerp. Holds outside the keyed
    range."""
    ks = sorted(keys, key=lambda k: k["frame"])
    frames = [k["frame"] for k in ks]
    vals = [np.array(k["value"], dtype=np.float64) for k in ks]
    out = []
    j = 0
    for f in range(nframes):
        while j < len(ks) - 2 and frames[j + 1] < f:
            j += 1
        if f <= frames[0]:
            out.append(vals[0])
            continue
        if f >= frames[-1]:
            out.append(vals[-1])
            continue
        if frames[j + 1] == f:
            out.append(vals[j + 1])
            continue
        a, b = vals[j], vals[j + 1]
        t = (f - frames[j]) / (frames[j + 1] - frames[j])
        if quat and np.dot(a, b) < 0:
            b = -b
        v = a * (1 - t) + b * t
        if quat:
            v = v / np.linalg.norm(v)
        out.append(v)
    return out


def main():
    char = json.load(open(sys.argv[1]))
    rig = json.load(open(sys.argv[2]))
    clip = json.load(open(sys.argv[3]))
    out_dir = sys.argv[4]
    os.makedirs(out_dir, exist_ok=True)
    hier = {h["name"]: h["parent"] for h in rig["hierarchy"]}
    restC = rig["rest"]
    A_c = {n: quat_to_mat(np.array(d["quat_xyzw"], dtype=np.float64))
           for n, d in restC.items()}

    g, binchunk = load_glb(char["glb"])
    nodes = g["nodes"]
    skin = g["skins"][0]
    ibm = read_accessor(g, binchunk, skin["inverseBindMatrices"])
    ibm = ibm.reshape(-1, 4, 4)
    ibm = np.transpose(ibm, (0, 2, 1))
    joint_names = [nodes[j].get("name") for j in skin["joints"]]
    A_w, W_w, node_t = {}, {}, {}
    for k, name in enumerate(joint_names):
        bind = np.linalg.inv(ibm[k])
        A_w[name] = ortho(bind[:3, :3])
        W_w[name] = bind
        j = skin["joints"][k]
        node_t[name] = node_local_matrix(nodes[j])[:3, 3]

    bones = json.load(open(char["bones_blender_json"]))
    chans = {}
    for c in clip["channels"]:
        t = c["target"]
        if t["kind"] == "joint":
            chans[(t["name"], t["property"])] = c["keys"]
    nframes = clip["range"]["end"] + 1
    driven = sorted(
        {n for (n, p) in chans if p == "rotation" and n in bones},
        key=lambda n: _depth(n, hier))
    missing = [n for n in bones
               if (n, "rotation") not in chans]
    P = np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]], dtype=np.float64)
    P4 = np.eye(4)
    P4[:3, :3] = P

    F, fres = {}, {}
    for n in driven:
        A_bl = np.array(bones[n]["matrix_local"], dtype=np.float64)
        Fm = np.linalg.inv(P4 @ W_w[n] @ np.linalg.inv(P4)) @ A_bl
        F[n] = ortho(Fm[:3, :3])
        fres[n] = float(np.linalg.norm(Fm[:3, 3]))

    clip_rot = {n: sample_keys(chans[(n, "rotation")], nframes)
                for n in driven}
    trans = sample_keys(chans[("mixamorig:Hips", "translation")],
                        nframes, quat=False)
    restC_hips = np.array(restC["mixamorig:Hips"]["pos"],
                          dtype=np.float64)
    restW_hips = W_w["mixamorig:Hips"][:3, 3]

    YAW = np.diag([-1.0, 1.0, -1.0])
    dA = {n: [None] * nframes for n in driven}
    Lw_all = {n: [None] * nframes for n in driven}
    Wg = {n: [None] * nframes for n in driven}
    for n in driven:
        par = hier[n]
        for f in range(nframes):
            L = quat_to_mat(clip_rot[n][f])
            if par is None:
                d = YAW @ (L @ A_c[n].T)
            else:
                d = dA[par][f] @ A_c[par] @ L @ A_c[n].T
            dA[n][f] = d
            if par is None:
                Lw_all[n][f] = d @ A_w[n]
            else:
                Lw_all[n][f] = A_w[par].T @ dA[par][f].T @ d @ A_w[n]
            M = np.eye(4)
            M[:3, 3] = (restW_hips + YAW @ (trans[f] - restC_hips)) \
                if par is None else node_t[n]
            M[:3, :3] = Lw_all[n][f]
            Wg[n][f] = M if par is None else Wg[par][f] @ M

    nodes_by_name = {nd.get("name"): nd for nd in nodes}
    Lrest = {}
    for n in driven:
        Lrest[n] = ortho(node_local_matrix(nodes_by_name[n])[:3, :3])
    out = {"rate": 30, "frames": nframes, "joints": {}, "hips_loc": []}
    for n in driven:
        A_bl = np.array(bones[n]["matrix_local"], dtype=np.float64)
        qs = []
        prev = None
        for f in range(nframes):
            B1 = P @ (Lrest[n].T @ Lw_all[n][f]) @ P.T
            B = F[n].T @ B1 @ F[n]
            q = mat_to_quat_xyzw(B)
            if prev is not None and np.dot(q, prev) < 0:
                q = -q
            prev = q
            qs.append([float(q[3]), float(q[0]), float(q[1]),
                       float(q[2])])
        out["joints"][n] = qs

    head_b = np.array(bones["mixamorig:Hips"]["head"], dtype=np.float64)
    A_bl_hips = np.array(bones["mixamorig:Hips"]["matrix_local"],
                         dtype=np.float64)
    MLrot_o = ortho(A_bl_hips[:3, :3])
    for f in range(nframes):
        disp = YAW @ (trans[f] - restC_hips)
        target_b = P @ (restW_hips + disp)
        loc = MLrot_o.T @ (target_b - head_b)
        out["hips_loc"].append([float(x) for x in loc])

    # ---- face: mocapface params -> Fac_ weights (facebind map)
    params = facebind.param_curves_from_clip(clip)
    weights = facebind.bind(params) if params else {}
    out["face"] = {m: [float(x) for x in w]
                   for m, w in weights.items()}
    out["face_unbound"] = facebind.UNBOUND

    fk = {n: [[float(x) for x in Wg[n][f][:3, 3]] for f in range(nframes)]
          for n in driven}
    json.dump({"P": P.tolist(), "positions": fk},
              open(os.path.join(out_dir, "fk_expected.json"), "w"))
    json.dump(out, open(os.path.join(out_dir, "bake_keys.json"), "w"))
    rep = {"driven_joints": len(driven),
           "glb_joints_without_channel": missing,
           "face_morphs_bound": sorted(weights.keys()),
           "F_translation_residual_max_m": max(fres.values()),
           "frames": nframes,
           "clip_rig": clip["rig"]}
    json.dump(rep, open(os.path.join(out_dir, "bake_report.json"), "w"),
              indent=1)
    print(json.dumps(rep, indent=1))


def _depth(n, hier):
    d = 0
    while hier[n] is not None:
        n = hier[n]
        d += 1
    return d


if __name__ == "__main__":
    main()
