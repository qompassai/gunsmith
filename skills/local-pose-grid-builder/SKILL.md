---
name: local-pose-grid-builder
description: "Builds a measured-position pose grid from keyframe PNGs: registers keyframes to the first frame by FFT phase correlation on the body, measures each frame's head position by normalised cross-correlation template matching, picks grid columns by measured head position rather than time, blends the selected frames onto one median plate with a feathered mask, and emits a debug contact sheet with a sidecar annotation JSON. Use when building a pose grid, a cursor rig, or a 2D companion rig or portrait rig whose keyframe grid must be spaced by measured head position, or when keyframes for a pose grid need body registration before compositing."
license: MIT
metadata:
  category: animation-motion
  content_label: sfw
---

# Pose Grid Builder

## References index

- `references/cursor-rig-technique.md` — the technique as the estate
  spec of record: registration → measured head-position columns →
  feathered-mask blend onto one plate → contact-sheet check, with
  source attribution (Moh4696/open-3d-skills, MIT).

## What it does

`scripts/pose_grid.py` (numpy + PIL only; no cv2) turns a directory of
same-canvas keyframe PNGs into a pose grid whose columns are spaced by
**measured head position**, not by frame order or time:

1. **Register** each keyframe to the first by FFT phase correlation
   (parabolic subpixel peak fit) computed on the body strip below the
   head band — whole-frame correlation locks onto the moving head and
   aligns heads instead of bodies. Per-frame applied shifts are
   reported. This is the estate stand-in for the source technique's
   ECC registration; the gate below measures its accuracy.
2. **Measure** each registered frame's head position by normalised
   cross-correlation of the head template patch (FFT numerator,
   integral-image normalisation, parabolic subpixel fit) within a
   search band around the template's row.
3. **Choose columns**: sort frames by measured head x; target
   positions are evenly spaced in measured-x between the min and max;
   greedily assign the nearest still-unused frame to each target.
4. **Blend** each selected frame onto one plate (the per-pixel median
   of the registered frames, in which the moving head cancels) with a
   feathered (smoothstep) mask around the measured head centre.

Optical-flow in-betweens from the source technique are **not**
implemented (optional there, off by default per the adoption spec);
the spring-driven player is out of scope — this is a builder, not a
runtime.

## When to use it

Building or rebuilding the keyframe grid for a 2D companion rig or
portrait rig (cursor-rig style), where poses must sit at measured head
positions so a player can interpolate by position. Not for video
frame extraction, not for 3D rigs, and not a player.

## Inputs / outputs contract

```sh
python3 scripts/pose_grid.py --frames DIR --out DIR \
    [--columns N] [--head-region x,y,w,h]
```

- `--frames DIR`: keyframe PNGs, all the same canvas size, named so
  sorted order is frame order.
- `--head-region x,y,w,h`: the head template patch in the first
  frame. Omit for the auto patch (upper-centre, `W/8 × H/8` at
  `y = H/8`) — prefer the explicit region; auto is a fallback.
- `--columns N`: target column count (default: all frames).

Outputs in `--out`:

- `pose-grid.png` — one row, one cell per column, each cell the plate
  with that column's head feather-blended in.
- `plate.png` — the median body plate.
- `contact-sheet.png` — debug sheet of the selected registered
  frames in column order.
- `pose-grid.json` — per-frame applied shift and measured head
  position/match score, per-column source frame and measured head
  position, and the full method record.
- `contact-sheet.json` — sidecar annotation for the contact sheet
  (positions live here, never drawn into pixels).

## Gate (re-runnable)

```sh
python3 fixtures/make_fixture.py --out /tmp/pose-grid-fixture
python3 scripts/pose_grid.py --frames /tmp/pose-grid-fixture \
    --out /tmp/pose-grid-out --columns 5 \
    --head-region <from fixture.json>
```

The fixture plants a head disc at known x positions plus known body
jitter. Passing numbers (2026-12-13, tolerance 1.0 px): recovered
shifts within 0.024 px of planted jitter, measured head positions
within 0.015 px of ground truth; the naive time-order/no-registration
control shows 3.003 px max head error on the same frames. Full record:
`~/workspace/x-adoptions-bundle-20261213/evidence/Q2b.md`.
