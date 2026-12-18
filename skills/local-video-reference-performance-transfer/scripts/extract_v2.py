#!/usr/bin/env python3
"""Extraction v2: recovery passes over the v1 stage arrays.

Three targeted re-extractions, all stateless IMAGE mode, CPU, models
pinned by the mocap config (same pins as the v1 pipeline):

  HANDS  - v1 ran HandLandmarker on full frames and detected ~0%.
           v2 crops a square around each pose wrist landmark
           (BlazePose image landmarks 15/16), upscales to 512, and
           assigns the detection nearest the cropped wrist. Side is
           assigned geometrically from the pose stage, never from the
           model's handedness label. Full-frame pass kept as fallback.
  FACE   - full-frame FaceLandmarker blendshapes; frames with no
           detection are retried on an upscaled head crop. The raw
           detection mask is saved (no carry-forward here; holds are
           the assembly stage's explicit, flagged business).
  POSE   - leg-joint recovery for frames the v1 stage held (stage
           visibility below tau or NaN): PoseLandmarker re-run on a
           2x-upscaled frame, then on a contrast-enhanced upscale.
           A candidate is accepted only if its hip landmarks agree
           with the v1 stage (frame-consistency guard), so a patch
           can never teleport the body.

Outputs (in --out dir): hands_v2.npz, face_v2.npz, pose_patch.npz,
extract_v2_report.json. Deterministic: same inputs -> same outputs
(the twin-run gate at clip level verifies).

Usage: extract_v2.py CHAR_CONFIG --out DIR
"""
import json
import os
import sys

import cv2
import numpy as np

WRI = {"Left": 15, "Right": 16}
IDX = {"Left": 19, "Right": 20}
PIN = {"Left": 17, "Right": 18}
LEG_JOINTS = list(range(23, 33))  # hips..toes


def load_models(cfg):
    import mediapipe as mp
    from mediapipe.tasks import python as mpt
    from mediapipe.tasks.python import vision

    def mk(cls, opts_cls, model, **kw):
        opts = opts_cls(
            base_options=mpt.BaseOptions(model_asset_path=model),
            running_mode=vision.RunningMode.IMAGE, **kw)
        return cls.create_from_options(opts)

    pose = mk(vision.PoseLandmarker, vision.PoseLandmarkerOptions,
              cfg["pose_model"], num_poses=1,
              min_pose_detection_confidence=cfg["min_detection_confidence"],
              min_pose_presence_confidence=cfg["min_presence_confidence"])
    hands = mk(vision.HandLandmarker, vision.HandLandmarkerOptions,
               cfg["hand_model"], num_hands=2)
    face = mk(vision.FaceLandmarker, vision.FaceLandmarkerOptions,
              cfg["face_model"], num_faces=1,
              output_face_blendshapes=True)
    return mp, pose, hands, face


def crop_square(frame, cx, cy, half):
    H, W = frame.shape[:2]
    x0 = int(round(cx - half)); y0 = int(round(cy - half))
    x1 = int(round(cx + half)); y1 = int(round(cy + half))
    px0, py0 = max(0, -x0), max(0, -y0)
    x0c, y0c = max(0, x0), max(0, y0)
    x1c, y1c = min(W, x1), min(H, y1)
    if x1c - x0c < 24 or y1c - y0c < 24:
        return None, None
    canvas = np.zeros((y1 - y0, x1 - x0, 3), dtype=frame.dtype)
    canvas[py0:py0 + (y1c - y0c), px0:px0 + (x1c - x0c)] = \
        frame[y0c:y1c, x0c:x1c]
    # expected position of (cx, cy) in crop-normalized coords
    exp = ((cx - x0) / (x1 - x0), (cy - y0) / (y1 - y0))
    return canvas, exp


def main():
    char = json.load(open(sys.argv[1]))
    out_dir = sys.argv[sys.argv.index("--out") + 1]
    os.makedirs(out_dir, exist_ok=True)
    mcfg = json.load(open(char["mocap_config"]))
    # model paths in the mocap config are relative to the tools dir
    tools = char["mocap_tools"]
    for k in ("pose_model", "face_model", "hand_model"):
        if not os.path.isabs(mcfg[k]):
            mcfg[k] = os.path.normpath(os.path.join(tools, mcfg[k]))
    import hashlib

    def sha(p):
        h = hashlib.sha256()
        h.update(open(p, "rb").read())
        return h.hexdigest()
    for k, sk in (("pose_model", "pose_model_sha256"),
                  ("face_model", "face_model_sha256"),
                  ("hand_model", "hand_model_sha256")):
        got = sha(mcfg[k])
        assert got == mcfg[sk], f"model pin mismatch {k}: {got}"

    stage = np.load(char["v1_stage_npz"])
    world, image, vis = stage["world"], stage["image"], stage["visibility"]
    src_idx = stage["src_idx"]
    N = len(src_idx)
    tau = mcfg["confidence_tau"]

    # gap frames for the pose recovery: any leg joint held in v1 stage
    leg_vis = vis[:, LEG_JOINTS]
    gap_frames = [f for f in range(N)
                  if np.isnan(world[f, LEG_JOINTS]).any()
                  or (leg_vis[f] < tau).any()]
    print(f"pose recovery candidates: {len(gap_frames)} frames")

    mp, pose_lmk, hand_lmk, face_lmk = load_models(mcfg)

    def detect(lmk, bgr):
        rgb = cv2.cvtColor(bgr, cv2.COLOR_BGR2RGB)
        return lmk.detect(mp.Image(image_format=mp.ImageFormat.SRGB,
                                   data=rgb))

    cap = cv2.VideoCapture(char["reference_video"])
    W = int(cap.get(cv2.CAP_PROP_FRAME_WIDTH))
    H = int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT))
    want = {int(s): k for k, s in enumerate(src_idx)}
    gap_set = set(gap_frames)

    hands_out = {"Left": np.full((N, 21, 3), np.nan),
                 "Right": np.full((N, 21, 3), np.nan)}
    hands_src = {"Left": np.full(N, "none", dtype=object),
                 "Right": np.full(N, "none", dtype=object)}
    face_rows, face_names, face_det = [], None, np.zeros(N, dtype=bool)
    patch = {}   # frame -> (21..) partial dict joint -> (pos, vis)
    rep = {"hands": {}, "face": {}, "pose_patch": {}}

    i = -1
    while True:
        ok, frame = cap.read()
        if not ok:
            break
        i += 1
        if i not in want:
            continue
        k = want[i]
        img_lm = image[k]           # (33,2) normalized
        px = img_lm * np.array([W, H])

        # ---- hands: wrist crops, then full-frame fallback
        r_full = None
        for side in ("Left", "Right"):
            w = px[WRI[side]]
            if np.isnan(w).any() or vis[k, WRI[side]] < 0.3:
                continue
            scale = 0.5 * (np.linalg.norm(px[IDX[side]] - w)
                           + np.linalg.norm(px[PIN[side]] - w))
            half = float(np.clip(3.4 * max(scale, 14.0), 80, 360))
            crop, exp = crop_square(frame, w[0], w[1], half)
            if crop is None:
                continue
            crop512 = cv2.resize(crop, (512, 512),
                                 interpolation=cv2.INTER_CUBIC)
            r = detect(hand_lmk, crop512)
            best, best_d = None, 1e9
            for h_i, wl in enumerate(r.hand_world_landmarks):
                wp = r.hand_landmarks[h_i][0]
                d = float(np.hypot(wp.x - exp[0], wp.y - exp[1]))
                if d < best_d:
                    best, best_d = h_i, d
            if best is not None and best_d < 0.38:
                wl = r.hand_world_landmarks[best]
                hands_out[side][k] = [[p.x, -p.y, p.z] for p in wl]
                hands_src[side][k] = "crop"
        # fallback: one full-frame pass if either side still missing
        if any(np.isnan(hands_out[s][k, 0, 0]) for s in ("Left", "Right")):
            if r_full is None:
                r_full = detect(hand_lmk, frame)
            for h_i, wl in enumerate(r_full.hand_world_landmarks):
                wp = r_full.hand_landmarks[h_i][0]
                wp_px = np.array([wp.x * W, wp.y * H])
                for side in ("Left", "Right"):
                    if not np.isnan(hands_out[side][k, 0, 0]):
                        continue
                    w = px[WRI[side]]
                    if np.isnan(w).any():
                        continue
                    other = "Right" if side == "Left" else "Left"
                    if (np.linalg.norm(wp_px - w)
                            < np.linalg.norm(wp_px - px[WRI[other]])):
                        hands_out[side][k] = [[p.x, -p.y, p.z] for p in wl]
                        hands_src[side][k] = "full"

        # ---- face: full frame, head-crop retry
        r = detect(face_lmk, frame)
        got = None
        if r.face_blendshapes:
            got = r.face_blendshapes[0]
        if got is None:
            nose = px[0]
            ear_d = np.linalg.norm(px[7] - px[8])
            if not np.isnan(nose).any() and not np.isnan(ear_d):
                half = float(np.clip(2.8 * max(ear_d, 30.0), 120, 430))
                crop, _ = crop_square(frame, nose[0], nose[1], half)
                if crop is not None:
                    crop512 = cv2.resize(crop, (512, 512),
                                         interpolation=cv2.INTER_CUBIC)
                    r2 = detect(face_lmk, crop512)
                    if r2.face_blendshapes:
                        got = r2.face_blendshapes[0]
        if got is not None:
            if face_names is None:
                face_names = [c.category_name for c in got]
            face_rows.append([c.score for c in got])
            face_det[k] = True
        else:
            face_rows.append(None)

        # ---- pose recovery for gap frames
        if k in gap_set:
            base_hip = world[k, [23, 24]]
            for variant in ("up2", "up2ce"):
                up = cv2.resize(frame, (W * 2, H * 2),
                                interpolation=cv2.INTER_CUBIC)
                if variant == "up2ce":
                    lab = cv2.cvtColor(up, cv2.COLOR_BGR2LAB)
                    l, a, b = cv2.split(lab)
                    l = cv2.createCLAHE(clipLimit=2.0).apply(l)
                    up = cv2.cvtColor(cv2.merge((l, a, b)),
                                      cv2.COLOR_LAB2BGR)
                r = detect(pose_lmk, up)
                if not r.pose_world_landmarks:
                    continue
                wl = np.array([[p.x, p.y, p.z]
                               for p in r.pose_world_landmarks[0]])
                wl[:, 1] *= -1.0
                il = r.pose_landmarks[0]
                cand_vis = np.array([il[j].visibility
                                     for j in LEG_JOINTS])
                if (cand_vis < tau).any():
                    continue
                # frame-consistency guard: hips must agree with v1
                ok_hip = True
                for j, jj in enumerate((23, 24)):
                    if not np.isnan(base_hip[j]).any():
                        if np.linalg.norm(wl[jj] - base_hip[j]) > 0.15:
                            ok_hip = False
                if not ok_hip:
                    continue
                patch[k] = {"variant": variant,
                            "joints": {int(jj): wl[jj].tolist()
                                       for jj in LEG_JOINTS},
                            "vis": {int(jj): float(il[jj].visibility)
                                    for jj in LEG_JOINTS}}
                break
        if k % 108 == 0:
            print(f"frame {k}/{N}", flush=True)

    cap.release()
    for l in (pose_lmk, hand_lmk, face_lmk):
        l.close()

    K = len(face_names) if face_names else 0
    face_vals = np.zeros((N, K))
    for r_i, row in enumerate(face_rows):
        if row is not None:
            face_vals[r_i] = row
    np.savez_compressed(
        os.path.join(out_dir, "hands_v2.npz"),
        Left=hands_out["Left"], Right=hands_out["Right"],
        Left_src=np.array([str(x) for x in hands_src["Left"]]),
        Right_src=np.array([str(x) for x in hands_src["Right"]]))
    np.savez_compressed(
        os.path.join(out_dir, "face_v2.npz"),
        names=np.array(face_names if face_names else []),
        values=face_vals, detected=face_det)
    np.savez_compressed(
        os.path.join(out_dir, "pose_patch.npz"),
        patch_json=np.array([json.dumps(patch)]))
    for side in ("Left", "Right"):
        det = int(np.sum(~np.isnan(hands_out[side][:, 0, 0])))
        crops = int(np.sum(hands_src[side] == "crop"))
        full = int(np.sum(hands_src[side] == "full"))
        rep["hands"][side] = {"detected": det, "total": N,
                              "via_crop": crops, "via_full": full}
    rep["face"] = {"detected": int(face_det.sum()), "total": N}
    rep["pose_patch"] = {"gap_frames": len(gap_frames),
                         "patched": len(patch)}
    with open(os.path.join(out_dir, "extract_v2_report.json"), "w") as f:
        json.dump(rep, f, indent=1)
    print(json.dumps(rep, indent=1))


if __name__ == "__main__":
    main()
