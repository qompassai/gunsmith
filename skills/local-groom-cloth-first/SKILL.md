---
name: local-groom-cloth-first
description: Groom discipline (scalp→guides→clumps→baked hair cards) and cloth-first costume construction (2D pattern→sew→simulate→skin) for estate characters, Blender local route. Proven end-to-end on Sadie in industry-methods lane 9 (2026-12-04). Use when building hair as a groom, baking hair cards, or drafting/sewing/simulating a garment instead of modelling it.
metadata:
  content_label: sfw
---

# Groom + Cloth-First (estate adaptation of the industry methods)

Source lane: `~/workspace/industry-methods-programme-20261204/groom-cloth/`
(EXPLORATION.md / VERDICT.md / ADAPTATION.md). Scripts beside this file:
`groom_build.py`, `cloth_build.py`, `census_render.py`, `verify_controls.py`
(Blender 5.3 official build on primo; run via stdin through primo-ssh).

## References index

Load this body first; open references on demand.

- `references/contact-rules.md` — failure-derived contact rules
  for cloth on an animated, skinned character (margins, thin
  parts, opposed surfaces, pose clearance, self-contact,
  stability/rest), re-authored from three-drape (Apache-2.0),
  plus its port-verification shape for any future solver port.

## Hair — the discipline (XGen/Ornatrix grammar, local carrier)

1. **Scalp first.** Fit a scalp surface to the head (Sadie: ellipsoid from her
   foundry head sections). No strands without a scalp.
2. **Guides are the groom.** ~56 guides for a bob, grouped into **clumps**
   (8 × 7). Guides are a kept asset (curve object), not a build intermediate.
3. **Interpolate + clump.** 12 children/guide; children spread at root,
   converge and pull toward the clump centroid curve toward the tip
   (clump pull 0.18 at tip in the proven build).
4. **Bake to cards.** One ribbon card per child; width tapers root→tip
   (17 mm → ~5 mm at 672-card density for a bob); **UV v: root = 0, tip = 1**
   on every card; `card_id` + `clump_id` INT point attributes on the mesh.
5. **COLOR_0 is mandatory.** Factory materials read palette via vertex
   colour. Cards without COLOR_0 render white-striped (proven defect, v1).
   Fill COLOR_0 from the character palette (Hair, lerped to HairShine near
   root) before assigning the factory Hair material.
6. **Skin 100% Head** (estate hair convention: Head-dominant), Armature
   modifier on the estate armature.
7. **Known limits (do not oversell):** flat ribbons without an alpha strand
   texture read as strips at keeper distance; hairline coverage is NOT
   total (temple gaps) — the kensyouen shell fringe (one shell, slit-cut
   lower band) still wins hairline coverage by construction. Cards win on
   flow/clump art direction and per-strand data. A scalp under-cap +
   alpha card texture are the named missing pieces.

## Cloth — the tailor's route (Marvelous Designer grammar, local carrier)

1. **Draft the pattern as data first** (`groom-cloth-pattern/1`): pieces
   with real-world sizes, named seams, ease, seam allowance. Seam-length
   pairs must match within 5% — checked mechanically (control C3).
2. **Sew = wrap + weld.** Wrap pieces around the body using the character's
   own section radii + ease (Sadie: 22 mm ease); weld seam verts
   (remove_doubles at seam tolerance) — weld count is the stitch census.
3. **Pins AFTER the weld, BY GEOMETRY.** Pin indices captured before a weld
   are invalid (proven defect: right sleeve fell to the hip, v2). Pin the
   neckline/shoulder ring by height, sleeve rings by their station-circle
   radius (|dist − ring_r| < 12 mm). Sleeves additionally need an elbow
   baste pin in the Blender route because the armscye is welded, not sewn
   with MD's seam strength — record the baste as a fitting aid.
4. **Simulate:** Blender cloth, quality 5, mass 0.35, tension/compression
   12, bending 0.6, collision vs the body mesh (thickness_outer 4 mm,
   cloth distance_min 6 mm), 40 frames, apply final frame.
5. **Skin by nearest-vertex weight transfer** from the modelled outfit of
   record (same garment class), then Armature modifier.
6. **Census with BVH surface distance, never nearest-vertex** (nearest
   vertex overstates distance on sparse body meshes — proven: 27 mm
   nearest-vertex vs 15.6 mm true surface median). Report inside/outside
   counts; penetration pockets (Sadie: 79/440 verts, armscye/underarm)
   are a named residual, not a silent pass.

For cloth resting or moving against the animated body — margin
sizing, thin parts (hands), opposed surfaces (hand-on-hip,
arm-against-ribs), pose clearance in clips, and self-contact —
the failure-derived contact rules live in
`references/contact-rules.md`; consult them before tuning solver
parameters against a contact defect.

## Verifier controls (ship with every use)

- C1 card root-map: planted v-root destruction must flag every card;
  clean build flags 0. (Orientation-by-head-centre-distance is a REJECTED
  check: bob tips curl toward the face — 77/336 false positives.)
- C2 skinning: posed Head bone must move the card centroid; the unskinned
  guide curves are the negative control (must not move).
- C3 seam lengths: a planted 12% seam stretch must be flagged at the 5%
  tolerance.

## Dual usability

Code surface: the three build scripts are deterministic (fixed seed;
cloth drape stats reproduced across runs) and parameterised at the top.
Hand surface: every stage is an ordinary Blender object (guides = curves,
pattern = data + grids, pins = a vertex group named `Pin`) a human can
open, adjust, and re-run from the stage they changed.
