#!/usr/bin/env python3
"""Labelled comparison sheet: source frames vs captured frames, side by side.

Builds a contact sheet pairing frame N of directory A with frame N of
directory B (matched by sorted frame-*.png order), each pair labelled with
its frame index. Used to eyeball frame alignment between a source sequence
and a virtual-clock capture of the same surface.

Usage:
    python3 compare_sheet.py --a DIR --b DIR --out FILE
        [--count 8] [--label-a source] [--label-b captured] [--thumb-width 400]
"""

import argparse
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


def frame_files(directory: Path):
    return sorted(directory.glob("frame-*.png"))


def load_font(size: int):
    try:
        return ImageFont.load_default(size=size)
    except TypeError:  # older Pillow without size parameter
        return ImageFont.load_default()


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--a", required=True, type=Path)
    ap.add_argument("--b", required=True, type=Path)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--count", type=int, default=8, help="max pairs to show (evenly spaced)")
    ap.add_argument("--label-a", default="A")
    ap.add_argument("--label-b", default="B")
    ap.add_argument("--thumb-width", type=int, default=400)
    args = ap.parse_args()

    a_files = frame_files(args.a)
    b_files = frame_files(args.b)
    if not a_files or not b_files:
        print(f"compare_sheet: no frame-*.png in {args.a} or {args.b}", file=sys.stderr)
        return 1
    n = min(len(a_files), len(b_files))
    if n <= args.count:
        idxs = list(range(n))
    else:
        idxs = sorted({round(i * (n - 1) / (args.count - 1)) for i in range(args.count)})

    font = load_font(16)
    label_h = 24
    gap = 8
    rows = []
    max_row_w = 0
    total_h = 0
    for idx in idxs:
        pair = []
        for files in (a_files, b_files):
            im = Image.open(files[idx]).convert("RGB")
            scale = args.thumb_width / im.width
            im = im.resize((args.thumb_width, max(1, round(im.height * scale))))
            pair.append(im)
        row_h = max(im.height for im in pair) + label_h
        row_w = pair[0].width + gap + pair[1].width
        rows.append((idx, pair, row_h))
        max_row_w = max(max_row_w, row_w)
        total_h += row_h + gap

    sheet = Image.new("RGB", (max_row_w, total_h), (24, 24, 24))
    draw = ImageDraw.Draw(sheet)
    y = 0
    for idx, pair, row_h in rows:
        draw.text((2, y + 3), f"frame {idx} — {args.label_a}", fill=(255, 220, 120), font=font)
        draw.text((pair[0].width + gap + 2, y + 3), f"frame {idx} — {args.label_b}", fill=(160, 220, 255), font=font)
        sheet.paste(pair[0], (0, y + label_h))
        sheet.paste(pair[1], (pair[0].width + gap, y + label_h))
        y += row_h + gap

    args.out.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(args.out)
    print(f"compare_sheet: {len(rows)} pairs -> {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
