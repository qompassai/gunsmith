#!/usr/bin/env python3
# Adapted from htdt/godogen (MIT), HEAD 07eaa1d11e82dc15bfdee1fcda994ec09cb6d965.
# Fresh estate re-implementation; behaviour re-derived, code written for this skill.
#
# MIT License
#
# Copyright 2026 Alex Ermolov
#
# Permission is hereby granted, free of charge, to any person obtaining a copy of
# this software and associated documentation files (the "Software"), to deal in
# the Software without restriction, including without limitation the rights to
# use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
# of the Software, and to permit persons to whom the Software is furnished to do
# so, subject to the following conditions:
#
# The above copyright notice and this permission notice shall be included in all
# copies or substantial portions of the Software.
#
# THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
# IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
# FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
# AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
# LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
# OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
# SOFTWARE.
"""Cut a rectangular grid image into one PNG per cell.

Usage:
    python3 grid_slice.py <input> -o <output_dir> [--grid 2x2] [--names "a,b,c,d"]

Cells are emitted in row-major order. Without --names they are numbered
01.png, 02.png, ... Leftover pixels on the right/bottom edge (when the
image size is not an exact multiple of the grid) are dropped, matching
integer cell sizing.
"""

import argparse
import json
import sys
from pathlib import Path

from PIL import Image


def slice_grid(src, output_dir, cols, rows, names=None):
    """Slice *src* into a cols x rows grid under *output_dir*; return result dict."""
    if cols < 1 or rows < 1:
        return {"ok": False, "error": f"grid dimensions must be >= 1, got {cols}x{rows}"}
    total = cols * rows
    if names is not None and len(names) != total:
        return {"ok": False,
                "error": f"--names has {len(names)} entries, grid is {total} cells"}

    with Image.open(src) as opened:
        img = opened.convert("RGBA")
    cell_w, cell_h = img.size[0] // cols, img.size[1] // rows
    if cell_w == 0 or cell_h == 0:
        return {"ok": False, "error": f"image {img.size} too small for {cols}x{rows} grid"}

    out = Path(output_dir)
    out.mkdir(parents=True, exist_ok=True)
    paths = []
    for index in range(total):
        row, col = divmod(index, cols)
        box = (col * cell_w, row * cell_h, (col + 1) * cell_w, (row + 1) * cell_h)
        label = names[index] if names else f"{index + 1:02d}"
        target = out / f"{label}.png"
        img.crop(box).save(target)
        paths.append(str(target))
    return {"ok": True, "cells": total, "cell_size": f"{cell_w}x{cell_h}", "paths": paths}


def parse_grid(text):
    parts = text.lower().split("x")
    if len(parts) != 2:
        raise ValueError(f"grid must look like COLSxROWS, got {text!r}")
    return int(parts[0]), int(parts[1])


def main(argv=None):
    parser = argparse.ArgumentParser(description="Slice a grid image into individual PNGs")
    parser.add_argument("input", help="Input grid image")
    parser.add_argument("-o", "--output", required=True, help="Output directory")
    parser.add_argument("--grid", default="2x2",
                        help="Grid layout COLSxROWS, e.g. 2x2, 3x3, 2x4 (default 2x2)")
    parser.add_argument("--names", default=None,
                        help="Comma-separated cell names without .png (default: 01, 02, ...)")
    args = parser.parse_args(argv)

    try:
        cols, rows = parse_grid(args.grid)
    except ValueError as exc:
        print(json.dumps({"ok": False, "error": str(exc)}))
        return 2
    names = [n.strip() for n in args.names.split(",")] if args.names else None
    result = slice_grid(Path(args.input), Path(args.output), cols, rows, names)
    print(json.dumps(result))
    return 0 if result.get("ok") else 1


if __name__ == "__main__":
    sys.exit(main())
