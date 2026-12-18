---
name: local-sculpt-first
description: "Sculpt-first hero character pipeline in Blender (the estate's local route for the industry ZBrush-class workflow): blockout -> high-res sculpt (primary/secondary/tertiary) -> manual retopology with authored loop clusters -> authored UV seams -> high-to-low bake (normal/AO/albedo) -> texture -> rig/skin -> estate gates. Use when a hero character needs sculpted form the parametric factory cannot author, when distilling a sculpt's lessons into factory spec (generative-first), or when diagnosing sculpt/bake/retopo failures. Proven end-to-end on Wrenna (industry-methods programme Lane 3, 2026-12-04); every rule below names the build moment and gate that proved it."
metadata:
  content_label: sfw
---

# Sculpt-First Hero Pipeline (Blender, local route)

Source lane: `~/workspace/industry-methods-programme-20261204/sculpt-first/`
(build script `tools/build_sculpt_first.py`, gates `tools/gates.py`,
bend battery `tools/bend_battery.py`). Subject of record: Wrenna.
Blender OFFICIAL build on primo only (PATH/Arch build segfaults on IK).

## Stage discipline (dependency order IS the discipline)

1. **Blockout** — primitives/lathe profiles at keeper proportions.
   Identity lock Step 0 is checked HERE (head/total ratio, palette),
   before any detail. Portrait governs; conflicts reported.
2. **Sculpt** — primary (proportion masses) → secondary (named feature
   strokes: nose, brow, sockets, cheeks, lips, chin) → tertiary (fold
   ridges, micro-noise). Every stroke is named; an unnamed lump is a
   defect. Scripted strokes (gaussian falloff along normals) are the
   code surface; the same strokes by hand in Sculpt Mode are the hand
   surface (dual-usability).
3. **Voxel remesh** unifies the sculpt — then **de-terrace**: voxel
   remesh terraces, and a normal bake transfers the terracing as
   visible strata (run10 render). Cure proven run11: smooth shading +
   2 neighbour-average iterations (factor 0.5) before bake.
4. **Retopology** — authored clean quads; loop rings CLUSTER at
   eyes/mouth bands, neck, waist, shoulder/elbow/wrist, knee. Quad
   census is mechanical (per partition: polys vs quads; sphere poles
   are the only sanctioned triangles).
5. **UV** — authored seams (cylindrical body/limbs, spherical head),
   deterministic; no smart-project in a gated build.
6. **Bake** — see Bake law below. Normal + AO selected-to-active from
   the de-terraced high; albedo by EMIT self-bake.
7. **Texture** — palette from the keeper census; face albedo painted
   in UV space at computed feature coordinates.
8. **Rig + skin** — band/proximity weights; DISPOSE census (entropy,
   max influences ≤4, weight sums), A10.1 bend battery, A10.2 census,
   twin-run at 1e-6 tolerance (byte-identity is NOT claimed: float LSB
   noise + Cycles PNG bytes differ run to run).

## Bake law (all rules gate-proven in Lane 3)

- **Albedo never comes from selected-to-active diffuse.** Two confirmed
  failure modes: (a) ~20% black ray-miss pixels at lathe profile
  mismatch bands; (b) voxel remesh does not carry the sculpt's
  vertex-colour albedo — s2a diffuse returned uniform grey (227,227,227)
  while the palette said otherwise (run5, pixel-census evidence).
  Albedo route of record: **EMIT bake of the low mesh's own vertex
  colours** (its retopo-stage palette assignment), in the SAME material
  tree as the other bakes.
- **Non-selected-to-active bakes process every selected object.** A
  stray selected object with no active image node (the high sculpt is
  the usual suspect) kills the bake with "No active image found"
  (probe-isolated, run9; two earlier theories — bake-order flipping,
  material swapping — were tested and DISPROVEN). Rule: deselect-all,
  then select only the bake target, before any self-bake.
- **Bake variance is a gate, not a hope.** A flat normal map is a
  failed bake: log sampled pixel variance per bake (healthy ≈0.12 in
  Lane 3; flat = ~0). Identical hashes across two different parts'
  normal maps = both flat (run1 defect).
- **Active-node retargeting:** assign `node_tree.nodes.active` to the
  per-kind node object; assigning `.image` on the active node also
  works but conflates targets — prefer per-kind nodes.
- Ray/cage for s2a from a lathe retopo: max_ray_distance 0.15,
  cage_extrusion 0.06 (0.08/0.04 left miss bands).

## Headless Blender traps (probe-verified)

- **Edit-mode selection priming:** the first EDIT entry in a headless
  session initialises BMesh selection all-selected; mesh `select`
  flags set in object mode are ignored and a delete removes EVERYTHING
  (probe: 54 marked, 362 deleted). Prime first: EDIT → select_all
  DESELECT → OBJECT, then set flags, then EDIT → operate. (Hair-cap
  cut, Lane 3 runs 2-3.)
- **Never combine a stdin-pipe file transfer with a backgrounded
  launch in one primo-ssh call** — the `&` backgrounds the whole remote
  chain, ssh closes, and the transfer lands as a 0-byte file that
  Blender happily "runs" (happened twice, runs 2 and 7). Transfer,
  hash-verify, launch: three separate calls.
- **`pgrep -f blender` waiter loops match their own shell** — check
  for the binary, not the pattern.

## Sculpt → factory distillation (generative-first)

The sculpt is the quality probe; what it teaches becomes factory spec:
keeper proportion ratios as spec constants, loop-cluster placements as
retopo/factory topology rules, palette assignments as foundry palette
keys, stroke lists (feature, centre, radius, depth) as a portable
"sculpt recipe" a factory morph can approximate. A sculpt result is
evidence about the bar, not a shippable pipeline stage, until distilled.

## Honest limits (Lane 3 verdict)

Scripted-stroke sculpting reached construction grade, not hero grade:
organic subtlety (asymmetry, skin micro-structure, garment drape logic)
is where hand sculpting hours live. Budget sculpt-first for heroes
only; factory-first remains the fleet route. See the lane VERDICT.md.
