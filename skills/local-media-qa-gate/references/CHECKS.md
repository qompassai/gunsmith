# Media-QA gate — check inventory, thresholds, provenance

Adapted from rogermsc/rendercheck (MIT) on 2026-11-27. Upstream has 19
checks; this gate implements 18 of them — every one except the refused
vision check — including `lip_sync` as a conservative correlation check
with an abstain rule, and adds one estate leg of its own (`probe`, the
fail-closed ffprobe check).
Thresholds marked *upstream* are rendercheck's, set by defects that
actually shipped in its author's pipeline; *estate* values were chosen
for this gate and are named constants at the top of
`scripts/media_qa.py`, where a reviewer can change them deliberately.

## Implemented checks

| Check | Measures | Fails when | Threshold source |
|---|---|---|---|
| `probe` | ffprobe reads ≥1 stream | unprobable / no streams | estate (fail-closed) |
| `duration` | container duration vs `--expect-duration` | off by > max(0.5 s, 2%) | upstream shape |
| `has_sound` | audio stream exists, decodes, peaks | no stream, 0 samples, or peak ≤ −60 dBFS | upstream |
| `loudness` | integrated LUFS (ebur128) vs preset | outside preset target ± tol | upstream presets |
| `true_peak` | true peak (ebur128 oversampled) | above the preset's ceiling | upstream presets |
| `loudness_range` | LRA (ebur128) | > 20 LU | estate |
| `dead_air` | longest silencedetect segment (< −50 dB) | > `--max-silence` (3.0 s; 5.0 podcast) | upstream |
| `clipping` | samples at 0 dBFS (exact count, decoded PCM) | > 0 samples | upstream |
| `truncation` | end-of-file fall-off: last 0.2 s vs prior 1 s | content > −45 dBFS at EOF with < 3 dB fall-off | upstream shape, estate constant |
| `pace` | script words / audio minutes | > 245 or < 110 WPM | upstream |
| `speaker` | script's self-introduction vs assigned presenter | intro names a different roster member | upstream |
| `captions` | caption↔audio offset by activity-envelope correlation | \|offset\| > 0.75 s; abstains when no silence structure or a weak peak | upstream limit |
| `streams_aligned` | per-stream durations | diverge > 0.5 s | estate |
| `black_frames` | longest blackdetect run (pix_th 0.10) | > 0.5 s | estate |
| `frozen` | longest freezedetect run | > 2.0 s | estate |
| `format` | width/height/fps vs expectations; VFR where CFR assumed | any mismatch | upstream shape |
| `audio_format` | channels / sample rate vs expectations | any mismatch | upstream shape |
| `not_blank` | still luma spread p95−p5 | < 5 of 255 (flat canvas, any colour) | upstream method |
| `lip_sync` | picture-motion ↔ speech-envelope correlation | \|offset\| > 0.25 s; **abstains (SKIP)** when the peak does not stand clear | upstream method, estate limit |

Presets (target LUFS / tolerance / true-peak ceiling), verbatim from
upstream: youtube −14/1.0/−1 · spotify −14/1.0/−1 · tiktok −14/1.5/−1 ·
podcast −16/1.0/−1 · apple −16/1.0/−1 · web −16/2.0/none ·
ebu −23/1.0/−1 · atsc −24/2.0/−2 · netflix −27/2.0/−2.
Plus one estate preset of its own: **sfx — none / none / −1** (below).

## The `sfx` preset (estate, 2026-12-02 — Sex SFX Library, Gap G3)

Per-file SFX library items are not finished deliverables, so the
deliverable loudness targets do not bind them (PLAN §4.4). The preset
re-parameterises the existing battery; it adds no new check:

- `true_peak` binds at **−1 dBTP** — the one loudness-class rule a
  library file must obey.
- `loudness` and `loudness_range` **SKIP by design** (the preset
  states no integrated-LUFS target): a sub-second transient
  legitimately reads −inf LUFS, and LRA over one transient or one
  loop period is not a conformance measure. SKIP here is the preset
  speaking, not a measurement failure.
- `audio_format` enforces **48 kHz** conformance under this preset
  (the programme format, PLAN §6) unless `--expect-rate` overrides
  it. Channel count is not prescribed by the programme and is only
  checked when `--expect-channels` is given.
- The defect battery binds unchanged: `has_sound` (not silent),
  `clipping` (0 samples at 0 dBFS), `dead_air`, `truncation`.
- **One-shots vs loops:** the same battery runs on both. A one-shot
  is judged on its defined tail (the truncation fall-off rule); a
  loop's end is its loop point, judged by the same fall-off rule —
  a loop that must wrap seamlessly should be rendered so its end
  meets its start, and a hard mid-sound cut trips either way.

Validation (Lane P1a, 2026-12-02; generated data files, no playback):
clean 48 kHz 24-bit one-shot PASS (true peak −3.40 dBTP, truncation
fall-off 19.5 dB, audio_format PASS); silent control TRIPPED
`has_sound` at −120.0 dBFS; clipped control TRIPPED `clipping`
(23,720 samples at 0 dBFS) and `true_peak` (0.00 dBTP); truncated
control TRIPPED `truncation` (0.0 dB fall-off, content still at
−9.0 dBFS); a 44.1 kHz control TRIPPED `audio_format`
(44100 != 48000). Record:
`~/workspace/sex-sfx-library-20261202/lane-p1a-builds/RECORD.md`.

## Refused by name

- **`looks_ok`** — upstream's vision check; needs `ANTHROPIC_API_KEY`
  and a hosted model. Refused under the estate's local-only constraint,
  and doubly refused under estate doctrine: no server verdict carries a
  visual verdict; the Owner's eye is the visual gate. Not implemented,
  not stubbed, not configurable.

## Known limits (stated, not smoothed over)

- `lip_sync` is a coarse pipeline-break detector, exactly as upstream
  frames its own version: it catches half-second-class errors and
  abstains often. It does not certify sync at perceptual tolerances
  (EBU R37: +40/−60 ms). A SKIP from it means "unmeasured", and a PASS
  means "not grossly broken" — nothing more.
- `captions` reports a constant offset only. Upstream also estimates
  drift; this adaptation does not, and says so: a drifting caption file
  whose mean offset is small can pass. Recorded as a gap, not hidden.
- `loudness` reads ffmpeg ebur128's integrated value (BS.1770
  family). It is a gate number, not a mastering certification.
- `pace` counts words in the script; it cannot tell whether the voice
  read *this* script — only how fast the words it was handed would be.
- Defaults assume spoken-word content (upstream's stated scope): music
  masters will trip pace/dead-air expectations that were never written
  for them. Use `--only`/`--skip` for music deliverables.

## Validation

Positive controls are generated by `scripts/make_controls.py` (clean
control + one-defect files, sample-exact audio synthesis). The
adaptation lane's measured validation table — every defect, the
assertion that caught it, and the measured trip value, plus the clean
control's full pass — is in
`~/workspace/rendercheck-adapt-20261127/RECORD.md`. Checks without a
synthesised control are recorded HELD-UNTESTED there.
