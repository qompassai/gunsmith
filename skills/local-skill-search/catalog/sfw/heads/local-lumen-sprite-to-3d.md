---
name: local-lumen-sprite-to-3d
description: >-
  Drive lumen's parametric 2D-sprite-to-3D character factory, the
  production route: identity lock against the keeper-governed foundry spec,
  build_character.py (D-654 builder) authoring skeleton, weights and the
  Fac_ panel from the spec, panel completion by panel algebra, R-6 springs
  derive+probe, and the A10.1/A10.2 gates, exporting glTF/GLB-first.
  Trigger when the Owner asks to build a character from a foundry spec, run the
  parametric factory or fleet rig builds, complete a Fac_ panel, derive
  springs, or export a built character to an engine.
content_label: sfw
---



# Lumen Sprite-to-3D

Turn a 2D sprite into a high-quality, editable 3D character — not a static
mesh dump. The factory keeps the 2D art as the design authority (identity
lock), builds every character parametrically from her foundry spec, and
exports one canonical model through thin per-engine adapters.

> **Status 2026-12-01: PRODUCTION ROUTE.** The parametric factory is the
> standing production route and has built and gate-passed fleet bodies:
> second-cast batches 1 and 2 (Cordelia, Kaisa, Katya, Manon; Sadie,
> Valentina, Vivienne, Yuna, Zuzana) plus Alma's produced artefact on the
> parametric/one-import route
> (`~/workspace/fleet-buildout-20261201/RIGS-BATCH1-RECORD.md`,
> `RIGS-BATCH2-RECORD.md`, `PRINCIPALS-RECORD.md` §2.5 — census, bend
> battery, panel and springs gates PASS).
>
> **Correction, 2026-12-01 (rule 13):** the previous status block —
> ~~"Status 2026-10-03: architecture phase … No 3D MCP tools have shipped
> yet — do not claim sprite→3D conversion works end to end"~~ — was FALSE
> by the date of this correction and is struck. The parametric builds
> cited above supersede it. Two further claims from that era are likewise
> superseded, in place, below: the "Mixamo-compatible skeleton" as the
> canonical-base description, and the "10 canonical portrait emotions" as
> the face surface.

> **Terminology:** platform terms follow the estate register at
> `~/workspace/engine-terminology-20261103/TERMINOLOGY.md` (D-655) —
> estate-neutral text uses the glTF terms (morph targets, skin, node).

## Locked decisions (the Owner's calls — do not relitigate)

- **Parametric factory**, not single-view neural reconstruction.
- **Mature set is the default target.** Canonical base and identity pipeline
  are built for the mature companions first; base set is a later variant.
- **glTF/GLB is the canonical interchange.** Blender, Unity, Unreal, and
  Godot all import it natively. One rigged model + thin adapters — never N
  independently generated models.
- **Canonical armature by construction** (supersedes "Mixamo-compatible
  skeleton", struck 2026-12-01). The builder authors the skeleton from the
  spec in the same pass as weights and panel; there is no separate
  skeleton-fitting or retarget-compatibility promise. Bone names on the
  second-cast builds are `mixamorig:`-prefixed and those artefacts census
  at 54 joints (RIGS-BATCH1/2); Alma's produced artefact carries 162 bones
  and 339 morph targets (PRINCIPALS-RECORD.md §2.5). Counts are
  per-artefact census facts, never a universal constant — census the
  artefact in front of you.
- **The face surface is the `Fac_` panel, completed by panel algebra**
  (supersedes the "10 canonical portrait emotions" expression set, struck
  2026-12-01). The base panel of record carries 56 `Fac_` keys
  (`panel-completion-cure-20261201/RECORD.md` §1). The parametric builder
  authors 36 `Fac_` targets per girl from her spec's morphs list
  (RIGS-BATCH2 hand-off); the 21 base-only keys a build lacks are
  constructed from the girl's OWN stored deltas by the panel algebra —
  sparse measured relations, never vertex data transported from the base
  or another girl (panel-completion-cure §§1–2). After completion the
  second-cast body meshes census 57 `Fac_` targets (36 built + 21
  constructed; RIGS-BATCH1), and Alma's artefact passes panelbar 56/56
  keys (PRINCIPALS-RECORD.md §2.5). The 2D portrait-emotion templates
  remain 2D recipe material; they are not the 3D face surface.
- First working export gate: **Blender** (free, scriptable, where models get
  finished). Then Unity, Unreal, Godot. VRM, FBX, and USD/USDZ adapters after
  the glTF path is proven.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-lumen-sprite-to-3d/SKILL.md (~4112 est. tokens)
- references/backlog.md — 909 bytes
- skill.yaml — 767 bytes
