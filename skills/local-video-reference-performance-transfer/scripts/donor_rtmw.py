#!/usr/bin/env python3
"""Whole-body donor pass: DWPose (RTMW-family) ONNX over the
reference, supplying the channels MediaPipe structurally missed on
this stylized footage (fingers + face landmarks).

Route (RESEARCH.md section 2.1): MMPose-family whole-body model,
Apache-2.0 code lineage; this run uses the community ONNX export
(dw-ll_ucoco_384, DWPose-l) under onnxruntime CPU — no torch, no
GPU. The person box is derived from the v1 pose stage's image
landmarks (single performer, fixed camera), temporally smoothed;
the YOLOX detector ONNX is held as fallback only.

Outputs (648 output frames, aligned to the v1 stage src_idx):
  donor_kpts.npz   kpts (N,133,2) float32 in source-frame pixels,
                   scores (N,133) float32
  donor_hands.npz  Left/Right (N,21,3): hand landmarks in isotropic
                   pixel units (x, -y, 0) for the pipeline's
                   angle-based finger_channels; NaN where the hand
                   is not confidently observed. NOTE: z=0 plane —
                   flexion is the in-plane projected flexion (named
                   loss; out-of-plane curl is under-read).
  donor_face.npz   names/values (N,K): mocapface-subset parameters
                   DERIVED from the 68 face landmarks (EAR blink,
                   lip-aperture jaw, corner smile, brow height) —
                   proxies carrying timing; amplitudes are authored
                   in the finishing stage. Plus ear_l/ear_r raw
                   series and a detected mask.
  donor_report.json  coverage + cross-validation of donor body
                   keypoints against the v1 BlazePose stage (the
                   donor is trusted only where it agrees with the
                   body solve of record on shared joints).

Deterministic: fixed model files (sha256 recorded by caller),
fixed thresholds, no sampling. COCO-WholeBody layout: body 0-16,
feet 17-22, face 23-90 (68 pts, iBUG order), left hand 91-111,
right hand 112-132 (MediaPipe-compatible 21-pt topology).
"""
import json
import os
import sys

import cv2
import numpy as np
import onnxruntime as ort

MEAN = np.array([123.675, 116.28, 103.53], dtype=np.float32)
STD = np.array([58.395, 57.12, 57.375], dtype=np.float32)
IN_W, IN_H = 288, 384          # RTMW-x network input (w, h)
SIMCC_RATIO = 2.0              # SimCC split ratio of the export
HAND_SCORE_MIN = 0.35
HAND_FINGER_MEAN_MIN = 0.25
FACE_SCORE_MIN = 0.30


def bbox_series(image_lm, W, H, margin=0.22, min_px=220):
    px = image_lm * np.array([W, H], dtype=np.float64)
    N = len(px)
    boxes = np.zeros((N, 4))
    for k in range(N):
        pts = px[k]
        ok = ~np.isnan(pts[:, 0])
        if ok.sum() < 8:
            boxes[k] = [0, 0, W, H]
            continue
        lo = pts[ok].min(axis=0)
        hi = pts[ok].max(axis=0)
        ext = np.maximum(hi - lo, min_px)
        c = 0.5 * (lo + hi)
        half = 0.5 * ext * (1.0 + margin)
        boxes[k] = [c[0] - half[0], c[1] - half[1],
                    c[0] + half[0], c[1] + half[1]]
    # temporal smoothing (5-tap moving average, edge-padded)
    ker = np.ones(5) / 5.0
    for c in range(4):
        boxes[:, c] = np.convolve(
            np.pad(boxes[:, c], 2, mode="edge"), ker, mode="valid")
    boxes[:, [0, 2]] = np.clip(boxes[:, [0, 2]], 0, W)
    boxes[:, [1, 3]] = np.clip(boxes[:, [1, 3]], 0, H)
    # MMPose top-down preprocess expands the box to the network's
    # input aspect (288:384) before cropping; feeding a distorted
    # crop measurably biases keypoints (a -70 px systematic y shift
    # on this portrait footage). Expand the short side, recenter.
    target = IN_W / IN_H
    for k in range(N):
        x0, y0, x1, y1 = boxes[k]
        w, h = x1 - x0, y1 - y0
        if w / h < target:
            nw = h * target
            cx = 0.5 * (x0 + x1)
            x0, x1 = cx - nw / 2, cx + nw / 2
        else:
            nh = w / target
            cy = 0.5 * (y0 + y1)
            y0, y1 = cy - nh / 2, cy + nh / 2
        boxes[k] = [np.clip(x0, 0, W), np.clip(y0, 0, H),
                    np.clip(x1, 0, W), np.clip(y1, 0, H)]
    return boxes


def run_pose(sess, frame, box):
    """RTMW ONNX is a SimCC export: outputs are per-keypoint x/y
    distributions over (IN_W*ratio, IN_H*ratio) bins; decode by
    argmax / ratio (MMPose SimCC convention), score = mean of the
    two peak values."""
    x0, y0, x1, y1 = box
    crop = frame[int(y0):int(y1), int(x0):int(x1)]
    if crop.size == 0:
        return None, None
    img = cv2.resize(crop, (IN_W, IN_H), interpolation=cv2.INTER_CUBIC)
    img = cv2.cvtColor(img, cv2.COLOR_BGR2RGB).astype(np.float32)
    img = (img - MEAN) / STD
    inp = np.transpose(img, (2, 0, 1))[None]
    simx, simy = sess.run(None, {"input": inp})
    simx, simy = simx[0], simy[0]                    # (133, W*r), (133, H*r)
    kx = np.argmax(simx, axis=1) / SIMCC_RATIO
    ky = np.argmax(simy, axis=1) / SIMCC_RATIO
    scores = (np.max(simx, axis=1) + np.max(simy, axis=1)) / 2.0
    kpts = np.stack([kx, ky], axis=1).astype(np.float64)
    kpts[:, 0] = kpts[:, 0] / IN_W * (x1 - x0) + x0
    kpts[:, 1] = kpts[:, 1] / IN_H * (y1 - y0) + y0
    return kpts, scores.astype(np.float64)


def ear(eye):
    """Eye aspect ratio from 6 points (iBUG eye order)."""
    def d(a, b):
        return np.linalg.norm(eye[a] - eye[b])
    return (d(1, 5) + d(2, 4)) / (2.0 * max(d(0, 3), 1e-9))


def main():
    char = json.load(open(sys.argv[1]))
    out_dir = sys.argv[sys.argv.index("--out") + 1]
    os.makedirs(out_dir, exist_ok=True)
    seat = char["seat"]
    model = os.path.join(seat, "v2", "models", "dw-ll_ucoco_384.onnx")
    sess = ort.InferenceSession(model, providers=["CPUExecutionProvider"])
    stage = np.load(char["v1_stage_npz"])
    image, src_idx = stage["image"], stage["src_idx"]
    N = len(src_idx)
    cap = cv2.VideoCapture(char["reference_video"])
    W = int(cap.get(cv2.CAP_PROP_FRAME_WIDTH))
    H = int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT))
    boxes = bbox_series(image, W, H)
    want = {int(s): k for k, s in enumerate(src_idx)}
    kpts_all = np.full((N, 133, 2), np.nan, dtype=np.float32)
    scr_all = np.zeros((N, 133), dtype=np.float32)
    i = -1
    while True:
        ok, frame = cap.read()
        if not ok:
            break
        i += 1
        if i not in want:
            continue
        k = want[i]
        kp, sc = run_pose(sess, frame, boxes[k])
        if kp is not None:
            kpts_all[k] = kp
            scr_all[k] = sc
        if k % 108 == 0:
            print(f"frame {k}/{N}", flush=True)
    cap.release()

    # ---- cross-validation vs BlazePose stage (shared body joints)
    pairs = [(0, 0), (5, 11), (6, 12), (11, 23), (12, 24),
             (9, 15), (10, 16), (15, 27), (16, 28)]
    dists = []
    stage_px = image * np.array([W, H])
    for dk, bk in pairs:
        d = np.linalg.norm(kpts_all[:, dk].astype(np.float64)
                           - stage_px[:, bk], axis=1)
        dists.append(d[~np.isnan(d)])
    dists = np.concatenate(dists)
    xval = {"median_px": float(np.median(dists)),
            "p90_px": float(np.percentile(dists, 90)),
            "frame_diag_px": float(np.hypot(W, H))}

    # ---- hands in finger_channels format
    hands = {}
    hand_rep = {}
    for side, off in (("Left", 91), ("Right", 112)):
        arr = np.full((N, 21, 3), np.nan)
        det = 0
        for k in range(N):
            hk = kpts_all[k, off:off + 21].astype(np.float64)
            hs = scr_all[k, off:off + 21]
            if hs[0] >= HAND_SCORE_MIN and hs[1:].mean() \
                    >= HAND_FINGER_MEAN_MIN:
                arr[k, :, 0] = hk[:, 0]
                arr[k, :, 1] = -hk[:, 1]
                arr[k, :, 2] = 0.0
                det += 1
        hands[side] = arr
        hand_rep[side] = {"detected": det, "total": N}

    # ---- face parameters from the 68 landmarks (face idx 23..90)
    face = kpts_all[:, 23:91].astype(np.float64)   # (N,68,2)
    fscore = scr_all[:, 23:91].mean(axis=1)
    fdet = fscore >= FACE_SCORE_MIN
    ear_r_img = np.array([ear(face[k, 36:42]) for k in range(N)])
    ear_l_img = np.array([ear(face[k, 42:48]) for k in range(N)])
    # subject faces camera: image-left eye = subject's RIGHT eye
    ear_subject_right, ear_subject_left = ear_r_img, ear_l_img

    def norm01(x, lo_pct=5, hi_pct=95):
        lo, hi = np.nanpercentile(x, lo_pct), np.nanpercentile(x, hi_pct)
        return np.clip((x - lo) / max(hi - lo, 1e-9), 0, 1)

    blink_r = 1.0 - norm01(ear_subject_right, 10, 92)
    blink_l = 1.0 - norm01(ear_subject_left, 10, 92)
    mouth_w = np.linalg.norm(face[:, 48] - face[:, 54], axis=1)
    lip_open = np.linalg.norm(face[:, 62] - face[:, 66], axis=1)
    jaw = norm01(lip_open / np.maximum(mouth_w, 1e-9))
    face_w = np.linalg.norm(face[:, 0] - face[:, 16], axis=1)
    smile = norm01(mouth_w / np.maximum(face_w, 1e-9))
    mouth_cy = 0.5 * (face[:, 48, 1] + face[:, 54, 1])
    corner_l = norm01((mouth_cy - face[:, 48, 1])
                      / np.maximum(mouth_w, 1e-9))
    corner_r = norm01((mouth_cy - face[:, 54, 1])
                      / np.maximum(mouth_w, 1e-9))
    brow_in_y = 0.5 * (face[:, 21, 1] + face[:, 22, 1])
    eye_cy = 0.5 * (face[:, 36:48, 1].mean(axis=1))
    brow_up = norm01((eye_cy - brow_in_y) / np.maximum(face_w, 1e-9))
    brow_down = 1.0 - brow_up
    width_ratio = mouth_w / np.maximum(
        np.nanpercentile(mouth_w, 90), 1e-9)
    pucker = np.clip(1.0 - width_ratio, 0, 1) * (1.0 - jaw)
    names = ["eyeBlinkLeft", "eyeBlinkRight", "eyeWideLeft",
             "eyeWideRight", "eyeSquintLeft", "eyeSquintRight",
             "jawOpen", "mouthSmileLeft", "mouthSmileRight",
             "mouthFunnel", "mouthPucker", "browInnerUp",
             "browDownLeft", "browDownRight", "cheekPuff"]
    zeros = np.zeros(N)
    vals = np.stack([blink_l, blink_r, zeros, zeros, zeros, zeros,
                     jaw, corner_l, corner_r, jaw * pucker, pucker,
                     brow_up, brow_down, brow_down, zeros], axis=1)
    vals[~fdet] = np.nan
    np.savez_compressed(os.path.join(out_dir, "donor_kpts.npz"),
                        kpts=kpts_all, scores=scr_all)
    np.savez_compressed(os.path.join(out_dir, "donor_hands.npz"),
                        Left=hands["Left"], Right=hands["Right"])
    np.savez_compressed(os.path.join(out_dir, "donor_face.npz"),
                        names=np.array(names), values=vals,
                        detected=fdet, ear_subject_left=ear_subject_left,
                        ear_subject_right=ear_subject_right)
    rep = {"hands": hand_rep,
           "face": {"detected": int(fdet.sum()), "total": N},
           "xval_vs_blazepose": xval,
           "model": os.path.basename(model)}
    with open(os.path.join(out_dir, "donor_report.json"), "w") as f:
        json.dump(rep, f, indent=1)
    print(json.dumps(rep, indent=1))


if __name__ == "__main__":
    main()
