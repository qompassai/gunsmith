#!/usr/bin/env python3
"""Assembly v2: build the v2 draft clip on the EXTENDED rig.

Pipeline (all deterministic; the twin-run gate re-runs this whole
script and compares draft sha256):
  stage (v1) + pose patch (extract_v2) -> pipeline cleanup ->
  pipeline retarget (extended rig) -> hips translation ->
  finger channels from the DWPose donor hands ->
  face params from the DWPose donor face (undetected frames held,
  holds counted and reported, never silently invented) ->
  secondary spring chains (secondary.py) -> clip document.

Usage: assemble_v2.py CHAR_CONFIG EXTENDED_RIG_JSON OUT_DIR
"""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import secondary  # noqa: E402


def decimate_quat_keys(keys, eps=2e-5):
    """Greedy epsilon-bounded key reduction for a rotation channel.
    Error metric: 1 - |dot(nlerp(q_a, q_b, t), q_f)| — the same
    interpolation the bake applies, so the bound holds at render.
    Deterministic; kept keys carry their original values."""
    vals = [np.array(k["value"], dtype=np.float64) for k in keys]
    frames = [k["frame"] for k in keys]
    N = len(vals)
    if N <= 2:
        return keys, 0.0
    keep = {0, N - 1}
    max_err = [0.0]   # max interior error over FINAL (unsplit) segments
    stack = [(0, N - 1)]
    while stack:
        a, b = stack.pop()
        if b - a < 2:
            continue
        qa, qb = vals[a], vals[b]
        if np.dot(qa, qb) < 0:
            qb = -qb
        worst, worst_f = -1.0, None
        for f in range(a + 1, b):
            t = (f - a) / (b - a)
            qi = qa * (1 - t) + qb * t
            n = np.linalg.norm(qi)
            if n < 1e-12:
                err = 1.0
            else:
                err = 1.0 - abs(float(np.dot(qi / n, vals[f])))
            if err > worst:
                worst, worst_f = err, f
        if worst > eps:
            keep.add(worst_f)
            stack.append((a, worst_f))
            stack.append((worst_f, b))
        else:
            max_err[0] = max(max_err[0], worst)
    out = []
    idxs = sorted(keep)
    for i, ki in enumerate(idxs):
        out.append({"frame": frames[ki],
                    "interp": "step" if i == len(idxs) - 1 else "linear",
                    "key_type": "keyframe",
                    "value": keys[ki]["value"]})
    return out, max_err[0]


def longest_runs(mask):
    """Longest True run length in a boolean array."""
    best = cur = 0
    for v in mask:
        cur = cur + 1 if v else 0
        best = max(best, cur)
    return best


def main():
    char = json.load(open(sys.argv[1]))
    ext_rig_path = sys.argv[2]
    out_dir = sys.argv[3]
    os.makedirs(out_dir, exist_ok=True)
    tools = char["mocap_tools"]
    sys.path.insert(0, tools)
    from mocap import cleanup, emit, retarget

    cfg = json.load(open(char["mocap_config"]))
    # config paths are relative to the mocap package dir
    rig = retarget.load_rig(ext_rig_path)
    seat = char["seat"]
    stage = np.load(char["v1_stage_npz"])
    world = stage["world"].astype(np.float64).copy()
    image = stage["image"]
    vis0 = stage["visibility"].astype(np.float64)
    meta = {"width": 720, "height": 1280}
    if "width" in stage.files:
        meta = {"width": int(stage["width"]),
                "height": int(stage["height"])}
    N = len(world)

    # ---- pose patch (leg recovery), guarded upstream
    patch_path = os.path.join(seat, "v2", "work", "extract",
                              "pose_patch.npz")
    patch = json.loads(str(np.load(patch_path)["patch_json"][0]))
    n_patched_joints = 0
    for ks, entry in patch.items():
        k = int(ks)
        for jj, pos in entry["joints"].items():
            world[k, int(jj)] = pos
            vis0[k, int(jj)] = entry["vis"][jj]
            n_patched_joints += 1

    vis = np.where(np.isnan(world[:, :, 0]), 0.0, vis0)
    world_filled = np.where(np.isnan(world), 0.0, world)
    clean, creport = cleanup.cleanup(world_filled, vis, {
        "confidence_tau": cfg["confidence_tau"],
        "spike_cap_mps": cfg["spike_cap_mps"], "max_gap": cfg["max_gap"],
        "savgol_window": cfg["savgol_window"],
        "savgol_poly": cfg["savgol_poly"],
        "foot_contact_eps_m": cfg["foot_contact_eps_m"],
        "foot_pin_min_frames": cfg["foot_pin_min_frames"],
        "rate": cfg["rate_num"] / cfg["rate_den"]})
    solver = retarget.Retargeter(rig)
    solved = solver.solve(clean)
    trans = emit.hips_translation(image, meta, cfg,
                                  rig["rest"]["mixamorig:Hips"]["pos"])

    report = {"hands": {}, "losses": [
        "finger channels carry flexion only (donor is 2D: in-plane "
        "projected flexion; out-of-plane curl under-read); spread "
        "and twist are not observed",
        "face parameters are landmark-derived proxies (timing of "
        "record; amplitudes authored in the finishing stage)",
        "cheekPuff unbound: no target morph on the Fac_ panel",
    ]}

    # ---- fingers from the donor
    dh = np.load(os.path.join(seat, "v2", "work", "donor",
                              "donor_hands.npz"))
    hands = {"Left": dh["Left"], "Right": dh["Right"]}
    finger_chans = emit.finger_channels(hands, rig, report)
    finger_holds = {}
    for side in ("Left", "Right"):
        det = ~np.isnan(hands[side][:, 0, 0])
        finger_holds[side] = {
            "detected": int(det.sum()),
            "longest_undetected_run": int(longest_runs(~det))}

    # ---- face from the donor, explicit holds
    df = np.load(os.path.join(seat, "v2", "work", "donor",
                              "donor_face.npz"))
    fnames = [str(x) for x in df["names"]]
    fvals = df["values"].astype(np.float64)
    fdet = df["detected"]
    filled = fvals.copy()
    hold_mask = ~fdet
    last = None
    for k in range(N):
        if fdet[k]:
            last = filled[k].copy()
        elif last is not None:
            filled[k] = last
    if last is None:
        raise SystemExit("donor face: zero detected frames")
    first = filled[fdet][0]
    for k in range(N):
        if fdet[k]:
            break
        filled[k] = first
    face = (fnames, filled)
    face_holds = {"detected": int(fdet.sum()),
                  "held_frames": int(hold_mask.sum()),
                  "longest_hold_run": int(longest_runs(hold_mask)),
                  "closeup_398_423_detected":
                  int(fdet[398:424].sum())}

    # ---- secondary motion on the extended rig. Chain discovery
    # must treat finger joints (driven by finger_channels) and
    # ToeBase (rest, as in v1) as already-driven, or it would emit
    # duplicate channels for them.
    finger_joints = {
        f"mixamorig:{side}Hand{finger}{k}"
        for side in ("Left", "Right")
        for finger in emit.HAND_CHAINS for k in (1, 2, 3)}
    sec_driven = set(retarget.DRIVEN) | finger_joints | {
        "mixamorig:LeftToeBase", "mixamorig:RightToeBase"}
    sec_chans, sec_stats = secondary.solve(
        solved, trans, rig, char["secondary"],
        body_order=list(retarget.DRIVEN),
        driven_all=sec_driven)

    ops = [
        {"seq": 0, "actor": "converter",
         "session": "fidelity-pass/2.0",
         "op": "v2 assembly: v1 stage + guarded leg patch; "
               "pipeline cleanup + retarget as v1"},
        {"seq": 1, "actor": "converter",
         "session": "fidelity-pass/2.0",
         "op": "rig extension: canonical162 + 20 character joints, "
               "additive; clip bound to extended rig"},
        {"seq": 2, "actor": "converter",
         "session": "fidelity-pass/2.0",
         "op": "hands/face donor: DWPose whole-body ONNX; "
               "MediaPipe face/hand = 0 detections here"},
        {"seq": 3, "actor": "converter",
         "session": "fidelity-pass/2.0",
         "op": "secondary: spring chains (VRMC discipline) over "
               "the body solve; skirt leg-capsule push-out"},
        {"seq": 4, "actor": "converter",
         "session": "fidelity-pass/2.0",
         "op": "face holds: undetected frames hold last detected "
               "row (counted in assembly report)"},
    ]
    doc = emit.build_clip("wrenna-dance-v2", solved, trans, face,
                          finger_chans, rig, cfg, ops)
    doc["channels"].extend(sec_chans)
    # ---- format envelope: torogao-motion-clip/2 caps documents at
    # 16 MiB; dense per-frame keys on 228 channels overflow it. The
    # format's own answer is sparse authored keys: decimate every
    # non-body rotation channel (fingers + secondary chains) with a
    # bounded interpolation error. Body + face stay dense in v2;
    # the finishing stage re-keys the body onto the phrase grid.
    decim = {"channels": 0, "keys_before": 0, "keys_after": 0,
             "max_err": 0.0}
    driven = set(retarget.DRIVEN)
    for ch in doc["channels"]:
        t = ch["target"]
        if t.get("kind") == "joint" and t.get("property") == "rotation" \
                and t["name"] not in driven:
            before = len(ch["keys"])
            ch["keys"], err = decimate_quat_keys(ch["keys"])
            decim["channels"] += 1
            decim["keys_before"] += before
            decim["keys_after"] += len(ch["keys"])
            decim["max_err"] = max(decim["max_err"], err)
    report["decimation"] = decim
    doc["op_log"].append(
        {"seq": 5, "actor": "converter", "session": "fidelity-pass/2.0",
         "op": "key decimation of finger + secondary channels, "
               "nlerp err <= 2e-5 (16 MiB envelope)"})
    clip_path = os.path.join(out_dir, "wrenna-dance-v2.clip.json")
    with open(clip_path, "w") as f:
        json.dump(doc, f, sort_keys=True)
    import hashlib
    sha = hashlib.sha256(open(clip_path, "rb").read()).hexdigest()
    report.update({
        "cleanup": creport,
        "patched_joint_frames": n_patched_joints,
        "finger_holds": finger_holds,
        "face_holds": face_holds,
        "secondary": sec_stats,
        "channels": len(doc["channels"]),
        "frames": N,
        "rig": rig["hierarchy_sha256"],
        "clip_sha256": sha})
    with open(os.path.join(out_dir, "assemble_v2_report.json"),
              "w") as f:
        json.dump(report, f, indent=1, sort_keys=True)
    print(f"draft: {clip_path} channels={len(doc['channels'])} "
          f"sha256={sha}")


if __name__ == "__main__":
    main()
