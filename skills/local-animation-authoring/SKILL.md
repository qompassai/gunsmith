---
name: local-animation-authoring
description: >-
  Author animation across the estate's media — 2D rig,
  sprites/pixel, 3D skeletal, cel, GIF, and composite — under
  one discipline: shipped motion is a frozen deterministic
  spec (never a runtime generation), identity locks before
  motion, expression is whole-body, and no candidate is called
  finished until it has been compared against its source's
  actual motion. Per-medium routes name their format of record
  (torogao-motion-clip/2 for rig/skeletal clips, strip sheets
  for sprites, frame lists for cel/GIF) and their gates
  (sentinel pair, key-level diff, double-run determinism).
  Distilled from the estate's animation lanes including the
  2026-12-17 Godot conversion census (408 scene files, 2,791
  value tracks, 429 signal connections). Use when starting any
  animation work, converting animation out of an extracted
  title, or reviewing a motion candidate. Trigger keywords:
  animation authoring, motion clip, freeze, 2D rig, sprite
  strip, skeletal, cel animation, GIF loop, composite.
metadata:
  origin_lane: modapp-skills-mcp-20261217
  content_label: sfw
---

# Animation authoring — one discipline, six media

## The discipline (all media)

- **Frozen spec, not generation.** What ships is a frozen,
  deterministic artefact: the same inputs produce byte-identical
  motion on every run. Generative output is candidate-stage
  material only; it becomes shippable by being frozen into a
  spec and passing the gates below.
- **Identity before motion.** A character's identity lock
  (keeper reference, rig census) is a Step-0 gate. Motion built
  on an unlocked identity is rework.
- **Expression is whole-body.** A face change without the
  body's participation reads as a mask swap. Every expression
  state names its body component.
- **Source-realisation comparison.** Before anything is
  labelled finished-class, compare it against the source's
  actual motion (range, weight, timing) — internal numeric
  gates passing is not evidence the motion matches. The
  estate's standing counterexample: a delivered scene pair
  whose gates passed and whose motion was a fraction of the
  source's full-body movement; the Owner's eye rejected both.
- **Sentinel pair before population runs.** Any converter or
  batch authoring path first runs one engineered-PASS artefact
  and one engineered-FAIL artefact through the identical path.
  If the FAIL converts or the PASS refuses, the run is void.

## Per-medium routes

### 2D rig (parameter/deformer rigs)

- Census the rig before animating: parameters, groups, parts,
  deformers, art meshes — the counts are the rig's contract
  (a recovered rig on the estate record: 27 parameters /
  8 groups / 28 parts / 50 deformers / 61 art meshes).
- Author against parameters, not pixels; a motion is a
  parameter curve set. Physics (pendulum/spring secondaries)
  is derived from the rig's own settings, never hand-faked
  per clip.

### Sprites / pixel

- The strip is the unit: fixed frame size, fixed count,
  assembled deterministically. A strip passes only if posture
  AND expression visibly change across it — a strip that only
  bobs is a fail, however smooth.
- Palette and frame geometry are locked at intake; a
  mid-strip palette change is a defect, not a style.

### 3D skeletal

- Clips are channel data over a named rig (bone set + hash);
  a clip without its rig definition is unusable. Convert and
  freeze into the clip format of record with the rig census
  attached.
- Bend/physics batteries gate the rig before clips are
  authored on it; expression components pass only from
  judged-size stills with the moving mechanism named and
  probe-verified.

### Cel

- Discrete drawing substitution is the rhythm: hold drawings
  are timed, not padded. The frame list (drawing id + hold
  count) is the frozen spec; interpolation between key
  drawings is a deliberate per-shot decision, never a default.

### GIF

- A GIF is an export of a frozen clip, not a source: loop
  point chosen at a motion zero-crossing, palette derived once
  from the clip's population, frame timings copied from the
  spec. If the GIF differs from the clip, the clip governs.

### Composite

- Layers are authored and gated separately (character, effect,
  environment), then composited under one timing spec. A
  composite candidate is judged at final size, in motion —
  never from layer stills.

## Converting animation out of an extracted title

- Census first: scene files, animation players, value tracks,
  signal connections (the 2026-12-17 Godot census of record:
  408 scene files, 189 AnimationPlayer nodes, 2,791 value
  tracks, 429 connections over 25 signal names). The census
  sizes the conversion before any clip is written.
- Conversion law is stated before converting (time grid,
  interpolation mapping, name mapping) and verified by an
  independent key-level diff: re-parse the sources and assert
  every converted channel's (frame, value) key multiset equals
  the source keys mapped through the law.
- Determinism: the full conversion runs twice from clean
  roots; the two frozen sets must be byte-identical (file list
  + SHA-256 of every file).

## Failure classes

- FC-1 motion deficit vs source (range/weight a fraction of
  the original) — caught only by source-realisation
  comparison; numeric gates do not see it.
- FC-2 sentinel inversion (FAIL converts or PASS refuses) —
  the batch path is void until cured.
- FC-3 non-determinism between the two freeze runs — find the
  unordered iteration or timestamp; never ship the first run
  and hope.
- FC-4 expression as face-only swap — whole-body rule.
