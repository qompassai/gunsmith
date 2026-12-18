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
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: estate
  content_label: sfw
---

<!-- SPLIT AT NEXT MATERIAL EDIT — this SKILL.md exceeds the Agent Skills 500-line recommendation (511 total lines (488 body) at the 2026-12-12 census). At the next material edit, split the overflow into references/ rather than growing the body (Owner ruling 2026-12-12, conventions audit §11). -->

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

## 1. Doctrine — pieces, and two halves

1. **Pieces, named.** Every level is an inventory before it is a
   scene: bands, rooms, tiles, kit pieces, props — each piece named,
   each with its layout position, its pivot/socket or anchor, and the
   palette/material anchors it answers to (the parts-assembly
   doctrine applied to levels, adaptation report §1). A piece that
   is not in the inventory is not in the level.
2. **Two halves, both authored.** The *visual half* (what it looks
   like) and the *traversal half* (how it is moved through) are
   separate authored artefacts with separate gates. Neither is
   derived from the other by eyeballing: collision is not "traced
   from the art later", and art is not "stretched to fit the
   collision later". Where one data table can honestly serve both —
   Desperado's building rows are drawn *and* collided — that is the
   preferred shape, because the two halves then cannot drift.
3. **Geometry is data.** Layout lives in a readable, diffable,
   freezable record (a data table, a tilemap, a level-record), not
   only in an editor scene's binary state. Dual usability applies
   (estate doctrine): the level must be buildable to surgical
   precision through code *and* by a human by hand; a level only an
   editor can produce, or only a script can produce, is incomplete.
4. **Lock before layout.** Palette, light, scale references
   (character height against the room, door height, tile size) are
   locked before pieces are placed — for plates this is env-lock/1;
   for tile/kit/set levels it is the same act in the level's own
   record. A piece built before the lock is built twice.
5. **Freeze and refuse.** A finished level freezes as a hashed
   package/record a shell verifies before first frame. Any mismatch
   — hash, missing piece, unresolved placement, traversal check
   failed — is a **named refusal**, never a substitution, placeholder,
   or silent fallback (the level-record founding rule, generalised).

## 2. Blockout / greybox — the first artefact, always

Blockout precedes art in every medium. Its job is to prove the
traversal half while changing it is still cheap.

1. **Declare the skeleton first, in data:** playable bounds, room/
   area list with connections (exits), entrance/spawn points,
   camera bounds, and the scale references from the lock. This is a
   written record before any geometry — for a level-record title it
   is the draft placement/exit skeleton; for a code-built level it
   is the geometry data table (Desperado's constants + tables are
   the shape).
2. **Greybox with primitives only:** boxes/planes in flat grey (or
   the medium's equivalent — flat colour polygons in 2D), one per
   inventory piece, at final scale. No textures, no dressing, no
   lighting beyond readability. A greybox piece that needs art to be
   understood is the wrong shape.
3. **Walk it.** A scripted or manual traversal runs entrance →
   every exit, touches every interactive's position, and confirms
   the camera bounds frame the playable area. Estate precedent:
   Desperado's headless selftest/smoke and MoonDeep's scripted-player
   walk test. A blockout nobody has traversed is a drawing.
4. **Gate the blockout before dressing:** bounds contain all spawns
   and interactives; every exit is reachable from an entrance over
   the collision/blocking as authored (not as drawn); no blocking
   piece intrudes on a spawn. Record the verdict; dressing a failed
   blockout is forbidden — cure the skeleton, re-walk, then dress.
5. **The greybox stays.** It is kept beside the finished level as
   the traversal record of truth (construction class, captioned as
   such when shown). When art and traversal disagree later, the
   greybox + its walk record decide which moved.

## 3. Modular-kit assembly

*Status: first-consumer procedure — no kit artefact exists yet (§0).*

1. **The kit is a catalogue, not a folder.** Each kit piece records:
   name, dimensions on the level's grid/module unit, pivot/socket
   points (named, in piece-local coordinates — the level-side twin
   of the character part census's bone-local pivot rule), palette/
   material anchors, collision shape (authored per piece, §7), and
   its swap/variant group if any. A piece without a recorded socket
   cannot be assembled by a later lane, only admired.
2. **One module unit, declared in the lock.** All pieces are sized
   in integer multiples of it (walls, corners, doors, floors).
   Off-module pieces are named exceptions in the catalogue, with
   their reason — never silent.
3. **Assemble in the record.** A room/level built from the kit is a
   placement list against the catalogue (the level-record placement
   shape: piece id + anchor + facing), so assembly is diffable,
   freezable, and resolvable under the founding rule — an id the
   catalogue does not carry refuses at load, by name.
4. **Seams are gated like character seams.** Adjacent pieces are
   checked at assembly: socket parity (positions coincide), seam
   gaps at the assembled whole (render/read at judging size), and
   collision continuity across the joint (a seam the art hides but
   collision leaks through is a defect in the pieces, cured in the
   catalogue, not patched per-room).
5. **Variants are pre-authored.** Open/closed, intact/ruined,
   lit/unlit states exist as catalogue pieces or named state on the
   piece (Desperado's gates: one body, state flips its collision) —
   never drawn at runtime, never a second ad-hoc copy.

## 4. Tiles + tilemaps + collision

*Status: first-consumer procedure — the estate's only tileset surface
today is Aseprite's `--export-tileset` (§0). Nothing below claims a
proven estate tilemap route.*

1. **Tileset first, as a part sheet.** The tileset is authored like
   a character part sheet: one palette of record, the declared grid
   (tile size in the lock), every tile a named piece in a tile
   census (id, role — floor/wall/edge/door/decor —, palette check:
   no off-palette colours). Export via the Aseprite tileset route or
   the engine's tileset editor; the census is the artefact either
   way.
2. **Separate layers, separate jobs.** At minimum: ground, walls/
   blocking, decor, and an **interaction layer** (or object layer)
   carrying interactives, spawns, and triggers as data — never
   painted into decor tiles. A spawn baked into a picture is a spawn
   nobody can gate.
3. **Collision is its own layer, authored.** Tile collision shapes
   are declared per tile in the tileset (full, half, slope, one-way)
   *plus* a hand-authored blocking pass for anything tiles cannot
   express (door swings, state gates). Collision coverage is read
   from the collision layer, never inferred from wall tiles' art:
   a wall tile with no collision shape is a hole, and the census
   names it.
4. **Autotiling is presentation, not structure.** Edge/corner
   selection may be automated; the underlying tile census and
   collision do not change when the autotile rule changes. If
   re-running the autotiler changes traversal, the map was authored
   in the wrong layer.
5. **Engine note (Godot, the estate's tile engine of record via
   Desperado):** TileMap/TileMapLayer + TileSet physics layers are
   the native surface; author the TileSet's physics layer to match
   the collision census, and gate headlessly (the desperado
   selftest pattern) with a scripted traversal, not by opening the
   editor and looking.

## 5. Tile-room construction

A room is the tile-scale unit of assembly — the shape the adaptation
report names and no estate skill covered.

1. **Room = a bounded tile rectangle + a door list.** Each room
   records: its rectangle on the level grid, its tile layers (§4),
   and every door/opening as a named exit (position, width, target
   room or level exit, state if gated). A room with an opening that
   is not in its door list is not finished.
2. **Rooms connect on the grid.** Adjacent rooms share door
   positions exactly (socket parity, §3.4 at tile scale); a
   corridor is a room whose only job is connection, and it is in
   the inventory as one.
3. **Inside the room, traversal first:** floor area clear of
   blocking except as authored; every interactive reachable from a
   door without crossing blocking; spawn/entrance tiles never
   blocked; the room walkable door-to-door in the greybox walk (§2)
   before decor tiles are placed.
4. **Dress inside the lock:** decor tiles and props from the room's
   palette/material anchors only; unified light applies (§8) — a
   tile room is still one volume, not a grid of pictures.
5. **Freeze per level, census per room:** the level freeze carries
   the room list, and each room's tile census + door list are
   counted mechanically (tiles placed vs census, doors resolved vs
   door list), never eyeballed.

## 6. 3D set construction and set dressing

*Status: grammar + procedure. The set profile of level-record/1
(`{space: "set", piece, point, offset}` anchors) is designed; the
`environment/1` factory class is spec-only (C5); no frozen env-set
package has been composed by a level yet (§0).*

1. **Set pieces are kit pieces in 3D** (§3 applies unchanged):
   catalogue with dimensions, named anchor points, material anchors,
   authored collision per piece. Architecture (walls, floors,
   stairs) is kit; **dressing is placements** — props, furniture,
   clutter placed against set anchors under the founding rule.
2. **Dressing order:** silhouette pieces first (the large shapes the
   room reads by), then functional props (interactives — these are
   traversal, §7, and are placed before decoration), then surface
   dressing, then small clutter. Clutter never carries collision
   unless the record says so; a dressed set is re-walked (§2.3)
   because dressing is the usual way traversal silently breaks.
3. **One light over the set.** The unified-light bars apply (§8):
   the set, its dressing, and any character entering it are graded/
   lit as one volume. Per-piece private lighting that survives into
   the assembled set is a gate failure of the BG-UNIFY-1 kind.
4. **Grammar references, not restatements:** house-style ensemble
   (`local-house-style-3d-ensemble`) for multi-author set coherence,
   emissive 3D (`local-emissive-3d`) for dark-set light isolation,
   ambient life (`local-ambient-life`) for the set's ambient spec.
   Those skills own their grammars; this skill owns that a set is
   assembled, dressed, and traversal-gated at all.
5. **Performance/scale honesty:** piece counts, draw-relevant
   grouping, and the module unit are recorded in the set record;
   a set that only runs on the build machine is a construction
   defect named in the record, not discovered by the player.

## 7. The traversal half — first-class, gated artefacts

Every level, in every medium above, ships a **traversal record**
beside its visual artefact. Fields, each labelled authored /
measured / not present (the extraction-to-level hand-off discipline
from `local-environments`, applied at authoring time):

| Field | What must be authored |
|---|---|
| Playable bounds | The region the player can occupy, as data (rectangle, polygon, or tile extent) — smaller than or equal to the visual extent, always explicit |
| Collision / blocking | The blocking set as its own layer/data (§§3–4, 6); state-dependent blocking (gates, doors) named with its states |
| Entrances / spawns | Every entrance and spawn point: position, facing, and what arrives there; each inside bounds and unblocked |
| Exits | Every exit: position/anchor, target (resolved under the founding rule), and its gate condition if any |
| Camera bounds | The camera's allowed region/volume, containing the playable bounds' view needs; a camera that can leave the level and show void is a defect |
| Interactivity / props | Every interactive prop: position, trigger volume/condition, effect, and the registry id it resolves to where it is a placed artefact |
| Scale references | Character height, door/opening sizes, tile/module unit — the lock's numbers, checked against the built pieces |

**Traversal gates** (a level is not done with any missing; counts
mechanical, controls planted, per the verifier clause):

- **T-G1 Walk:** a scripted traversal (or, where no harness exists
  yet, a recorded manual walk) goes entrance → every exit and
  touches every interactive's trigger. Estate precedent: Desperado
  selftest/smoke; MoonDeep's scripted-player chapter walk.
- **T-G2 Containment:** every spawn, exit anchor, and interactive
  position is mechanically checked inside the playable bounds and
  outside the blocking set.
- **T-G3 Resolution:** every placement, prop id, and exit target
  resolves in its home at load, or the load refuses by name
  (level-record LR-RESOLVE/LR-REF where that format is used).
- **T-G4 Collision census:** blocking pieces/tiles counted against
  the authored collision layer; a visual wall with no blocking, or
  blocking with no visual or recorded reason, is named either way.
- **T-G5 Camera:** camera bounds checked against playable bounds
  and level extent; the four extreme camera positions are rendered
  and read for void/unbuilt space (construction-class frames,
  captioned as such).
- **T-G6 State traversal:** where blocking is state-dependent
  (Desperado's gates), the walk runs once per state that changes
  traversal, and each state's reachable set is recorded.
- **T-G7 Tamper/refusal control:** one byte flipped in the frozen
  level package, or one placement id renamed, must produce the
  named refusal (the plate-package tamper control is the proven
  shape). A freeze that cannot refuse is not a gate.

Until a general traversal validator exists (§0 gaps), T-G2/T-G4/T-G5
are implemented per consumer, in that consumer's gate suite, and
recorded **HELD-UNTESTED** in any level record that has not run
them. Claiming them from this skill's text alone is exactly the
failure this section exists to prevent.

## 8. Routes inside this skill, and the bars that apply

- **Route E plates** (`local-environments`) — the plate route: a
  level whose visual half is a frozen `environment-package/1`,
  composed by `level-record/1`, packaged per
  `local-plate-level-packages` where the consumer is MoonDeep.
  Route E owns the plate's construction and gates; this skill owns
  everything around it (blockout, traversal record, composition).
  A plate level still needs §7 in full — Route E consumes the
  visual half of a level packet; the shell owns the traversal half,
  and this skill is where that half is authored.
- **BG-UNIFY-1** (one palette, one light field over room,
  characters, and UI together) applies to every route here — tile,
  kit, set, plate — as a gate, not a style note. Its text lives in
  `local-environments`; do not restate or dilute it locally.
- **SiNiSistar-2 bar** (Niflheim D-1676/D-1677: illustrated/painterly
  environments under one unified atmospheric light and palette, the
  room reading as one volume) applies where it is ruled — pixel and
  painterly staging. It is an art bar judged by the Owner's eye;
  numeric proxies support only.
- **Visual verdict discipline** applies to every frame this skill
  produces for judgement: expected-vs-seen written before finals,
  frames captioned by class (fixture / construction / finished),
  quality language only on finished-class frames, and finished is
  the Owner's eye, never a lane's.
- **OE-1b** governs any flicker/ambient in a level (value-noise,
  never a square wave); the plate route's ambient census is the
  proven measurement shape.

## 9. The 2.5D construction — parts × layers × stage pieces

The adaptation report's named 2.5D gap: grammars described finished
2.5D pieces' behaviour; nothing assembled one. The construction:

1. **Three inventories, one level.** (a) *Character parts* — the
   figure's part census under the parts-assembly doctrine (pivot,
   draw order, palette anchors; from `local-character-art-production`
   Stage 1A / the puppet grammars as the medium requires).
   (b) *Depth layers* — the stage's layers with declared scroll
   factors and draw order (Route E's band table is the plate form:
   sky 0.00 / far 0.25 / mid 0.50 / stage 1.00 / near 1.50; a
   non-plate 2.5D stage declares its own table in the same shape).
   (c) *Stage pieces* — the kit/tile/prop pieces (§§3–5) each
   assigned to exactly one depth layer.
2. **Assembly rule:** a character stands *in* a layer (the stage
   band/layer), never between two undeclared ones; layering is
   derived from layer order + baseline position within the layer
   (the level-record layering rule), never stored per piece.
3. **Parallax is a layout claim, gated:** at the declared camera
   extremes, layers must not expose unbuilt edges (T-G5 at layer
   scale); scroll factors are recorded in the freeze, and the
   composed frame at zero parallax must equal the authored frame
   (the plate route's 0-differing-pixel round trip is the strict
   form of this gate).
4. **Traversal in 2.5D** is §7 unchanged, read in the stage layer:
   bounds, blocking, and spawns live in the stage layer's space;
   foreground (near) layers never carry blocking the player cannot
   see coming — a near-layer piece that occludes a hazard or a door
   is a construction defect, named at the assembly read.
5. **Assembly read:** the assembled scene is read at judging size
   as a whole (not layer by layer): one light (§8), parts complete
   under overlaps at pose extremes, no seam showing between stage
   pieces and the characters standing among them.

## 10. Workflow — one level, end to end

1. **Intake / hand-off.** If the level is informed by an extraction,
   consume the creation hand-off packet (`local-fathom-game-extract`):
   layout, bounds, collision, spawns, camera, props, scale — each
   labelled measured / derived / not extracted. A load-bearing
   *not extracted* field is named as a gap at intake, never
   improvised from the art.
2. **Lock.** Palette, light, framing, scale references, module/tile
   unit (§1.4). Hash-pin the lock where the route supports it.
3. **Blockout** (§2) → walk → gate. No dressing before this passes.
4. **Build the visual half by route:** plates (Route E), tiles
   (§§4–5), kit (§3), set (§6), 2.5D assembly (§9) — or a named
   composition of routes, with the composition in the record.
5. **Author the traversal half** (§7) as its own record; run
   T-G1…T-G7 as the consumer's machinery allows, recording
   HELD-UNTESTED honestly where it does not.
6. **Compose and freeze:** the level record/package cites every
   piece and package by hash; twin freeze; tamper control tripped
   by name.
7. **Verdict pack + admission:** construction-class frames
   captioned, expected-vs-seen written first, Owner's eye admits.
   A stopped admission leaves the target branch/main untouched —
   verify before any re-dispatch (the plate-package admission
   discipline).

## 11. Discriminators — do / don't

- **Don't** use this skill as a plate skill: if the whole task is a
  background plate/bands package, `local-environments` (and for
  MoonDeep packages, `local-plate-level-packages`) is the route;
  come here for the level around the plate.
- **Don't** confuse the campaign sense of "level" (MoonDeep's
  chapters: entry conditions, objectives, exit refusal) with the
  spatial sense — a real level usually needs both, and this skill
  covers the spatial construction plus the traversal/exit wiring
  the two senses share.
- **Don't** derive collision from art, spawns from pictures, or
  camera bounds from "what looks fine in the editor". Each is
  authored data or it does not exist.
- **Don't** claim a gate from this skill's text. Gates live in
  consumers' suites (plate package, desperado selftest, level_dump);
  where a consumer has none yet, the gate is HELD-UNTESTED (§7).
- **Don't** ship reference pixels: studied levels are measured, not
  copied (Route E P3 discipline, estate-wide here).

## 12. Named gaps and remainders (standing, until a lane closes them)

1. No tileset/tilemap worked example exists; §§4–5 are unproven
   procedure awaiting a first consumer (a Godot TileMap lane under
   the desperado pattern is the natural proof).
2. No modular-kit catalogue artefact exists; §3 awaits its first kit.
3. `environment/1` factory implementation is commission C5, not
   this skill; the 3D set profile (§6) has no frozen package yet.
4. No general traversal validator implements T-G2/T-G4/T-G5 across
   consumers; building one is a build commission, not a doc fix.
5. The weighted-mesh puppet runtime the 2.5D character leg can use
   sits on an unmerged branch (adaptation report C8); §9's character
   inventory does not depend on it, but rigged 2.5D assembly does.
6. No moving-camera level exists in the estate; camera bounds here
   are authored for bounded/static cameras, and a scrolling-camera
   level is a first consumer that must extend T-G5, not assume it.

## Clauses

- **Bloch:** this skill is mechanism (SFW). Worked examples and
  packages carry their own lane labels; an unlabelled NTRanch-origin
  package defaults nsfw-pure, and nothing here launders content
  across the line (level-record LR-BLOCH is the mechanical form).
- **Verifier:** every gate claimed ships a positive control the
  verifier must catch (planted tamper, renamed id, spawn outside
  bounds); anything countable is counted mechanically, never by a
  lane's own tally. Gates record as TRIPPED / HELD-UNTESTED /
  NOT RUN with evidence.
- **Canon pin:** the level's lock + freeze hashes are its pin;
  admission re-derives, never hand-edits, a pin.
- **Skill-trust:** record the outcome at lane close via
  `~/workspace/bin/skill-trust.py record` (self-reported unless a
  reviewer or independent verifier gated it).
