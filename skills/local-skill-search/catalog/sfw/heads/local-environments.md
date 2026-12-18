---
name: local-environments
description: >-
  Build game backgrounds/environments through Route E (env-plate/1): lock a
  palette + light + framing record first (env-lock/1), build the place as five
  scroll-factored depth bands, gate it hard on BG-UNIFY-1 (one palette and one
  light field over room, characters, and UI together, so the scene reads as one
  volume), add a deterministic ambient layer, freeze it as an
  environment-package/1 with a sha256 manifest, and hand it to a game shell
  under a fail-closed playback contract. Plate/band route only — no
  3D set profile exists yet. Use when authoring, reviewing, or
  integrating a background, room, vista, world plate, or living backdrop for any
  estate game (MoonDeep, Niflheim, torogao, lumen). Trigger keywords:
  environment route, Route E, background plate, env-lock, environment package,
  unified light, BG-UNIFY-1, parallax bands, living backdrop.
origin_lane: estate
content_label: sfw
---


# Environments — Route E (env-plate/1)

The estate's backgrounds route, built 2026-11-29 to close the cross-medium
pipeline census's largest structural gap ("Backgrounds / environments: NO
ROUTE EXISTS"). Full design of record:
`~/workspace/environments-route-20261129/ROUTE-DESIGN.md`. Toolchain:
`~/workspace/environments-route-20261129/tool/` (on top of
`~/workspace/backgrounds-20261129/tool/bg_plate.py`, the base of record —
do not edit bg_plate.py in place).

Plain-English version: a room is not a picture, it is a *volume with one
light*. Lock the palette and the light before drawing anything, build the
place in depth bands, relight everything that enters it — characters
included — with the room's own light in a single pass, and freeze the
result as a hashed package a game shell can verify before it shows a
single frame.

## Lane and provenance

- `origin_lane = estate` · `content_label = sfw` for the route's
  mechanisms (BG-UNIFY-1, BG-AMBIENT-1 are mechanism-extract/sfw).
  Every environment *package* carries its own `origin_lane` +
  `content_label`; an unlabelled NTRanch-origin package defaults
  nsfw-pure under Bloch lane law. A mechanism is SFW-transferable only
  when its worked example is SFW.
- BG-SET-1 stays nsfw-pure, NTRanch-side. Route E v1 takes no dependency
  on it; reclassifying it is an Owner-gated act, never a lane's.
- The art bar where one is ruled: Niflheim D-1676/D-1677 (SiNiSistar-2
  level — painterly environments under one unified atmospheric light and
  palette, the room reading as one volume; fantasy adventure, strictly
  SFW) and Niflheim canon N2 (Stratum I vista, D-841).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-environments/SKILL.md (~2664 est. tokens)
