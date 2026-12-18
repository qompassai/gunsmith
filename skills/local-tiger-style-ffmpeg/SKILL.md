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
metadata:
    language: ffmpeg-cli
    lsp: none (no LSP exists for ffmpeg command lines; wrapper scripts use bash-language-server via tiger-style-bash)
    formatter: none (argv discipline instead; wrapper scripts use shfmt via tiger-style-bash)
    dap: none catalogued
    scip_indexer: not-configured
    content_label: sfw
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

## Workflow

1. Probe the machine that will run the job: `ffmpeg -version | head -1`,
   plus the encoder/filter census for anything the command names.
   Record the version line in the run record.
2. Probe the input with `ffprobe` (streams, codec, pix_fmt, colour
   metadata, frame rate, duration, rotation). No conversion is written
   against an unprobed input.
3. Name the converter and write its contract: input contract, output
   contract, bounds, failure behaviour (see Operating Rules). A
   script converter's contract is emitted from its parser (§22 of
   the guide), not written twice.
4. Run the converter as an argv array from a Tiger Style Bash wrapper —
   never an interpolated shell string, never a pasted one-liner that
   leaves no record. For a long or destructive encode, plan it first
   and execute the plan (guide §25).
5. Probe the output with `ffprobe`, hash it (`sha256sum`), and compare
   against the output contract. Exit 0 from ffmpeg is necessary, not
   sufficient. Where the deliverable has a named profile, run
   `delivery-check@1` and file its result with the run record.
6. Delete scratch (grids, WAV pulls, proxy decodes, palette temp files)
   at task end; keep deliverables, cited frames, and measurement
   artefacts.

## Operating Rules

- **Every conversion is a named converter.** Name + version
  (`frames-grid@1`, `contact-sheet@1`, `gif-assembly@1`,
  `audio-pull@1`, `loop-measure@1`, `finish-encode@1`). Bump the
  version when the argv, the normalization, or the pinned ffmpeg
  version changes.
- **Contracts are declared, not implied.** Input contract: accepted
  codecs, rate class (CFR/VFR), colour range, required streams.
  Output contract: codec, `pix_fmt`, colour space/range, dimensions,
  frame rate, audio layout. A converter rejects inputs outside its
  contract loudly instead of coercing them silently.
- **No silent re-encodes.** If a step re-encodes, the command says so
  and carries explicit quality: `-crf` and `-preset` (or the encoder's
  equivalent) are always written out. ffmpeg defaults are never the
  quality policy. A step that is meant to be lossless uses a lossless
  codec or PNG frames and says which.
- **No stream-copy assumptions without probe evidence.** `-c copy` is
  claimed only when the pre-probe shows the source streams already
  satisfy the output contract, and the post-probe confirms the copy.
  Container changes, timestamp surgery, and codec changes are three
  different operations; name which one is happening.
- **ffprobe before and after, hashes recorded.** The run record carries:
  machine, `ffmpeg -version` line, converter name/version, full argv,
  input hash, output hash, pre/post probe summaries. A number without
  its probe is not evidence (estate provenance rule).
- **Bound everything.** Extraction grids name their fps divisor AND a
  frame cap; contact sheets name tile geometry and max tiles; encodes
  that target a size run two-pass; scratch lives in one named directory
  with a size the task accepts. An unbounded `fps=1` dump of a long
  video is a defect, not a shortcut.
- **Determinism is engineered, not assumed.** Same input + same pinned
  command + same machine/version → same output hash is the goal.
  Where an encoder breaks it (threaded x264/x265 frame-parallel
  nondeterminism across differing thread counts, timestamp/container
  metadata), the estate's answer is: lossless intermediates, PNG frame
  sequences as the interchange of record, and decoded-pixel comparison
  as the gate — file bytes are supporting evidence, decoded content is
  the verdict. Cross-machine byte identity is never claimed between
  hatch 8.1.2 and primo n9.1.
- **Colour and range are contract fields.** Limited/full range and
  BT.601/709/2020 are stated in the output contract and set explicitly
  (`-color_range`, `-colorspace`, or a `scale` filter with
  `in_range`/`out_range`) whenever a conversion could reinterpret
  them. A silent range conversion is a silent re-encode of every pixel
  value.
- **Measurement honesty.** Every measurement claim names its instrument
  and thresholds: `blackdetect` with `d=`/`pix_th=`, scene detection
  with its threshold (and a second threshold when the claim is a cut
  list), loop periods from frame-diff autocorrelation with the crop
  and proxy scale stated. The MAD/diff curve behind a loop claim is
  kept as an artefact CSV, not discarded.
- **Audio silence rule.** Processing is silent: files only, never
  playback on primo, no audible test runs. Loudness work is measured
  (`loudnorm` analysis pass, `astats`, `silencedetect`) and reported
  as numbers, never auditioned by an agent.
- **Studied media is Tier A.** Held-reference media is processed in
  its own tree, outputs stay in that tree, and nothing from it ships.
  Extraction outputs are measurement artefacts with provenance, not
  estate assets.
- **Failure leaves no partial deliverable.** A converter that fails
  deletes or quarantines its partial output; a half-written file at
  the deliverable path is never left looking finished. Check the exit
  code AND the post-probe AND the expected output's existence.
- **Script converters carry a derived contract (SPEC).** A converter
  that ships as a script prints its machine-readable contract
  (`--contract --json`) with the input schema *derived from its own
  parser* at runtime — never hand-maintained beside the code, where
  it would drift silently (guide §22). Judgemental facts (role,
  capabilities, verification steps) live in one declared table.
- **Verify-after-edit has a fixed shape.** Script runs return the
  structured result (guide §23): `status`, `output`, `commands`,
  `probe`, `output_identity` (`{size, mtime_ns}` of the file as
  written), the named verification steps and their verdict, and on
  failure a stable `error.kind`/`reason`. Prose-only success claims
  are not consumable evidence.
- **Deliverables pass a delivery check.** A finished file with a
  named delivery profile is not done until `delivery-check@1`
  (§24) passes it: PASS/WARN/FAIL rows with measured vs expected
  and a fix per failure, fail-closed — an unmeasurable required
  fact is a FAIL, never a skip.
- **Plan before encode; protect the source.** Long or destructive
  converters support a plan mode (full argv, fingerprinted inputs,
  nothing written); executing a plan refuses when an input's hash
  changed since planning. A destination that resolves to a declared
  input is refused outright, and replacing an existing output takes
  an explicit `--overwrite` (guide §25).
- **Capabilities resolve in three states.** A converter's declared
  encoders/filters/binaries are censused against the machine that
  will run it as `available` / `missing` / `unknown` (guide §26).
  Unknown is never reported as available or as missing, and a run
  on unproven capabilities is not trusted.

## Output Contract

ffmpeg work you produce for the Owner must: run under a named, versioned
converter with declared input/output contracts; be probed with ffprobe
before and after with hashes recorded; carry explicit quality settings
for every re-encode; bound every extraction (fps divisor + frame cap,
tile geometry); state colour space and range explicitly wherever they
could be reinterpreted; state instrument + thresholds with every
measurement claim; keep PNG frames as the interchange of record where
determinism matters; never play audio; and leave no scratch or partial
outputs behind.

## Review Checklist

- [ ] Machine probed: `ffmpeg -version` line and needed
      encoders/filters recorded for the machine that ran the job.
- [ ] Input probed with ffprobe before the command was written;
      rotation/VFR/missing-stream surprises handled by the contract.
- [ ] Converter named and versioned; argv recorded in the run record.
- [ ] Every re-encode carries explicit `-crf`/`-preset` (or
      equivalent); lossless steps use a lossless codec or PNG.
- [ ] `-c copy` claimed only with pre/post probe evidence.
- [ ] Colour space and range explicit in the output contract and the
      argv wherever reinterpretation is possible.
- [ ] Extractions bounded: fps divisor + frame cap, tile geometry
      named; size-target encodes are two-pass.
- [ ] Measurement claims state instrument + thresholds; loop claims
      keep their diff-curve artefact.
- [ ] Output probed and hashed; decoded comparison used where the
      claim is content equality.
- [ ] No audio playback anywhere; loudness reported as numbers.
- [ ] Scratch deleted at task end; no partial output at a deliverable
      path; Tier A media never left its tree.
