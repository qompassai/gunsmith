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
metadata:
  evidence:
    strength: independent
    supporting-families: 2
    maturity: corroborated
  content_label: sfw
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

## 2. Hard constraint — the 3,600 s cap

- The single-pass lane **refuses media over 3,600 s** at
  pre-flight. Proven: the 72,373 s Kenny Praise video was
  refused on exactly this ground.
- Long media **must** be chunked (§4). Do not attempt a single
  pass over the cap, and do not raise the cap by editing
  around it — the cap is the lane's contract, not a setting.
- **YouTube timedtext / captions is NOT a route:** that endpoint
  returned HTTP 429 and was stopped per the provider hard-stop
  rule. Transcribe from the media file, never from caption
  endpoints, and do not retry the stopped provider in-task.

## 3. Pre-flight

1. `ffprobe` the media: duration, streams, codecs. Record the
   duration to the second — it decides the lane and later
   anchors the provenance block.
2. Hash the media (`sha256sum`). The hash is the transcript's
   identity; a transcript that cannot name its source hash is
   not a record (§7).
3. Decide: **under 3,600 s → single pass** (§4 steps minus the
   chunking); **over 3,600 s → chunked lane**, no exceptions.

## 4. The method

1. **Extract.** One 16 kHz mono WAV from the media (ffmpeg).
   Keep the source media untouched; the WAV is scratch that
   may be cleaned at task end once transcripts are verified.
2. **Chunk (over-cap media only).** Split the WAV into chunks
   of **at most ~3,300 s** — under the cap with margin; the
   D-607 headhack brief used the ~55-minute rule of thumb.
   Record every cut in a **chunk map**: chunk id, source
   start/end (to the second), chunk WAV path. Prefer
   silence-adjacent cuts when a silence map is cheap to
   compute; a hard cut at the boundary is acceptable because
   stitching carries overlap handling (step 4).
3. **Transcribe.** Run each chunk through the chosen §1
   route, **one chunk at a time** (one heavy job at a time on
   primo; on Route B, one A6000 queue at a time). Keep per-chunk output separate — `.txt` always,
   plus `.srt` / `.json` where timestamps matter. Never merge
   before stitching; per-chunk files are the audit trail.
4. **Stitch.** Concatenate chunk transcripts in chunk-map
   order, offsetting every timestamp by its chunk's source
   start. Where chunks overlap or a word is split at a
   boundary, keep the fuller rendering and **mark the seam**
   in the stitched text. Retain the chunk map and the
   per-chunk outputs alongside the stitched transcript; the
   stitched transcript names its sources (media file +
   sha256 of the media).
5. **Verify silently.** Spot-check the stitched text against
   chunk boundaries and the duration math (last timestamp
   ≤ media duration). No playback — text and file metrics
   only, per the silence rule above. **Known failure mode —
   loop overshoot:** on near-silent tails whisper stamps
   repetition loops in exact 30.00 s blocks *past* the media
   end (Night School Plan 08: last segment at 5350.92 s
   against a 5329.984 s duration). A last timestamp beyond
   the duration is a decoder loop artifact — census and
   trim it; never report it as content.
6. **Census the loops.** Run the loop census (§5) over the
   per-chunk outputs and the stitched transcript, and record
   its lines in the manifest beside the stitch verify. A
   transcript whose manifest carries no census is missing a
   required field (§7), however clean its stitch verify reads.

## 5. Loop census — the repetition guard

Whisper loops over near-silent audio: the same segment text
is hallucinated again and again, fluently, for minutes at a
time. Raw segment and word counts therefore say nothing about
how much narration a transcript actually holds. The census
measures the loop share so the manifest can state the
recoverable share beside the stitch verify.

- **When it runs:** on every transcript this lane ships,
  after stitching and verification (§4 steps 4–5), over the
  per-chunk outputs and the stitched transcript alike. It
  takes seconds and reads files only — the silence rule
  applies unchanged.
- **Tool:** `scripts/loop_census.py` in this skill directory.
  Give it a lane video directory (`transcript.srt` plus
  `chunks/chunk<N>.srt`), or `--file` for explicit `.srt` /
  `.txt` / `.json` segment files. `--manifest` emits the
  manifest lines. The tool prints counts and shares only —
  segment text is counted, never output.
- **Counting rule (`normalized-segment-v1`) — one rule for
  every transcript, never fitted per episode:**
  1. A *phrase* is one segment's text after normalisation:
     Unicode casefold, whitespace runs collapsed to single
     spaces, ends trimmed. Punctuation is retained as part
     of the identity — stripping it turns punctuation-only
     loop segments into empty non-phrases and merges
     distinct phrases, and measurably undercounts (the
     Fitness Girl gate: episode 3 reads 87.0% stripped
     against 89.5% retained, the hand-measured value).
  2. Within one scope (a chunk, or the whole stitched
     transcript), count the segments carrying each distinct
     phrase. Per-chunk shares use the chunk's own counts;
     the overall share is counted from the stitched file,
     not summed from chunks.
  3. A phrase is a *loop phrase* when its count is strictly
     greater than 8 (9 or more occurrences). There is no
     minimum phrase length: a loop can be a short phrase,
     and a length floor measurably destroys real loops
     (episode 4: 75.4% at no floor, 33.6% at ≥2 words).
  4. `loop_share = loop_segments / segments`, where
     `loop_segments` counts every segment whose phrase is a
     loop phrase. `recoverable_segments = segments −
     loop_segments`.
- **Manifest fields (beside `stitch_verify`):**
  - `loop_census:` — `rule=`, `threshold_repeats=>8`,
    `segments=`, `loop_segments=`, `loop_share=`,
    `recoverable_segments=`, `recoverable_share=`,
    `loop_phrases=` for the stitched whole.
  - `loop_census_chunk<N>:` — `segments=`, `loop_segments=`,
    `loop_share=` per chunk, in chunk order.
- **How to read it:** `recoverable_segments` /
  `recoverable_share` is the narration estimate downstream
  readers cite — never the raw segment count. A high loop
  share does not invalidate the coherent stretches; it caps
  what the transcript can support, and dossiers claim only
  what the recoverable share carries (§6). The census is a
  measurement, not a repair: loop segments stay in the
  transcript, counted, not deleted.

## 6. Honesty rules

- A transcript is **single-transcriber output until
  corroborated** — mark confidence accordingly. The standing
  example is the hypno corpus's tier discipline: **VERIFIED /
  CONFIRMED / PARTIAL / UNCONFIRMED**. Unconfirmed bulk may
  carry invented content; never quote an unconfirmed
  transcript as evidence of method without corroboration.
- Illegible or inaudible spans are **marked, never guessed**
  (`[unclear]` / `[inaudible]` with timestamps where known).
  Whisper hallucinates fluently on silence and noise — a
  fluent span over a silent stretch is a suspect, not a find.
- Report the lane honestly: single-pass results are proven
  output; a first chunked run is reported as a first run,
  with its chunk map, until its seams have been checked.

## 7. Provenance block (every transcript, no exceptions)

Follow the MANIFEST.md pattern. Every delivered transcript
carries: media file, **sha256** of the media, duration,
whisper-cli version, model path, CPU/GPU used, chunk map
reference (or "single pass" under the cap), the stitch
verify, the loop census lines (§5), and date. A
transcript without provenance is a draft, not a record, and
is never cited as one.

## 8. Status — protocol vs proven (do not oversell)

- **Fully proven:** the single-pass CPU route (§1 Route A) — seven-video
  run plus the 85 s headhack teaser, transcripts shipped with
  hashes in their manifests.
- **Proven (2026-11-28):** the GPU torch route (§1 Route B) —
  whisper large-v3 on the A6000 (`CUDA_VISIBLE_DEVICES=0` per
  the TOOLS.md device-order rule); corrected run passed 14/14
  after the `CUDA_VISIBLE_DEVICES=1` run OOM'd all 10
  first-batch files on the 8 GB 4070.
- **Proven:** the chunked path (§4 steps 2–5). First
  end-to-end runs: the six-episode Fitness Girl playlist
  extraction (2026-11-02/03, primo
  `~/.local/share/pax/playlist-extraction-20261102/`; five
  videos chunked at ~3,300 s, one single-pass, every stitch
  verify recorded in its MANIFEST.md), alongside the
  **Anime Nyan** series and the D-607 headhack tutorials.
- **Loop census proven (2026-11-03, adaptation target
  T-8):** `scripts/loop_census.py` (§5) run over the Fitness
  Girl playlist's transcripts on primo reproduced the
  hand-measured per-episode loop shares. Where the hand
  pass recorded exact segment counts, the census matches
  them exactly — episodes 2, 3, 5, 6: 890, 2,752, 1,074,
  1,169 loop segments (67.8%, 89.5%, 64.0%, 73.2%). Where
  the hand pass recorded only approximate shares, the
  census lands within half a point — episode 1: 52.5%
  against ≈52%; episode 4: 75.4% against ≈75%. The census
  lines are recorded in all six episodes' primo
  MANIFEST.md files, directly under `stitch_verify`.
