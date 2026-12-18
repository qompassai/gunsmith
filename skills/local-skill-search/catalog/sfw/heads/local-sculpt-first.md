---
name: local-sculpt-first
description: "Sculpt-first hero character pipeline in Blender (the estate's local route for the industry ZBrush-class workflow): blockout -> high-res sculpt (primary/secondary/tertiary) -> manual retopology with authored loop clusters -> authored UV seams -> high-to-low bake (normal/AO/albedo) -> texture -> rig/skin -> estate gates. Use when a hero character needs sculpted form the parametric factory cannot author, when distilling a sculpt's lessons into factory spec (generative-first), or when diagnosing sculpt/bake/retopo failures. Proven end-to-end on Wrenna (industry-methods programme Lane 3, 2026-12-04); every rule below names the build moment and gate that proved it."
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-sculpt-first/SKILL.md (~1487 est. tokens)
- skill.yaml — 781 bytes
