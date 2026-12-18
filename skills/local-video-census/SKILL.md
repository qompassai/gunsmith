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
metadata:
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

## The honesty rules (the skill is these rules)

- **Every number carries its method.** Each census block states its
  instrument, threshold, and sampling in the output itself. A number
  without a method is not a census number.
- **NOT MEASURED, never estimated.** A file with no audio stream gets
  an audio census of NOT MEASURED. A pass that fails says why. Silence
  is never filled with a plausible value.
- **Fail-closed on files.** A missing path or an unprobable file exits
  2. A run that measured nothing is a failed run, not an empty success.
- **Instrument limits are printed, not hidden.** The scene score is a
  luma/chroma difference measure: a hard cut between matched-luma
  saturated hues can score below threshold (measured during
  construction: red→green < 0.05, green→blue 0.40, blue→yellow 1.00).
  The census counts the cuts the instrument can see, and says so.
- **Stills are evidence, not verdicts.** Extracted frames are
  captioned with their class (evidence/measurement) in the output.
  Quality language attaches to finished-class work judged by the
  Owner's eye, never to a census still.
- **File-based only.** Nothing is ever played aloud (estate
  audio-silence rule).

## What it measures

| Block | Instrument | Reports |
|---|---|---|
| Format / streams | ffprobe JSON | container, duration, codecs, resolution, stated fps; measured fps = decoded frame count ÷ duration |
| Cut census | ffmpeg `select='gt(scene,T)'`, T = 0.5 default | cuts with per-cut scene scores, shot count, shot-length min/median/mean/max, cuts/minute |
| Cadence census | ffmpeg framemd5 | frames decoded, duplicate consecutive pairs, duplicate ratio, classification (bands in references/THRESHOLDS.md) |
| Geometry | ffmpeg cropdetect on every Kth frame + blackdetect | active-area box per segment with timestamps, black segments, modal box; boundaries ± one sample interval |
| Audio census | ffmpeg `ebur128=peak=true` + silencedetect −50 dB | integrated LUFS, true peak dBTP, LRA, full silence map (segments, longest, total) |
| Evidence stills | ffmpeg frame grabs | first frame, densest cut window, each non-full-frame geometry segment's midpoint — captioned by class |

**Alignment with `local-media-qa-gate`:** loudness/true-peak/LRA come
from the same instrument the gate uses (ebur128 summary), the silence
map uses the gate's silencedetect floor (−50 dB, d = 0.4 s), and
blackdetect uses the gate's parameters (d = 0.4, pix_th = 0.10) — so
census numbers and gate numbers are directly comparable. The audit's
hand census used silencedetect at −45 dB / 0.7 s and a loudnorm
analysis pass; the census adopts the gate's settings instead, and the
difference is stated wherever the two are compared. The census
*measures*; the gate *judges against presets*. Use both: census first
(what is it?), gate at delivery (may it ship?).

## Workflow

1. **Run the census**, resolved relative to this SKILL.md:

   ```sh
   python3 <skill-dir>/scripts/video_census.py FILE --out OUT_DIR
   ```

   Writes `OUT_DIR/<name>.census.json`, `<name>.census.md`, and
   `<name>.census-stills/` beside them. Options: `--scene-threshold`
   (default 0.5 — the audit's editorial line; lower catches
   within-shot churn), `--geometry-fps` (sampling target, default 2/s).
   The tool makes several full decode passes (framemd5, scene,
   cropdetect, ebur128); expect roughly 4–6× realtime on this VM.
2. **Read the exit code first**: 0 = census produced, 2 = file
   missing/unprobable. Then read the NOT MEASURED list before any
   number — it bounds what the census can support.
3. **File the census with the work it informs** (audit directory,
   verdict pack, production plan). A claim about a video's cut
   density, cadence, geometry, or loudness without its census is an
   unverified claim.
4. **Interpret downstream.** Mechanism extraction, estate mapping,
   and adaptation planning consume the census; they are separate acts
   with their own records (the fathom method: census → extraction →
   mapping).

## Re-validating the tool (positive controls)

The tool ships its own controls, media-QA style. On any machine with
ffmpeg:

```sh
python3 <skill-dir>/scripts/make_controls.py /tmp/vc-controls
```

- `pillarbox.mp4` — planted active box 896×720 at (192,0) for 0–4 s,
  full frame after; no audio stream (exercises NOT MEASURED).
- `held.mp4` — one frame looped, losslessly encoded; planted
  duplicate ratio ≈ 0.99, must classify held-frame dominant.
- `montage.mp4` — planted shots 1.0 / 2.0 / 0.5 / 3.0 s (cuts at 1.0,
  3.0, 3.5) + continuous tone; the cut census must recover the planted
  count and lengths, the silence map must be empty.

The full validation table — these controls plus the two estate
fixtures of record (Wrenna T1 shot; Wrenna welcome cinematic, whose
3.0 s black title segment and 4.3 s silent tail the census must find)
— is in the build record:
`~/workspace/video-census-tool-20261130/BUILD-RECORD.md`
(27 assertions, all passing at construction). Re-run it before
trusting the tool after any ffmpeg major-version change.

## Consumers

- **Fathom video audits** — the census is Part 1 of the audit shape;
  mechanism extraction and estate mapping build on it.
- **Adaptation / remake planning** — a reference's measured cut
  density, cadence, geometry, and loudness are the plan's ground
  truth (e.g. the MoonDeep fight-scene production plan).
- **Delivery characterisation** — what a finished estate cut
  measurably is, beside the media-QA gate's ship/no-ship verdict.
