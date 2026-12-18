---
name: local-rotoscope-route
description: >-
  Run the drawn-over-3D production route (the Guilty Gear / ZZZ method): a 3D
  performance blocked pose-to-pose, retimed stepped as data (ones/twos/threes,
  held extremes), hand-adjusted by cheat and smear delta layers, rendered
  through the torogao-render3d toon model, finished with a drawn overlay pass
  (hand-placed shadow shapes, line, FX) and composited. Artefacts of record are
  data at every stage — retime spec, take clip + frame_map, overlay spec —
  never a baked video. Use when a take must read as hand-drawn animation over a
  3D armature. Trigger keywords: rotoscope route, drawn-over-3D, stepped
  retime, GG method, ZZZ method, smear frame, cheat layer, take clip.
metadata:
  origin_lane: ntranch/torogao-engine
  category: animation-motion
  content_label: sfw
---

# Rotoscope Route — drawn-over-3D as a production route

The route of record for drawn-over-3D work, commissioned by the
Owner 2026-12-06. Spec: `~/workspace/rotoscope-route-20261206/ROUTE.md`;
tooling: crate `torogao-rotoscope` in the torogao tree (branch
`pax/rotoscope-route-20261206`); proof run:
`~/workspace/rotoscope-route-20261206/proof/PROOF-RUN.md`.

## 0. Lane and provenance

- Medium machinery (sfw mechanism). Comparables are mechanism
  evidence only — no GG/ZZZ assets or frames are used anywhere
  (clean-room): `~/workspace/guilty-gear-style-re-20261102/RE.md`
  (ASW GDC 2015, spec grade) and
  `~/workspace/research_notes/zzz-pipeline-reference-20261124-2228/report.md`.
- Governing laws from the comparables: **the look is authored
  data** ("kill everything 3D"); **stop-motion law** — constant
  interpolation, variable holds, blocking pose-to-pose (sampling
  smooth motion down is the bootstrap path, never the ideal);
  **no simulation** in the drawn read; **camera fixed** — forced
  perspective is done by scaling the model, never by moving the
  camera mid-take.
- Sibling grammars: `local-drawn-pose-cadence` (substitution and
  anchors), `local-held-cel-animation` (hold economy),
  `local-cinematic-locked-3d` (the 3D render discipline).

## 1. The stage chain (artefact of record at every stage)

1. **Performance / blocking** — pose-to-pose keys at the extremes
   on the rig of record → source motion clip
   (`torogao-motion-clip/1`). Poses must read as silhouettes at
   judging size before timing work.
2. **Stepped retime** — `rotoscope-retime` with a
   `rotoscope-retime/1` spec (segments at step 1/2/3 + explicit
   holds) → **take clip**: keys carried at key level with
   interpolation rewritten `stepped`, plus the `frame_map`
   (take→source for every take frame). NEVER bake evaluated poses
   per frame — densified bakes burst `CLIP_BYTES_MAX` and bake
   the tween the method exists to kill (rig-lessons L-304).
3. **Cheats** — hand adjustments beyond the pose (rotation /
   translation / scale deltas per bone per take-frame range),
   declared in the same spec → delta layer `rotoscope-cheats`.
4. **Smears** — single-frame stretch/scale deltas on named take
   frames → delta layer `rotoscope-smears`. Bone scale is a
   first-class channel; a smear is data, never a baked mesh.
5. **Toon render** — `torogao-render3d` (toon model: authored
   ramp/params/settings contract) over the take clip → frame
   sequence + per-frame hashes. Hand-placed shadows in-render are
   the toon contract's authored data.
6. **Drawn overlay** — `rotoscope-overlay` with a
   `rotoscope-overlay/1` spec (polygon/ellipse/line shapes,
   roles shadow|line|fx, per-shape frame ranges) → transparent
   RGBA overlay sequence, deterministic raster (fixed 4×
   supersample, clip at canvas).
7. **Composite** — ffmpeg overlay + encode: H.264 High,
   yuv420p, AAC-LC, +faststart. The MP4 is a presentation of the
   artefacts, never the artefact of record.

## 2. Dual usability

Every stage is drivable both ways (dual-usability doctrine): by
code — the two bins take versioned JSON specs and emit canonical,
hashable artefacts; by hand — the specs are small, named, and
editable as text (segments, holds, cheat ranges, smear frames,
overlay shapes), and the take's delta layers can be authored in
any motion-clip editor that speaks the format. If a change cannot
be expressed in the spec, it does not belong in the take.

## 3. Gates

- Take clip validates through torogao-motion-clip's own
  validator; byte size reported against `CLIP_BYTES_MAX`.
- Hold exactness: `evaluate(take, t) ==
  evaluate_stepped(source, frame_map[t])` for every take frame;
  frame_map audited with the PT-4 helpers
  (`frame_map_source_at` / `frame_map_take_frames_for_source`);
  a planted wrong mapping must be caught by the audit test.
- Twin-run byte-identity: bake, overlay raster, and rendered
  frame hashes (per-frame SHA-256 equality across two runs).
- Composite conformance by ffprobe (codec/profile/pix_fmt/fps/
  duration/faststart).
- The VISUAL verdict is the Owner's eye. Caption every surfaced
  frame fixture / construction / finished (estate rule 9); the
  lane never claims the look passes.

## 4. Named limits (do not silently work around)

- Render assemblies of record are welded to the 900-frame arc /
  360 plate frames; takes for them are baked at 900 frames.
- The hull line pass (two-pass draw, hull normals in a
  skinning-transformed channel), painted face SDF / packed
  lightmap authoring for the cast, and stamp/lighting meshes as
  rig entities are named follow-ons (ROUTE.md §3) — a render
  without them is captioned construction-class for the line/face
  half of the look.
- A camera/probe file that had to be synthesized is labelled
  SYNTHESIZED-CONSTRUCTION in every record it touches.
