# Video Census — thresholds and calibration of record

Every value here is also printed in the tool's own output; this file
is the human-readable summary and the place a threshold change gets
recorded with its reason.

## Cut census

- Instrument: ffmpeg `select='gt(scene,T)'` + metadata print.
- Default **T = 0.5** — the fathom video audit's editorial-cut line
  (the reference read 172 cuts / 173 shots at 0.5; crossings at 0.3
  numbered 366, the excess being within-shot texture/motion churn).
- Instrument limit (measured 2026-11-30 on synthetic colour cuts):
  the scene score is a luma/chroma difference measure. Matched-luma
  saturated-hue cuts score low — red→green < 0.05, green→blue 0.40,
  blue→yellow 1.00. Dissolves and fades also score per-frame below
  hard-cut values. The census counts the cuts the instrument can see.

## Cadence census

- Instrument: ffmpeg framemd5; a consecutive pair is a duplicate when
  the decoded-frame hashes are identical.
- Bands (duplicate-pair ratio):
  - **< 0.02 — full-cadence.** The audit reference read 0.0026.
  - **0.02 – 0.40 — mixed cadence (held frames present).** The
    Wrenna welcome cinematic reads 0.034 (13 duplicate pairs, mostly
    its static title tail).
  - **≥ 0.40 — held-frame dominant.** On-twos at 24 fps reads ≈ 0.50;
    on-threes ≈ 0.67.
- Calibration (measured 2026-11-30): a literally frozen source
  encoded lossily (x264 defaults) reads **0.81**, not ~1.0 — encoder
  reconstruction differs between keyframe and copied frames. The same
  source encoded losslessly reads **1.0**. Both sit far inside the
  held-frame band; the classification is robust to encode loss, the
  raw ratio is not a pure source property and is reported with this
  note attached.

## Geometry census

- Instrument: ffmpeg cropdetect (limit 24, round 2) on every Kth
  frame, K = round(stated fps ÷ target sample rate, default target
  2/s); blackdetect (d = 0.4 s, pix_th = 0.10 — the media-QA gate's
  parameters) marks black segments, inside which samples report no
  active area.
- Boundary accuracy: one sample interval (0.5 s at defaults).
- Measured instrument behaviour: cropdetect does not log its first
  two sampled frames (warm-up). When the first logged sample lands
  within two intervals of t = 0, the first segment is extended to 0
  with that sample's box; the output's method text states this.

## Audio census

- Loudness / true peak / LRA: ffmpeg `ebur128=peak=true` summary —
  the same instrument as `local-media-qa-gate`'s loudness, true_peak,
  and LRA checks, so census and gate numbers compare directly.
- Silence map: silencedetect noise = **−50 dB**, minimum duration
  **0.4 s** — the gate's floor and minimum. (The 2026-11-30 audit's
  hand census used −45 dB / 0.7 s; values from the two settings are
  not interchangeable.)
- A silence segment open at EOF is closed at the container duration.
