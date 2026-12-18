---
name: local-tiger-style-ffmpeg
description: >
  Drive ffmpeg/ffprobe media pipelines in the Owner's Tiger Style: safety-first
  standard where every conversion is a deterministic converter with declared
  contracts, ffprobe evidence before and after, explicit quality settings, and
  hashes recorded. Use when writing, regenerating, refactoring, or reviewing
  ffmpeg/ffprobe commands - especially study extractions (frame grids, contact
  sheets), GIF assembly from sprite strips, img2video finishing, and README
  media. Toolchain pairing: ffmpeg + ffprobe, wrapper scripts follow
  tiger-style-bash; no LSP, formatter, or DAP exists for ffmpeg command lines
  themselves. Covers converter contracts, determinism and its encoder limits,
  colour/range discipline, measurement honesty (scene/blackdetect thresholds
  stated with every claim), the audio silence rule, and half-adversarial
  testing. Trigger keywords: ffmpeg, ffprobe, transcode, frame extraction,
  contact sheet, palettegen, paletteuse, GIF assembly, loudnorm, blackdetect,
  stream copy, CRF, pix_fmt, converter contract.
license: Apache-2.0
compatibility: >
  Requires ffmpeg and ffprobe on PATH (verified 2026-11-26: hatch ffmpeg/ffprobe 8.1.2; primo ffmpeg/ffprobe n9.1 - the two machines run different major lines, so every command is probed on the machine that will run it). Wrapper scripts require Bash 4.4+ per tiger-style-bash. Built for the estate's study, animation, and publishing pipelines; usable by any coding agent that can invoke ffmpeg/ffprobe and record hashes. Guide sections 22-26 and the reference scripts under references/scripts/ adapt disciplines from kajisho5/ffmpeg-skill (MIT; see references/UPSTREAM.md).
content_label: sfw
metadata:
    language: ffmpeg-cli
    lsp: none (no LSP exists for ffmpeg command lines; wrapper scripts use bash-language-server via tiger-style-bash)
    formatter: none (argv discipline instead; wrapper scripts use shfmt via tiger-style-bash)
    dap: none catalogued
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style FFmpeg

> **Prerequisite:** `local-tiger-style-bash` (sibling skill) — apply it
> first to every shell script that carries ffmpeg invocations. ffmpeg
> work in this estate is shell-driven pipeline discipline; the argv
> arrays, strict mode, traps, and bounds come from that guide.

## Purpose

Make the estate's constant ffmpeg use a named, deterministic converter
library instead of a pile of one-off commands. The estate runs ffmpeg
for study extractions (frame grids, contact sheets, audio pulls), GIF
assembly from sprite strips, img2video finishing, loop measurement
(frame-diff data), and README media. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_FFMPEG.md](references/TIGER_STYLE_FFMPEG.md);
this file is the operational core. When the two disagree, the full
guide wins.

Version basis (verified by run, 2026-11-26): **hatch** ffmpeg/ffprobe
**8.1.2**; **primo** ffmpeg/ffprobe **n9.1**. Different major lines on
the two machines — a command verified on one is a hypothesis on the
other until probed there.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-ffmpeg/SKILL.md (~2948 est. tokens)
- references/TIGER_STYLE_FFMPEG.md — 41886 bytes
- references/UPSTREAM.md — 1998 bytes
- references/scripts/delivery-check.py — 16525 bytes
- references/scripts/reframe.sh — 9202 bytes
- skill.yaml — 758 bytes
