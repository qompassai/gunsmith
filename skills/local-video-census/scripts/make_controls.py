#!/usr/bin/env python3
"""make_controls.py — synthesise the video-census ground-truth controls.

Three controls with planted, known properties:

  pillarbox.mp4  1280x720 @24fps, 8 s, NO audio stream.
                 0-4 s: a 896x720 testsrc2 centred in a black canvas
                 (planted active box: w=896 h=720 x=192 y=0).
                 4-8 s: full-frame testsrc2 (planted box: full frame).
                 Exercises: geometry segmentation + the no-audio
                 NOT MEASURED path.
  held.mp4       640x360 @24fps, 4 s, one PNG frame looped, encoded
                 LOSSLESSLY (libx264 crf 0). Planted duplicate ratio
                 = 95/96 ~= 0.99. (A lossy encode of the same frozen
                 source reads ~0.81 — encoder reconstruction noise,
                 measured during this tool's construction; lossless
                 encoding makes the planted ground truth exact.)
                 Exercises: cadence classification (held-frame dominant).
  montage.mp4    640x360 @30fps, 6.5 s, alternating white/black shots
                 of planted lengths 1.0 / 2.0 / 0.5 / 3.0 s (planted
                 cuts at 1.0, 3.0, 3.5 s) + a continuous 440 Hz tone.
                 Full-scale luma steps are deliberate: ffmpeg's scene
                 score is a luma/chroma difference measure and matched-
                 luma hue cuts can score under threshold (measured
                 during this tool's construction: red->green < 0.05).
                 Exercises: cut census recovery + a silence-free
                 audio census.

Usage: python3 make_controls.py OUT_DIR
Fully local ffmpeg lavfi synthesis; no downloads, no playback.
"""

import os
import subprocess
import sys


def run(cmd):
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        print(proc.stderr[-2000:], file=sys.stderr)
        raise SystemExit("ffmpeg failed: %s" % " ".join(cmd[:4]))


def main():
    out = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else "controls")
    os.makedirs(out, exist_ok=True)

    # --- pillarbox.mp4 ---
    run(["ffmpeg", "-v", "error", "-y",
         "-f", "lavfi", "-i", "color=c=black:s=1280x720:r=24:d=4",
         "-f", "lavfi", "-i", "testsrc2=s=896x720:r=24:d=4",
         "-f", "lavfi", "-i", "testsrc2=s=1280x720:r=24:d=4",
         "-filter_complex",
         "[0:v][1:v]overlay=192:0[pa];[pa][2:v]concat=n=2:v=1:a=0[out]",
         "-map", "[out]", "-c:v", "libx264", "-pix_fmt", "yuv420p",
         os.path.join(out, "pillarbox.mp4")])

    # --- held.mp4 ---
    frame = os.path.join(out, "_held_frame.png")
    run(["ffmpeg", "-v", "error", "-y",
         "-f", "lavfi", "-i", "testsrc2=s=640x360:d=0.05",
         "-frames:v", "1", frame])
    run(["ffmpeg", "-v", "error", "-y", "-loop", "1", "-framerate", "24",
         "-i", frame, "-t", "4", "-c:v", "libx264", "-crf", "0",
         "-pix_fmt", "yuv420p", os.path.join(out, "held.mp4")])
    os.remove(frame)

    # --- montage.mp4 ---
    cmd = ["ffmpeg", "-v", "error", "-y"]
    for colour, dur in (("white", 1.0), ("black", 2.0), ("white", 0.5),
                        ("black", 3.0)):
        cmd += ["-f", "lavfi", "-i",
                "color=c=%s:s=640x360:r=30:d=%s" % (colour, dur)]
    cmd += ["-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:d=6.5",
            "-filter_complex", "[0:v][1:v][2:v][3:v]concat=n=4:v=1:a=0[v]",
            "-map", "[v]", "-map", "4:a", "-c:v", "libx264",
            "-pix_fmt", "yuv420p", "-c:a", "aac",
            os.path.join(out, "montage.mp4")]
    run(cmd)

    print("controls written to %s: pillarbox.mp4 held.mp4 montage.mp4" % out)


if __name__ == "__main__":
    main()
