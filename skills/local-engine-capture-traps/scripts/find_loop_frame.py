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
"""Locate the best loop point in a directory of numbered frame PNGs.

Each frame is reduced to a small normalised embedding; candidate starts are
scored by the mean cosine similarity of a short window against the opening
window. Nearby high scorers are clustered, and among the surviving peaks the
latest one wins when it is nearly as similar as the best -- that maximises
loop length without giving up match quality.

Usage:
    python3 find_loop_frame.py <frames_dir> [--skip 10] [--top 5] [--min-gap 5]

Stdout is one JSON object: {"loop_frame": N, "similarity": S, "window": W,
"total_frames": T}. loop_frame is 1-based. Diagnostics go to stderr.
"""

import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

EMBED_SIZE = 32
MIN_SIM = 0.90
TOP_K = 10


def embed(path):
    """Return a unit-norm flattened thumbnail embedding for one frame."""
    with Image.open(path) as opened:
        thumb = opened.convert("RGB").resize((EMBED_SIZE, EMBED_SIZE))
    vec = np.asarray(thumb, dtype=np.float32).ravel()
    return vec / (np.linalg.norm(vec) + 1e-8)


def window_score(embeddings, candidate_start, window):
    """Mean cosine similarity of a window at candidate_start vs the opening window."""
    dots = [float(np.dot(embeddings[offset], embeddings[candidate_start + offset]))
            for offset in range(window)]
    return sum(dots) / window


def dedupe(candidates, min_gap):
    """Keep the strongest representative of each cluster spaced by min_gap."""
    kept = []
    for idx, sim in sorted(candidates, key=lambda c: -c[1]):
        if all(abs(idx - other) >= min_gap for other, _ in kept):
            kept.append((idx, sim))
    return kept


def find_loop(embeddings, skip, window, min_gap):
    """Return (index, similarity, peaks) for the best loop start, or (None, 0, [])."""
    n = len(embeddings)
    first, last = skip + window, n - window
    if first > last:
        return None, 0.0, []
    scored = [(start, window_score(embeddings, start, window))
              for start in range(first, last + 1)]
    peaks = dedupe(sorted(scored, key=lambda c: -c[1])[:TOP_K], min_gap)
    if not peaks:
        return None, 0.0, []
    best_sim = max(sim for _, sim in peaks)
    latest = max(peaks, key=lambda c: c[0])
    chosen = latest if best_sim - latest[1] < 0.01 else max(peaks, key=lambda c: c[1])
    return chosen[0], chosen[1], peaks


def main(argv=None):
    parser = argparse.ArgumentParser(description="Find the best loop frame in a PNG sequence")
    parser.add_argument("frames_dir", help="Directory containing numbered frame PNGs")
    parser.add_argument("--skip", type=int, default=10, help="Skip first N frames (default 10)")
    parser.add_argument("--min-gap", type=int, default=5,
                        help="Minimum frames between distinct candidates (default 5)")
    parser.add_argument("--top", type=int, default=5,
                        help="How many peaks to list on stderr (default 5)")
    args = parser.parse_args(argv)

    paths = sorted(Path(args.frames_dir).glob("*.png"))
    if len(paths) < args.skip + 2:
        print(json.dumps({"error": f"Not enough frames ({len(paths)}) for skip={args.skip}"}))
        return 1

    embeddings = [embed(p) for p in paths]
    for window in (7, 1):
        idx, sim, peaks = find_loop(embeddings, args.skip, window, args.min_gap)
        if idx is not None and sim >= MIN_SIM:
            print(json.dumps({"loop_frame": idx + 1, "similarity": round(sim, 4),
                              "window": window, "total_frames": len(paths)}))
            ranked = sorted(peaks, key=lambda c: -c[0])
            for rank, (cand, score) in enumerate(ranked[:args.top], start=1):
                tag = " <-- chosen" if cand == idx else ""
                print(f"  #{rank} frame {cand + 1}  sim={score:.4f}{tag}", file=sys.stderr)
            return 0

    print(json.dumps({"loop_frame": len(paths), "similarity": 0.0, "window": 0,
                      "total_frames": len(paths),
                      "note": "no good loop point found, using whole clip"}))
    print("  No good loop candidates, using whole clip", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
