---
name: local-chunked-transcription
description: >
  Transcribe long video and audio on primo with the estate's two
  proven routes (whisper.cpp CPU and GPU torch large-v3):
  pre-flight against the 3,600 s single-pass cap,
  chunk media over the cap into ~3,300 s WAV segments with a recorded
  chunk map, transcribe chunk by chunk with whisper-cli and the
  large-v3-turbo model, stitch with timestamp offsets and seam marks,
  and ship every transcript with a full provenance block. File
  processing only under the AUDIO SILENCE RULE — nothing is ever
  played aloud. Use when transcribing a video or audio file,
  especially one over an hour, when a single pass is refused, or
  when a transcript needs to stand as a record. Trigger keywords:
  transcribe long video, whisper chunked, large-v3-turbo,
  transcript lane, 3600 second cap.
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 2
    maturity: corroborated
---


# Chunked Transcription — whisper lane for long media

Lane: estate-general technique. Proven on NSFW-lane tutorial
corpora; the method itself is content-neutral and applies to any
long video or audio the estate needs as text. Skill-first per the
estate doctrine (2026-10-21): this workflow is a skill, not an
MCP server.

**AUDIO SILENCE RULE is binding throughout:** transcription is
file processing only. Generation, QC, and verification read
files, metrics, and text — nothing is ever played aloud, on
primo or anywhere else, and nothing autoplays in a deliverable.
See `~/MEMORY.md` (AUDIO SILENCE RULE, 2026-10-26 / D-186).

## 1. The verified routes (two proven routes — do not improvise another)

Two routes are proven. Pick by job shape, not preference:
the CPU route (Route A) is the default for single files and
short lanes; the GPU torch route (Route B) is the route of
record for corpus batches on primo's A6000. Both share the
§2 cap, §3 pre-flight, §4 chunk/stitch method, §5 loop
census, and §7 provenance block — only the engine differs.

### Route A — whisper.cpp, CPU (proven)

- Binary: OpenChatCut's bundled `whisper-cli` (whisper.cpp
  **1.9.2**) on primo at
  `~/.GH/Qompass/OpenChatCut/public/whisper-cli/linux-x64/whisper-cli`.
- Model: `/usr/share/whisper.cpp-model-large-v3-turbo/ggml-large-v3-turbo.bin`
  (large-v3-turbo). CPU, ~2.16x realtime — budget wall-clock
  accordingly; this is a heavy primo job (one heavy job at a
  time, interactive headroom preserved).
- Decode: for media over ~1 h, use greedy decode
  (`-bs 1 -bo 1`, `-t 12`). Beam search ran ~0.76x realtime
  on a 4.5 h stream and was killed; greedy ran ~2x on the
  same machine (fathom-video-study, 2026-11-07).
- Input prep: extract a **16 kHz mono WAV** from the video
  first (ffmpeg), then transcribe the WAV — never feed the
  container directly.
- Proven: the seven-video transcript run
  (`~/workspace/video-transcripts-20261102/`) and the headhack
  teaser (85 s; `~/workspace/headhack-20261102/MANIFEST.md`).
  Also run verbatim 2026-11-25 (anime-nyan lane,
  `~/memory/2026-11-25.md`): 16 kHz mono WAV, ~3,300 s chunks
  under the 3,600 s cap, whisper-cli large-v3-turbo greedy
  (`-bs 1 -bo 1`, `-t 12`), stitched SRT with seam marks,
  per-video MANIFEST.md.
- Primo access: `~/workspace/bin/primo-ssh`, foreground probes
  or file-mediated detached runs (D-567: background-exec
  completions are not evidence; read `.log` / `.done` files).

### Route B — GPU torch, whisper large-v3 on primo (proven 2026-11-28)

- Engine/model: PyTorch whisper **large-v3** (non-turbo) on
  primo's A6000. Corpus record:
  `~/workspace/hypnosis-video-corpus-20261128/AUDIO-STUDY.md`
  §Transcription step — the estate's chunked whisper lane on
  primo (large-v3, `--language ja` for that corpus), under
  A6000 one-heavy-queue discipline: transcriptions queue
  behind whatever queue holds the card; they never contend
  with it.
- **Device-order rule (exactly as `~/TOOLS.md` states it,
  "Primo torch CUDA enumeration ≠ nvidia-smi order",
  proven 2026-11-28):** On primo, PyTorch enumerates the
  A6000 as `cuda:0` and the 4070 Laptop as `cuda:1` — the
  OPPOSITE of nvidia-smi's index order. A whisper large-v3
  run launched with `CUDA_VISIBLE_DEVICES=1` (intending the
  A6000) landed on the 8 GB 4070 and OOM'd on all 10 files
  of its first batch. Rule: for torch/whisper work, target
  the A6000 with `CUDA_VISIBLE_DEVICES=0`, and verify with a
  direct torch probe (`torch.cuda.get_device_name`) rather
  than trusting nvidia-smi indices.
- Proven: corrected run passed **14/14** (video-corpus audio
  transcription lane, 2026-11-28).
- Selection rule: use Route B for corpus batches where the
  A6000 queue is available; use Route A when the GPU queue
  is held or the job is a single short file. Never select a
  device by nvidia-smi index — probe with torch first.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-chunked-transcription/SKILL.md (~3494 est. tokens)
- scripts/loop_census.py — 13715 bytes
