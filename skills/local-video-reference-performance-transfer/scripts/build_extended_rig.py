#!/usr/bin/env python3
"""Build the extended clip rig: canonical162 + every skin joint of the
character GLB that the canonical hierarchy lacks (character-local
chains: extra hair, braid, hood, skirt variants, ornaments).

Method identical to retarget/build_canonical162.py: parents are the
nearest skin-joint ancestors in the GLB node tree; rest pos/quat come
from inverse bind matrices (never node transforms, L-08). The rig id
is sha256 of the canonical-JSON hierarchy, same recipe as the base.

Usage: build_extended_rig.py CHAR_CONFIG OUT_JSON
Parameterized: no character specifics in code; all paths from config.
"""
import hashlib
import json
import struct
import sys

import numpy as np
from scipy.spatial.transform import Rotation


def load_glb(path):
    data = open(path, "rb").read()
    clen, _ = struct.unpack_from("<I4s", data, 12)
    gltf = json.loads(data[20:20 + clen])
    off = 20 + clen
    blen, _ = struct.unpack_from("<I4s", data, off)
    return gltf, data[off + 8:off + 8 + blen]


def accessor(gltf, binchunk, idx):
    a = gltf["accessors"][idx]
    bv = gltf["bufferViews"][a["bufferView"]]
    o = bv.get("byteOffset", 0) + a.get("byteOffset", 0)
    cols = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4,
            "MAT4": 16}[a["type"]]
    dt = {5126: np.float32, 5123: np.uint16, 5125: np.uint32}[
        a["componentType"]]
    return np.frombuffer(binchunk, dtype=dt, count=a["count"] * cols,
                         offset=o).reshape(a["count"], cols)


def main():
    cfg = json.load(open(sys.argv[1]))
    out_path = sys.argv[2]
    canon = json.load(open(cfg["canonical_rig"]))
    hier = list(canon["hierarchy"])
    rest = dict(canon["rest"])
    known = {h["name"] for h in hier}

    gltf, binchunk = load_glb(cfg["glb"])
    skin = gltf["skins"][0]
    joints = skin["joints"]
    names = [gltf["nodes"][j].get("name") for j in joints]
    parent_of = {}
    for ni, node in enumerate(gltf["nodes"]):
        for c in node.get("children", []):
            parent_of[c] = ni
    name_of = {ni: gltf["nodes"][ni].get("name")
               for ni in range(len(gltf["nodes"]))}
    jointset = set(joints)
    flat = accessor(gltf, binchunk, skin["inverseBindMatrices"])
    ibm = flat.reshape(-1, 4, 4).transpose(0, 2, 1)

    added = []
    for i, j in enumerate(joints):
        nm = names[i]
        if nm in known:
            continue
        p = parent_of.get(j)
        while p is not None and p not in jointset:
            p = parent_of.get(p)
        parent = name_of.get(p) if p is not None else None
        world = np.linalg.inv(ibm[i])
        q = Rotation.from_matrix(world[:3, :3]).as_quat()
        hier.append({"name": nm, "parent": parent})
        rest[nm] = {"pos": [float(v) for v in world[:3, 3]],
                    "quat_xyzw": [float(v) for v in q]}
        added.append({"name": nm, "parent": parent})
        known.add(nm)

    canon_json = json.dumps(hier, sort_keys=True,
                            separators=(",", ":")).encode()
    doc = {"hierarchy": hier, "rest": rest,
           "hierarchy_sha256": hashlib.sha256(canon_json).hexdigest(),
           "base_rig_sha256": canon["hierarchy_sha256"],
           "rest_source": "canonical162 rest + character GLB IBMs "
                          "for the added joints",
           "source_glb": cfg["glb"],
           "added_joints": added}
    with open(out_path, "w") as f:
        json.dump(doc, f, indent=1, sort_keys=True)
    print(f"extended rig: {len(hier)} joints "
          f"(+{len(added)} over base {len(canon['hierarchy'])})")
    print(f"rig id: {doc['hierarchy_sha256']}")
    for a in added:
        print("  +", a["name"], "<-", a["parent"])


if __name__ == "__main__":
    main()
