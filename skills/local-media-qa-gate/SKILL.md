---
name: local-media-qa-gate
description: "Run the estate's deterministic media-QA gate over finished audio, video or still files before delivery: loudness against named presets (podcast/youtube/ebu/…), true peak, loudness range, dead air, clipping, truncation, missing/silent track, black frames, frozen frames, stream alignment, caption↔audio offset, narration pace, presenter-name check, format and audio-format conformance, blank-still detection, and a conservative lip-sync correlation check. Per-check PASS/FAIL/SKIP with measured values, fail-closed (an unprobable file fails; a run that measured nothing exits non-zero). Fully local: ffmpeg/ffprobe + stdlib Python, no network, no API keys. Use when a podcast episode, trailer, img2video clip, festival audio file or verdict-pack media is about to ship, or when asked to QA, check or validate a media file's levels, silence, captions, sync or format."
metadata:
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

## The honesty rules (the skill is these rules)

- **SKIP is not PASS.** A check that cannot measure (no audio stream, no
  timed cues, correlation too weak) says SKIP. A file where nothing
  measured exits non-zero.
- **Fail-closed on files.** A file ffprobe cannot read FAILs the run.
  A missing path exits 2. Silence is never mistaken for success.
- **Measured values or it didn't happen.** Every verdict carries the
  number it was decided on. When you report a gate run, quote the
  measured values, not just PASS/FAIL.
- **File-based only.** All analysis is ffmpeg filters/statistics over
  files. Nothing is ever played aloud (estate audio-silence rule).

## Workflow

1. **Pick the preset for the destination**, not a magic LUFS number:
   `podcast` (−16 ±1, −1 dBTP), `youtube` (−14 ±1, −1 dBTP), `ebu`
   (−23 ±1), `web` (−16 ±2, no peak ceiling — the default), `sfx`
   (estate preset for per-file SFX library items: −1 dBTP ceiling,
   no LUFS target, 48 kHz conformance — see references/CHECKS.md).
   The preset *is* the decision a reviewer can read.
2. **Run the gate**, resolved relative to this SKILL.md. It runs where
   ffmpeg and the media are — on primo for estate media:

   ```sh
   python3 <skill-dir>/scripts/media_qa.py check FILE_OR_DIR \
       --preset podcast --json
   ```

   Add `--script captions.vtt` for the pace/captions/speaker checks,
   `--expected-name`/`--known-names` for the speaker roster check, and
   `--expect-duration/--expect-width/--expect-height/--expect-fps/
   --expect-channels/--expect-rate` when a delivery spec exists.
   `--only`/`--skip` select check subsets for narrow questions.
3. **Read exit code first**: 0 clean-and-measured, 1 defect or nothing
   measured, 2 path missing. Then read the per-check lines.
4. **File the JSON report with the deliverable** (verdict pack, episode
   folder, festival submission dir). A delivery claim without its gate
   report is an unverified claim.
5. **A FAIL is a defect in the media, not in the gate** — until the
   positive controls say otherwise. If a result surprises you, re-run
   the control set (below) before touching thresholds.

## Re-validating the gate (positive controls)

The gate ships its own controls, upstream-demo style. On any machine
with ffmpeg:

```sh
python3 <skill-dir>/scripts/make_controls.py /tmp/media-qa-controls
python3 <skill-dir>/scripts/media_qa.py check /tmp/media-qa-controls/clean.mp4 \
    --script /tmp/media-qa-controls/narration.vtt \
    --expected-name Alex --known-names Alex,Jordan,Sam \
    --expect-duration 12 --expect-width 1280 --expect-height 720 \
    --expect-fps 30 --expect-channels 2 --expect-rate 48000
```

The clean control must PASS everything applicable; each `defect-*` file
must trip its named check (the manifest in the controls dir states the
expectation per file). The full validation table from the adaptation
lane — defect → assertion → measured trip value — is in the lane record
and summarised in references/CHECKS.md. Any check whose control cannot
be synthesised is recorded HELD-UNTESTED there, never claimed.

## Consumers

- **Podcast pipeline** — episode files against `--preset podcast` with
  the episode's `.vtt` as `--script`.
- **img2video / trailer finishing** — clips against `web` or `youtube`;
  black/freeze/dead-air are the generated-video failure modes.
- **Festival audio** — against the festival's stated preset, report
  filed beside the submission.
- **Verdict packs** — the gate report is the mechanical half of the
  pack; the Owner's eye remains the visual gate.
- **Sex SFX Library** — per-file library WAVs against
  `--preset sfx` (PLAN §4.4 QA step).
