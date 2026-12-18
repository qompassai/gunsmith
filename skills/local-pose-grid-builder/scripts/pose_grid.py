#!/usr/bin/env python3
"""Pose-grid builder: measured-position pose-grid construction.

numpy + PIL only (no cv2). Registration is FFT phase correlation with
parabolic subpixel peak refinement (the estate stand-in for ECC; see
references/cursor-rig-technique.md for the stated accuracy, measured by
the synthetic gate in fixtures/make_fixture.py).

Alignment convention (calibrated empirically): for reference R and
frame F, the normalised cross-power spectrum R * conj(F) / |.| has its
correlation peak at p; F rolled by p aligns F onto R. The shift
*applied* to each frame is reported per frame in pose-grid.json.

Usage:
    python3 pose_grid.py --frames DIR --out DIR [--columns N]
                         [--head-region x,y,w,h]
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image


# ---------------------------------------------------------------- shifts

def _wrap_signed(v, n):
    """Map an index in [0, n) to a signed offset in [-n/2, n/2)."""
    return v - n if v >= n // 2 else v


def _parabolic(fm, f0, fp):
    denom = fm - 2.0 * f0 + fp
    if denom == 0:
        return 0.0
    return float(np.clip(0.5 * (fm - fp) / denom, -1.0, 1.0))


def phase_correlation_shift(ref, img):
    """Return (dy, dx) to roll `img` by so it aligns onto `ref`.

    Subpixel via parabolic fit around the correlation peak on each axis.
    """
    f_ref = np.fft.fft2(ref)
    f_img = np.fft.fft2(img)
    cross = f_ref * np.conj(f_img)
    cross /= np.abs(cross) + 1e-12
    corr = np.fft.ifft2(cross).real
    h, w = corr.shape
    py, px = np.unravel_index(int(np.argmax(corr)), corr.shape)
    dy = _parabolic(corr[(py - 1) % h, px], corr[py, px], corr[(py + 1) % h, px])
    dx = _parabolic(corr[py, (px - 1) % w], corr[py, px], corr[py, (px + 1) % w])
    return (_wrap_signed(int(py), h) + dy, _wrap_signed(int(px), w) + dx)


def shift_image_rgb(img, dy, dx):
    """Shift an (H, W, C) float image by (dy, dx) via FFT phase ramp
    (exact for integer shifts, subpixel-capable, wrap-around)."""
    h, w = img.shape[:2]
    fy = np.fft.fftfreq(h)[:, None]
    fx = np.fft.fftfreq(w)[None, :]
    ramp = np.exp(-2j * np.pi * (fy * dy + fx * dx))
    out = np.empty_like(img)
    for c in range(img.shape[2]):
        out[:, :, c] = np.fft.ifft2(np.fft.fft2(img[:, :, c]) * ramp).real
    return out


# ------------------------------------------------------- template match

def ncc_match(search, template):
    """Normalised cross-correlation of `template` over `search` (both
    2-D float). Correlation numerator via FFT; local sums / sums of
    squares via an integral image. Returns (best_y, best_x, score_map)
    with subpixel refinement applied by the caller on the score map."""
    sh, sw = search.shape
    th, tw = template.shape
    # FFT linear correlation: correlate search with flipped template.
    fh, fw = sh + th - 1, sw + tw - 1
    corr = np.fft.irfft2(
        np.fft.rfft2(search, (fh, fw))
        * np.fft.rfft2(template[::-1, ::-1], (fh, fw)),
        (fh, fw),
    )
    # Valid top-left positions: corr index offset by (th-1, tw-1).
    num = corr[th - 1: th - 1 + (sh - th + 1), tw - 1: tw - 1 + (sw - tw + 1)]

    def integral(a):
        return np.pad(a, ((1, 0), (1, 0))).cumsum(0).cumsum(1)

    def window_sum(ii, hh, ww):
        return (ii[hh:, ww:] - ii[:-hh, ww:] - ii[hh:, :-ww] + ii[:-hh, :-ww])

    n = float(th * tw)
    local_sum = window_sum(integral(search), th, tw)
    local_sq = window_sum(integral(search * search), th, tw)
    t_sum = float(template.sum())
    t_sq = float((template * template).sum())
    denom = np.sqrt(np.maximum(local_sq - local_sum ** 2 / n, 0.0)
                    * max(t_sq - t_sum ** 2 / n, 0.0))
    mean_corr = num - local_sum * t_sum / n
    with np.errstate(invalid="ignore", divide="ignore"):
        score = np.where(denom > 1e-9, mean_corr / np.maximum(denom, 1e-12), -1.0)
    by, bx = np.unravel_index(int(np.argmax(score)), score.shape)
    return int(by), int(bx), score


def subpixel_peak(score, y, x):
    h, w = score.shape
    dy = dx = 0.0
    if 0 < y < h - 1:
        dy = _parabolic(score[y - 1, x], score[y, x], score[y + 1, x])
    if 0 < x < w - 1:
        dx = _parabolic(score[y, x - 1], score[y, x], score[y, x + 1])
    return y + dy, x + dx


# ---------------------------------------------------------------- build

def load_frames(frames_dir):
    paths = sorted(Path(frames_dir).glob("*.png"))
    if not paths:
        raise SystemExit(f"no PNG keyframes in {frames_dir}")
    imgs = []
    for p in paths:
        arr = np.asarray(Image.open(p).convert("RGB"), dtype=np.float64)
        imgs.append(arr)
    shape = imgs[0].shape
    for p, a in zip(paths, imgs):
        if a.shape != shape:
            raise SystemExit(f"canvas size mismatch: {p} {a.shape} != {shape}")
    return paths, imgs


def choose_columns(measured, columns):
    """measured: list of dicts with 'head_x'. Rule: sort frames by
    measured head x; target positions are `columns` evenly spaced
    values from min to max measured x; greedily assign, in target
    order, the nearest still-unused frame to each target. Returns the
    selected frame indices in ascending head-x order."""
    order = sorted(range(len(measured)), key=lambda i: measured[i]["head_x"])
    if columns is None or columns >= len(order):
        return order
    xs = [measured[i]["head_x"] for i in order]
    targets = np.linspace(min(xs), max(xs), columns)
    used, picked = set(), []
    for t in targets:
        best = min((i for i in order if i not in used),
                   key=lambda i: abs(measured[i]["head_x"] - t))
        used.add(best)
        picked.append(best)
    return sorted(picked, key=lambda i: measured[i]["head_x"])


def feathered_cell(plate, frame, cx, cy, radius_in, radius_out):
    h, w = plate.shape[:2]
    yy, xx = np.mgrid[0:h, 0:w]
    dist = np.sqrt((xx - cx) ** 2 + (yy - cy) ** 2)
    alpha = np.clip((radius_out - dist) / max(radius_out - radius_in, 1e-9), 0.0, 1.0)
    alpha = alpha * alpha * (3.0 - 2.0 * alpha)  # smoothstep feather
    return plate * (1.0 - alpha[:, :, None]) + frame * alpha[:, :, None]


def save(arr, path):
    Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8)).save(path)


def build(frames_dir, out_dir, columns=None, head_region=None):
    paths, imgs = load_frames(frames_dir)
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    h, w = imgs[0].shape[:2]
    grays = [im.mean(axis=2) for im in imgs]

    # Head template region: configured, or the auto patch (upper-centre)
    # when none is configured. Resolved BEFORE registration because
    # registration must exclude the head band (see below).
    if head_region is None:
        tw_, th_ = max(w // 8, 8), max(h // 8, 8)
        hx, hy = w // 2 - tw_ // 2, h // 8
        head_region = (hx, hy, tw_, th_)
    hx, hy, tw_, th_ = head_region

    # (a) Register each keyframe to the first by phase correlation ON
    # THE BODY: the correlation is computed on the strip below the head
    # band only. Whole-frame correlation locks onto the moving head
    # (the strongest distinct feature) and aligns heads instead of
    # bodies — measured in the gate: shift error grew by exactly the
    # head displacement per frame. The source technique likewise
    # registers (ECC) "on the body".
    body_y0 = min(hy + th_, h - 16)
    shifts = [phase_correlation_shift(grays[0][body_y0:, :], g[body_y0:, :])
              for g in grays]
    registered = [shift_image_rgb(im, dy, dx)
                  for im, (dy, dx) in zip(imgs, shifts)]
    reg_gray = [im.mean(axis=2) for im in registered]
    template = reg_gray[0][hy:hy + th_, hx:hx + tw_]
    # Search band: full width, vertically the template band widened by
    # one template height on each side (heads move mainly sideways in
    # a cursor/portrait rig; the band keeps the match unambiguous).
    sy0 = max(0, hy - th_)
    sy1 = min(h, hy + 2 * th_)

    # (b) Measure head position per registered frame.
    measured = []
    for i, g in enumerate(reg_gray):
        by, bx, score = ncc_match(g[sy0:sy1, :], template)
        fy, fx = subpixel_peak(score, by, bx)
        measured.append({
            "frame": paths[i].name,
            "frame_index": i,
            "shift_applied_dy": round(shifts[i][0], 3),
            "shift_applied_dx": round(shifts[i][1], 3),
            "head_x": round(fx + tw_ / 2.0, 3),
            "head_y": round(sy0 + fy + th_ / 2.0, 3),
            "match_score": round(float(score[by, bx]), 4),
        })

    # (c) Choose grid columns by measured head x-position.
    picked = choose_columns(measured, columns)

    # (d) One plate (per-pixel median of registered frames — the moving
    # head cancels) + feathered-mask blend of each selected frame.
    plate = np.median(np.stack(registered), axis=0)
    save(plate, out / "plate.png")
    r_in = max(tw_, th_) * 0.6
    r_out = max(tw_, th_) * 1.4
    cells = [feathered_cell(plate, registered[i],
                            measured[i]["head_x"], measured[i]["head_y"],
                            r_in, r_out) for i in picked]
    grid = np.concatenate(cells, axis=1)
    save(grid, out / "pose-grid.png")

    # Debug contact sheet: the selected registered frames, in column
    # order; positions are annotated in the sidecar JSON, not pixels.
    sheet = np.concatenate([registered[i] for i in picked], axis=1)
    save(sheet, out / "contact-sheet.png")

    columns_meta = []
    for col, i in enumerate(picked):
        m = dict(measured[i])
        m["column"] = col
        m["cell_x_offset"] = col * w
        columns_meta.append(m)
    meta = {
        "method": {
            "registration": "FFT phase correlation on the body strip below the "
                            "head band, parabolic subpixel peak fit",
            "head_measurement": "normalised cross-correlation (FFT numerator, "
                                "integral-image normalisation), parabolic subpixel fit",
            "column_rule": "sort by measured head x; targets evenly spaced in "
                           "measured-x between min and max; greedy nearest unused "
                           "frame per target",
            "plate": "per-pixel median of registered frames",
            "blend": "feathered (smoothstep) elliptical mask around measured "
                     "head centre, inner radius 0.6*max(template w,h), outer 1.4*",
            "flow_inbetweens": "not implemented (optional in source technique; "
                               "off by default per spec — omitted entirely)",
        },
        "head_region_xywh": list(head_region),
        "canvas_wh": [w, h],
        "frames": measured,
        "columns": columns_meta,
    }
    (out / "pose-grid.json").write_text(json.dumps(meta, indent=2) + "\n")
    (out / "contact-sheet.json").write_text(
        json.dumps({"columns": columns_meta}, indent=2) + "\n")
    return meta


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--frames", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--columns", type=int, default=None)
    ap.add_argument("--head-region", default=None,
                    help="x,y,w,h of the head template patch in the first frame")
    args = ap.parse_args(argv)
    region = None
    if args.head_region:
        parts = [int(v) for v in args.head_region.split(",")]
        if len(parts) != 4:
            ap.error("--head-region must be x,y,w,h")
        region = tuple(parts)
    meta = build(args.frames, args.out, args.columns, region)
    print(json.dumps({"columns": len(meta["columns"]),
                      "frames": len(meta["frames"])}, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
