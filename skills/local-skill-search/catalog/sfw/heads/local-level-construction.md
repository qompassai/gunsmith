---
name: local-level-construction
description: >-
  Construct a playable level from pieces, across media: blockout/greybox
  first, then modular-kit assembly, tiles + tilemaps + collision, tile-room
  construction, 3D set dressing, and 2.5D layered construction (character
  parts × depth layers × stage pieces) — with the traversal half authored
  and gated as first-class artefacts (playable bounds, collision/blocking,
  entrances/spawns, camera bounds, interactive props), never implied by the
  picture. Route E plates (local-environments) are one route inside this
  skill, not the whole of it. Use when building, blocking out, tiling,
  dressing, or gating a level, room, arena, stage, or map for any estate
  game. Trigger keywords: level construction, blockout, greybox, modular
  kit, tileset, tilemap, tile room, collision authoring, spawn points,
  camera bounds, set dressing, 2.5D stage.
origin_lane: estate
content_label: sfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Level Construction — a level is pieces, assembled and traversable

The general level-construction skill, commissioned as C4 in
`~/workspace/extraction-creation-skills-20261206/ADAPTATION-REPORT.md`
(§2 Levels, §3 amendment 10, §4/C4). It is grounded in a census of what
the estate actually has (§0) — procedures below are marked with the
evidence they rest on, and gaps are named as gaps, never papered over
with plausible-sounding invention.

Plain-English version: a character is parts assembled into a whole
(the parts-assembly doctrine, adaptation report §1); **a level is the
same shape**. A level is assembled from pieces — bands, rooms, tiles,
kit pieces, props — each with a name, a place in a declared layout, and
a role. And a level is not its picture: the **traversal half**
(playable bounds, collision, entrances/spawns, camera bounds,
interactivity) is authored, recorded, and gated alongside the visual
half. A beautiful room the player cannot enter, leave, or be framed in
is not a level; it is a plate.

## 0. Census of record — what exists, what does not (2026-12-06)

Derived by survey, not improvised. Re-check before citing as current.

**Exists and is load-bearing:**

- **Route E plates** (`local-environments`): env-lock/1 → five
  scroll-factored bands → BG-UNIFY-1 → ambient spec → frozen
  `environment-package/1`, gates E-G1…E-G9, deterministic toolchain
  (`env_layers.py`, `env_intake.py`, `env_composite.py`,
  `env_freeze.py`). This is the estate's one proven environment route
  — and it is **visual only**: its own skill records "No 3D set
  profile yet" and that no game shell consumes the package yet.
- **MoonDeep plate-level packages** (`local-plate-level-packages`):
  the one worked consumer. A plate is decomposed into bands with a
  **0-differing-pixel round trip**, frozen with a sha256 manifest,
  gated by the consumer suite + the 9-gate `level_dump` stream
  (PKG-VERIFY, LR-RESOLVE, LR-REF, LR-SHAPE, LR-FREEZE, LR-CLASS,
  LR-BAND, LR-BLOCH, LR-TWIN), a planted tamper control tripped by
  name, a twin freeze, and an OE-1b ambient census. Admission is the
  Owner's eye after viewing; main stays untouched until then.
- **`level-record/1`** (design of record:
  `~/workspace/level-record-design-20261201/DESIGN.md`): the composing
  level format. It references a frozen environment package by hash
  and holds the one authored content that exists nowhere else —
  **placements and exits** — under the founding rule: *every placed
  id resolves in its home registry at load, or the load refuses,
  naming the id.* Anchors are a tagged union: plate profile
  `{space: "stage-frame", band, x, y}`; set profile
  `{space: "set", piece, point, offset}`. Layering is derived, never
  stored. Validator gates LR-* are specified; the worked example is
  the Niflheim waystation record. Note its own §9(e): no frozen
  plate-profile package existed to cite at design time — the
  MoonDeep chamber package above is the plate route's landed form.
- **Desperado's town** (Godot 4.7; `local-desperado`; src mirror at
  `~/workspace/desperado-build-20261103/src-mirror/scripts/town.gd`):
  the estate's one worked **code-built traversable level**. Geometry
  is data: `BUILDINGS` as `[x, y, w, h, colour, roof_colour]` boxes
  that are *drawn and collided* from the same rows; `StaticBody2D`
  gates whose `CollisionShape2D.disabled` flips with pass state
  (north gate closed at midnight, east at dusk — traversal changes
  with state, from the same data); named cache/witness positions as
  data tables; world bounds constants (`WORLD_W`, `GROUND_TOP`);
  a plate texture behind the geometry as vista. Its gates are the
  headless selftest/smoke playthroughs in the desperado skill —
  a scripted player actually traverses entry → exit.
- **MoonDeep's chapter levels** (`~/workspace/moondeep-levels-20261127/
  RECORD.md`): proof that "level" also means the campaign layer —
  six chapters, each with entry conditions, objectives, and an
  `advance_chapter` that **refuses with `ChapterIncomplete`** until
  every objective stands, proven by a scripted-player walk test that
  plays every level entry → exit. Traversal gating as refusal, not
  as hope, is estate practice.
- **Aseprite tileset surface** (`local-tiger-style-aseprite`): exactly
  one tileset capability in the estate — the CLI `--export-tileset`
  flag (v1.3-beta21+) and the scripting API's tileset objects. It
  exports tiles; it is not a tilemap, collision, or room procedure.

**Named gaps (no estate machinery exists — §8 collects them):**

- **No tileset/tilemap skill, tool, or worked level exists.** No
  estate level has ever been built from a TileMap. §4 below is
  therefore a *procedure to be proven on its first consumer*, written
  from the estate's general disciplines (data-driven geometry,
  palette-of-record, fail-closed gates), not from a measured teardown.
- **No modular-kit artefact exists**: no kit manifest, no piece
  catalogue with sockets/pivots, no kit-built room. §3 is likewise
  first-consumer procedure.
- **`environment/1` factory class is spec-only** (commission C5) and
  **`env-set/1` / the 3D set profile is paper**: house-style 3D
  ensemble and emissive grammars exist as grammar skills, but no set
  has been built and frozen as a package a level-record can compose
  under the set anchor profile. §6 is procedure + grammar references,
  not a proven route.
- **No general traversal validator exists.** `level-record/1`
  validates placements/exits *resolution*; nothing yet validates
  that a spawn is inside bounds, that collision covers a doorway, or
  that camera bounds contain the playable area. §7 specifies those
  checks as gates a first consumer must implement and plant controls
  for — until one does, they are **HELD-UNTESTED**, not PASS.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-level-construction/SKILL.md (~7158 est. tokens)
