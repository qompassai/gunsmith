---
name: local-finish-tranches
description: >-
  Run a per-girl finish tranche on the Prima pilot template: author an
  append-only lightmap UV (TEXCOORD_2 — the pin's TEXCOORD_1 is a live
  toon data channel and is never overwritten), bake AO in Cycles behind
  a planted control and cross-check it against the estate estimator,
  audit the hair per girl against her own keeper (the D-H1 pattern),
  prove toon integration by pixel-diff, and preserve the rig by
  accessor byte-identity — with frame-class captioning (rule 9)
  throughout. Use when finishing a character artefact, running a finish
  tranche for a cast member, authoring a lightmap UV set, or baking AO
  for a pin GLB. Trigger keywords: finish tranche, TEXCOORD_2,
  lightmap UV, AO bake, occlusionTexture, D-H1 hair audit, toon
  integration, finished-class.
origin_lane: ntranch
content_label: nsfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Finish Tranches — the Prima pilot template, per girl

A finish tranche takes one girl's admitted pin from construction
grade to finished grade. Construction grade on the pilot was
measured to be a **surface deficit**, not a geometry or rig deficit:
bare `baseColorFactor` skin/cloth, no baked occlusion anywhere.
The pilot (Prima, 2026-12-01) proved finished grade is achievable
in this estate; hair construction is the one surface that did not
reach it, for a measured geometric reason (§4).

**Canon pin first:** her admitted pin GLB + blend + bundle manifest
hashes, and her keeper portrait. The keeper portrait governs
characteristics. Official Blender build for any IK-carrying work.
Rule 4: constants marked Prima-shaped below are re-derived per girl,
never templated. Rules 9/10/13 in force throughout.

## (a) Lightmap UV — append-only TEXCOORD_2

- **The pin's TEXCOORD_1 is a toon data UV, unusable for AO and
  never overwritten.** On Prima's pin it is quadrant-partitioned
  (Body / Face / Garment / Hair bands) and is the toon path's live
  data channel; measured as a lightmap set it fails outright
  (multi-claim 0.9124). Overwriting it would break the toon
  integration gate (§5). The B3-era finding "estate GLBs carry no
  TEXCOORD_1" was measured on an older artefact and does not
  transfer to pins — re-measure on the serving artefact.
- Author the lightmap set **append-only as TEXCOORD_2**, following
  the estate tool's island rule: islands = vertex-connected
  components; flattening = projection onto the covariance
  eigen-plane (the other two eigen-planes as deterministic
  fallbacks; an island refusing all three is a named refusal);
  shelf packing at uniform density; FacePlate islands at a density
  weight (Prima: 2× — a Prima-shaped constant, re-derive).
- The estate tool `render3d-lightmap-uv` authors TEXCOORD_1 and
  refuses (fail-closed, correctly) both a pre-existing set and a
  hair island it cannot flatten. Hair handling: the target set is
  the skin/face/garment primitives (Prima: 31); hair is excluded
  from the authored set, and the tool's missing hair-exclusion mode
  is a named follow-on for its owning lane, not a reason to force it.
- **Bar (multi-claim, texel-exact census at 1024² —
  `render3d-finish census --in <glb> --texcoord 2 --grid 1024`):
  ≤ 0.01 per surface group.** Prima achieved: Body **0.0055**, Face **0.0000**,
  Garment **0.0042**. Coverage bar ≥ 0.08 per group: Prima Body
  0.193, Garment 0.305 pass; **Face 0.0499 vs 0.08 is a named
  shortfall, not waived** — 52,372 texels serve the FacePlate; the
  shortfall is share of a shared atlas, not consumability, and
  raising it means shrinking body/garment. Record a shortfall the
  same way: measured, named, unwaived.
- Controls: a copy with the authored set stripped must fail the
  gate by name; a copy with one primitive's UV collapsed to a point
  must show that primitive's coverage ≈ 0. Twin authoring run must
  be byte-identical (Prima: `dadd6fb0…` both runs).
- Two authoring designs were measured and rejected on Prima
  (per-part two-plane: multi-claim 0.119; four-chart per-vertex:
  0.160, seam-stretch dominated) — the island rule is what passes,
  which corroborates the estate tool's design. Do not substitute a
  cheaper unwrap without measuring it against the bar.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-finish-tranches/SKILL.md (~3298 est. tokens)
