---
name: local-engine-capture-traps
description: >-
  Use when capturing deterministic screenshots or video from a Godot or
  Bevy game, when a Godot scene builds cleanly but nodes, properties, or
  shadows silently go missing, or when preparing small media utilities:
  Godot headless capture, Godot silent failure traps, Bevy capture from
  an offscreen render target, Bevy silent failure traps, grid slice of a
  sprite sheet into cells, finding a loop frame in a frame sequence, and
  cutting a seamless loop audio file. Trigger keywords: Godot headless
  capture, write-movie, silent failure traps, owner chain, SCRIPT ERROR
  gate, Bevy capture, offscreen render target, screenshot binary, grid
  slice, sprite sheet slice, loop frame, find loop point, loop audio,
  seamless loop, crossfade loop.
license: MIT
metadata:
  origin_lane: x-adoptions-bundle-20261213
  content_label: sfw
---

# Engine capture + silent-trap checklists (Godot, Bevy) and loop/slice scripts

## References index

- `references/godot-capture-traps.md` — the full Godot checklist:
  build gate and project shape, code-built scenes, the serialisation
  silent traps (owner chain, pack validation, script-before-properties),
  runtime/rendering silent traps, and the deterministic movie-writer
  capture recipe. Serves Desperado and all estate Godot work.
- `references/bevy-capture-traps.md` — the full Bevy checklist: version
  discipline, the feature/winding/visibility silent traps, and the
  dedicated offscreen capture-binary recipe. Serves torogao and all
  estate Bevy work.
- `ATTRIBUTION.md` — upstream source, licence text, what was taken, and
  what was deliberately not taken.

## When to load what

- Godot capture or a Godot build that "works" but loses content →
  `references/godot-capture-traps.md`, top to bottom, before debugging.
- Bevy capture or a Bevy scene that renders wrong with no error →
  `references/bevy-capture-traps.md`.
- Sprite sheet to cut, a frame sequence to loop, an audio file to loop →
  the scripts below; they are local, files-only, and need no account,
  key, or network.

## The rules that matter most (operational core)

Godot:

- Gate headless runs on the log, not the exit code: a `SCRIPT ERROR`
  aborts one function, the game continues, and the exit stays 0.
- A node not owned by the scene root does not serialise. Set owners
  recursively, never recurse into instantiated sub-scenes/GLBs, and
  prove the pack by counting nodes before and after instantiation
  before saving.
- Capture deterministically: dedicated capture script, `--write-movie`,
  `--fixed-fps`, scripted input only, camera placed during
  initialisation. Never record a live session.

Bevy:

- Pin one Bevy minor across every `bevy_*` crate and verify API shapes
  against the installed sources, not memory.
- Never capture the windowed binary on a headless box. Use a dedicated
  offscreen capture binary rendering to an image target, with the
  target image created directly in the world before any system reads
  its handle, and exit latched on the asynchronous save completing.
- Renders that come out white, invisible, or black are usually a
  feature flag, winding order, or a missing `Visibility` — check the
  trap list before touching scene code.

## Scripts

All three live in `scripts/`, run on Python 3 with only the standard
library plus numpy/Pillow, print one JSON object to stdout, and operate
on files only (nothing is played, uploaded, or sent anywhere).

| Script | Does | Usage |
| --- | --- | --- |
| `grid_slice.py` | Cut a grid image (sprite sheet) into one PNG per cell, row-major, numbered or named | `python3 scripts/grid_slice.py sheet.png -o cells/ --grid 4x2 [--names "a,b,..."]` |
| `find_loop_frame.py` | Find the best loop start in a directory of numbered frame PNGs (windowed similarity, clustered peaks, latest near-best wins) | `python3 scripts/find_loop_frame.py frames/ [--skip 10] [--min-gap 5] [--top 5]` |
| `loop_audio.py` | Cut a seamlessly looping WAV: take a length from a start, equal-power crossfade the following audio into the head | `python3 scripts/loop_audio.py track.wav -o loop.wav --bpm 120 --bars 8 [--start-bars 2]` or `--start S --length L [--xfade 0.5]` |

Notes:

- `grid_slice.py` drops leftover edge pixels when the image size is not
  an exact multiple of the grid (integer cell size), and fails with a
  JSON error when `--names` does not match the cell count.
- `find_loop_frame.py` reports `loop_frame` 1-based; when nothing scores
  at or above its similarity floor it reports the whole clip length
  with `window: 0` and a note, rather than inventing a loop point.
- `loop_audio.py` is WAV-in / WAV-out (standard-library route). It
  needs `length + xfade` seconds of audio available from the loop start
  and fails with a JSON error when the input is too short. Convert other
  formats to WAV with local tools first if needed.

## Provenance

Checklists and script behaviours are adapted from the godogen project
(MIT) — full licence, source commit, and the list of material that was
deliberately not carried over are in `ATTRIBUTION.md`. Only the local,
files-only material was adopted; everything in this skill runs offline.
