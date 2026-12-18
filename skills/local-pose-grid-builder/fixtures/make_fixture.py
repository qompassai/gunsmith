#!/usr/bin/env python3
"""Synthetic gate fixture for the pose-grid builder.

Draws a simple "character": a fixed body plate (torso rectangle + skirt
of texture dots on a uniform background with low-amplitude deterministic
noise for registration texture) and a distinct head disc at KNOWN x
positions. Each frame is then rolled by a KNOWN body-jitter shift.
Ground truth is written to fixture.json in the output directory:
planted head centres (pre-jitter; the positions a correct registration
+ measurement must recover), planted jitter per frame, and the head
template region for frame 0.

    python3 make_fixture.py --out DIR
"""
import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image

W, H = 240, 180
HEAD_Y = 58
HEAD_R = 18
HEAD_XS = [35, 55, 75, 95, 115, 135, 155, 175, 195]
JITTERS = [(0, 0), (2, 1), (-1, 2), (3, -1), (-2, -2),
           (1, 3), (-3, 1), (2, -2), (0, 2)]  # (dx, dy) per frame


def draw(head_x, rng):
    img = np.full((H, W, 3), 32.0)
    img += rng.normal(0, 3.0, (H, W, 1))  # registration texture
    # Body plate: torso + legs + texture dots (all fixed in body space).
    img[95:160, 90:150] = (70, 110, 160)      # torso
    img[160:172, 96:112] = (50, 50, 60)       # leg L
    img[160:172, 128:144] = (50, 50, 60)      # leg R
    for (dy, dx) in [(105, 100), (105, 135), (125, 115), (145, 100), (145, 135)]:
        img[dy - 3:dy + 3, dx - 3:dx + 3] = (200, 200, 90)
    # Head disc: distinct colour, sharp edge.
    yy, xx = np.mgrid[0:H, 0:W]
    disc = (xx - head_x) ** 2 + (yy - HEAD_Y) ** 2 <= HEAD_R ** 2
    img[disc] = (235, 80, 60)
    img[(xx - head_x - 6) ** 2 + (yy - HEAD_Y - 4) ** 2 <= 4] = (20, 20, 20)
    return img


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    rng = np.random.default_rng(20261213)
    frames = []
    for i, (hx, (jdx, jdy)) in enumerate(zip(HEAD_XS, JITTERS)):
        img = draw(hx, rng)
        img = np.roll(img, shift=(jdy, jdx), axis=(0, 1))
        name = f"frame-{i:02d}.png"
        Image.fromarray(np.clip(img, 0, 255).astype(np.uint8)).save(out / name)
        frames.append({"frame": name, "head_x": hx, "head_y": HEAD_Y,
                       "jitter_dx": jdx, "jitter_dy": jdy})
    truth = {
        "canvas_wh": [W, H],
        "head_region_xywh": [HEAD_XS[0] - HEAD_R - 4, HEAD_Y - HEAD_R - 4,
                             2 * HEAD_R + 8, 2 * HEAD_R + 8],
        "frames": frames,
    }
    (out / "fixture.json").write_text(json.dumps(truth, indent=2) + "\n")
    print(f"wrote {len(frames)} frames + fixture.json to {out}")


if __name__ == "__main__":
    main()
