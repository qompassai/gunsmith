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
origin_lane: ntranch/torogao-engine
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-rotoscope-route/SKILL.md (~1409 est. tokens)
