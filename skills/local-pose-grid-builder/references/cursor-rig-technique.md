# Cursor-Rig Technique — Estate Spec of Record

Measured-position pose-grid construction for 2D companion / portrait
rigs. This file is the estate's spec of record for the technique; the
implementation of record is `../scripts/pose_grid.py`.

## Attribution

Technique source: **Moh4696/open-3d-skills**, `skills/cursor-rig/`,
HEAD `abb53d23`, licensed **MIT** (Copyright (c) the open-3d-skills
contributors; permission notice per the MIT licence — use, copy,
modify, merge, publish, distribute, sublicense, and/or sell, with the
copyright and permission notices included). The estate implementation
is written fresh from the technique description; no source code is
copied. First cited in the estate in
`~/workspace/x-tier-list-review-20261213/drafts/virtual-clock-frame-capture.md`
(companion technique).

## The technique

1. **Registration on the body.** Align every keyframe to a reference
   keyframe by content registration (the source uses ECC) computed on
   the body, so the body is stationary across the set and only the
   head moves. Estate implementation: FFT phase correlation with
   parabolic subpixel peak refinement, computed on the strip below
   the head band. Whole-frame correlation is a known failure mode: it
   locks onto the moving head (the strongest distinct feature) and
   aligns heads instead of bodies — the estate gate measured shift
   error growing by exactly the head displacement per frame before
   the body-strip restriction was applied.
2. **Measured head position.** Locate the head in each registered
   keyframe by template matching (estate: normalised cross-correlation,
   FFT numerator + integral-image normalisation, parabolic subpixel
   fit) of a head patch taken from the reference frame, searched
   within a band around the patch's row.
3. **Columns by measured position, not time.** Grid columns are
   chosen by measured head x-position: sort by measured x, take
   target positions evenly spaced in measured-x between min and max,
   and assign the nearest unused keyframe to each target. Frame order
   and timestamps play no part in the spacing.
4. **Feathered-mask blend onto one plate.** Build one body plate
   (estate: per-pixel median of the registered frames — the moving
   head cancels) and blend each selected frame's head region onto it
   with a feathered (smoothstep-falloff) mask centred on the measured
   head position, producing one grid cell per column.
5. **Contact-sheet check (debug).** Emit a contact sheet of the
   selected frames in column order as the human/debug check surface,
   with measured positions carried in a sidecar JSON — annotation is
   data, not pixels baked into the sheet.

## Out of scope / not adopted

- **Optical-flow in-betweens** are part of the source technique; in
  this adoption they are optional and off by default, and the estate
  builder does not implement them.
- **The spring-driven player** is a runtime, not a builder; it is out
  of scope for this skill entirely.

## Measured accuracy (estate gate, 2026-12-13)

Synthetic fixture (head disc at known x positions, known body jitter,
tolerance 1.0 px): phase-correlation registration recovered the
planted jitter with max error **0.024 px**; template-match head
measurement matched ground truth with max error **0.015 px**. The
naive time-order, no-registration control on the same frames showed
max head-position error **3.003 px**. Fixture generator:
`../fixtures/make_fixture.py`. Evidence:
`~/workspace/x-adoptions-bundle-20261213/evidence/Q2b.md`.
