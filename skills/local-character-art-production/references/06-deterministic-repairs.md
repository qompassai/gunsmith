# 06 — Deterministic repair toolkit

Principle: regeneration re-rolls identity, pose, and cleanliness to
fix what is often a 2,000-pixel problem. When a defect is
**measurable and local**, repair it in pixels, prove the repair with
a diff audit, and keep every other pixel byte-identical. Every repair
ships as a script on disk (rerunnable, inspectable), never as an
untracked interactive edit.

## When deterministic beats generative

- Segment proportions off (head/torso/legs vs the governing plan)
- A color family off its recorded target (hair too dark/muted)
- Residue, speckle, matte contamination, halo fringes
- A wrong emblem/flag/insignia inside an intact patch field
- Background defects: seams, drawn divider lines, keying pockets
- Off-grid slicing damage in extracted frames (foreign slivers,
  speckle, geometry mismatch between frame groups)
- A single missing variant in an otherwise finished set (transplant)

Escalate to regeneration when the defect is the design itself, the
pose family, or the expression — things pixels can't invent.

## The repairs

### Segment re-proportioning
Piecewise-linear vertical remap per cell at landmark knots
(crown/chin/belt/sole), premultiplied-alpha sampling (supersample
and average), alpha re-thresholded to the sheet's binary convention.
Preconditions: all cells share one body template (verify on multiple
rows — faces change, bodies don't). Audits: exactly 1 component per
cell after; every cell still spans its full row range; background
byte-identical where background in both versions (0 mismatches);
divider/border rows untouched. Watch items: repeating textures
(braid weave) change pitch inside scaled bands — check it reads as
taper, not damage; outfit elements crossing a knot (long jacket over
a compressed torso) — crop-verify they don't crumple.

> **Example (light-show).** A chibi matched fleet height exactly
> (182 px) but her head measured +34% and legs −25% vs the governing
> plan. Knots 4/90/136/185 → 4/69/120/185 fixed all segments to
> within ±2 px of target with zero design change. When the user's
> reference turned out to be one specific character rather than the
> fleet median, the same remap re-ran to her measured knots
> (4/71/106/185). Record:
> `~/workspace/light-show-ux/two-model-convergence/lattice_chibi_proportions.md`.

### Color grading to a recorded target
Per-channel gain on a feathered region mask (hue/sat windows define
the family; Gaussian-feathered weights so no step appears at the
border; protected zones — eyes, emblems, props — explicitly
excluded). Measure before (proves the defect), grade, measure after
(Δ per channel + ΔL vs target), and confine the diff: changed px
only inside the mask's weight field, 0 in protected zones, alpha
byte-identical. Hard mask edges seam across hair — feather, and use
tight exclusion bands rather than broad boxes.

> **Example (light-show).** A promoted redraw's hair measured mean
> L 0.218 against the recorded lightened target 0.282 (calibration:
> the sampling discipline reproduced the record's 0.281 first).
> Gains ×1.20/×1.38/×1.34 on the hair mask → L 0.271, per-channel
> Δ ≤ 3.5, 0 changed px in the flag-patch box or the cable zone.

### Rendered-not-generated emblems
Flags, insignia, and logos must be *correct*, and generators draw
plausible wrong ones. Render the emblem deterministically at high
supersample (20×) in the patch's rectified space — official colors,
official geometry — transfer the original field's broad shading
(luminance fit over its near-white pixels), perspective-warp onto
the field quad, and composite through an eroded, feathered mask so
the original frame/border survives. Diff audit: changed px confined
to the field bbox; the first pass's feather ghost (a pale remnant of
the old emblem at the field edge) is the known failure — tighten
the mask and extend the quad past the old emblem's reach.

> **Example (light-show).** A sleeve patch became an exact Taegeukgi
> (official #CD2E3A / #0047A0, correct trigram corners) this way:
> 2,755 changed px, all inside the patch field, 0 elsewhere.

### Deep-clean of a contaminated still
Frequency-ordered palette snap (proximity clustering; frequent
colors stay exact; **face core protected and verified pixel-identical
after**), strong-cast flood (every key-colored cast pixel replaced
by its non-cast neighbor majority, iterated to convergence),
strict despeckle (majority-of-neighbors rules), silhouette halo pass.
Report before/after: unique colors, isolated-px counts per region,
cast-px counts, face-core changed px = 0, alpha byte-identical.
Know the floor: a small dithered source stays grainy past a point —
that verdict triggers the clean-redraw route (`02-anchors.md`), not
a third cleaning pass.

> **Example (light-show).** Magenta-matte contamination striping a
> figure: 825 strong-cast px → 4 (the 4 inside the protected face
> core, original tones); unique colors 324 → 114; isolated px
> −70% overall, −87% in the silhouette band; face core 0 changed px.

### Background-only repaint
Drawn divider lines / seams between figures: flood-fill repaint of
the background family to the pure key color from the borders,
touching background-classified pixels only. **Assert the figure
components are byte-identical before/after** — that assertion is
the repair's license.

### Frame extraction repair
For frames sliced from an existing animation with slicing damage:
connected-component cleanup (keep the single main figure component;
delete foreign slivers/speckle — record comps/px removed per frame),
then geometry normalization (scale to the standard height, baseline
align, bbox-center; **nearest-neighbor for pixel-art sources** —
smoothing filters destroy the character of the art). Frames that
measure clean get translation only, pixels otherwise byte-identical.

### Region transplant (last-resort variant fill)
When one variant of a finished set can't be generated (refusal) and
a sibling variant shares geometry: transplant the differing region
(e.g. the mouth) from the sibling file at verified-aligned
coordinates (≤1 px) under a small feathered mask — the rest of the
frame stays pixel-for-pixel the gated original. Label it in the
provenance as a composite; it closes a gap, it doesn't fake a gate.
