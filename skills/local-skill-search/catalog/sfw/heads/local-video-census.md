---
name: local-video-census
description: >-
  Take a deterministic census of a video file before any audit, adaptation, or
  production planning that depends on what the video actually is:
  stream/format facts from ffprobe, a cut census (shot count, shot-length
  distribution, cuts per minute), a cadence census (duplicate-frame ratio —
  full-cadence vs held-frame), active-area geometry over time
  (letterbox/pillarbox segments, black segments), an audio census (integrated
  LUFS, true peak, loudness range, silence map), and captioned evidence
  stills. Output is one structured census (JSON + Markdown): every number
  carries its method, anything unmeasurable is NOT MEASURED, never estimated.
  Fully local (ffmpeg/ffprobe + stdlib Python); nothing played aloud. Use when
  a video arrives for fathom-style audit (a reference video to learn from, a
  candidate for adaptation, a delivered cut to characterise), when a plan
  needs the reference's cut density / cadence / geometry / loudness, or when
  asked to census, characterise, or take the measure of a video file.
content_label: sfw
---


# Video Census

## Purpose

The fathom video audit of 2026-11-30 ("Crazy Rari vs Weeping Argent")
had to census its reference by hand with ffprobe/ffmpeg because no
estate tool censuses video — the fathom game-extract lane targets game
trees and its media addendum is image-only. This skill is that census
as a repeatable instrument, so the next audit starts from measured
facts instead of a morning of improvised filter chains.

The census answers *what the file is*, mechanically: how it is cut,
at what cadence it moves, where its picture actually lives inside the
canvas, and how loud / how silent its audio is. It renders **no
quality verdict** — interpretation (mechanism extraction, estate
mapping, the Owner's eye) happens downstream, on top of these numbers.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-video-census/SKILL.md (~1848 est. tokens)
- references/THRESHOLDS.md — 2925 bytes
- scripts/make_controls.py — 3707 bytes
- scripts/video_census.py — 28898 bytes
