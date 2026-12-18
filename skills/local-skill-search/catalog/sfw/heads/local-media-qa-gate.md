---
name: local-media-qa-gate
description: "Run the estate's deterministic media-QA gate over finished audio, video or still files before delivery: loudness against named presets (podcast/youtube/ebu/…), true peak, loudness range, dead air, clipping, truncation, missing/silent track, black frames, frozen frames, stream alignment, caption↔audio offset, narration pace, presenter-name check, format and audio-format conformance, blank-still detection, and a conservative lip-sync correlation check. Per-check PASS/FAIL/SKIP with measured values, fail-closed (an unprobable file fails; a run that measured nothing exits non-zero). Fully local: ffmpeg/ffprobe + stdlib Python, no network, no API keys. Use when a podcast episode, trailer, img2video clip, festival audio file or verdict-pack media is about to ship, or when asked to QA, check or validate a media file's levels, silence, captions, sync or format."
content_label: sfw
---


# Media QA Gate

## Purpose

One job: make the silent defects of finished media throw before the file
ships — the narration 18 dB under the footage, the render cached at 42%
length, the captions written against the wrong clock, the clip whose
audio track is zeroes. These defects are all *valid files*; no exception
ever fires. This gate measures them deterministically and reports each
one as a bug report with the measured value attached.

Adapted 2026-11-27 from rogermsc/rendercheck (MIT; read in full via the
estate's MCP-registry render review), with estate hardening: fail-closed
probe semantics throughout, named per-deliverable presets, and a shipped
positive-control generator so the gate can be re-validated on demand.
The check inventory, thresholds and their provenance live in
[references/CHECKS.md](references/CHECKS.md).

**The refused check.** Upstream's 19th check, `looks_ok`, sends frames
to a hosted vision API. It is **refused by name and not implemented**:
the estate runs local-only, and visual verdicts belong to the Owner's
eye in any case. If a lane proposes wiring it, the answer is no — file
the frames in a verdict pack instead.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-media-qa-gate/SKILL.md (~1438 est. tokens)
- references/CHECKS.md — 6790 bytes
- scripts/make_controls.py — 17406 bytes
- scripts/media_qa.py — 45863 bytes
- skill.yaml — 813 bytes
