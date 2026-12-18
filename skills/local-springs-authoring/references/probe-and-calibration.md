# Probe, calibration, and battery — detail of record

Source: `~/workspace/animation-gap-g6-20261211/RECORD.md`
(sealed `3feef3f1…`).

## DRAG_SHAPE calibration scan

Drag retention is `1 − drag · DRAG_SHAPE`. Scan of record:
0.11 → overshoot 45–66% (two regions out of band) · 0.16 → max
54.0% · **0.20 → max 45.4%, all regions in band with margin**.
0.20 is a solver constant, not per-payload tuning.

## Gate-5b probe numbers (by-key Solenne fixture, this runtime)

25° displacement, 720 steps @ 60 Hz; overshoot % / settle steps:

- breast 45.39 / 70 · buttock 44.68 / 68 · thigh 27.46 / 57 ·
  belly 45.29 / 72 · upper_arm 34.83 / 69 · hair 37.50 / 74

All in band (overshoot ∈ (0.5, 60)%, settle < 720), equilibria
stable. C2 control (drag-0 breast): overshoot 100.51%, settle
720 — OUT of band, tripped.

Cross-reference, NOT equated: the banked 2D-solver probe of the
same payload values read breast 16.86%/7, hair 4.93%/9 — a
different measure in a different solver; both in band. Payload
params are taken **by key** from Solenne's banked derivation
record (`fleet-buildout-20261201/evidence/springs/solenne/
solenne_spring_derivation.json`, payload sha256 of record
`3ac6b8d7…`), bound to `one-import-defaults/1` v1.1.0 (sha256
`96e0d71e…`). The runtime consumes the payload as the derivers
emit it; it does not re-derive.

## Battery of record (`cargo test -p torogao-springs`, 10/0)

Payload parse (6-region by-key fixture) · probe all-regions in
band · twin-run hash-equal + drag-mutated sensitivity control ·
angle limit under violent ±0.5 m teleport anchors (finite +
within limit) · C1 stiffness 150 → `TG-SPR-001` · C1 unknown
kind → `TG-SPR-002` · C2 drag-0 breast out of band · malformed
payloads refused · authoring consistency (every payload chain
joint exists in the authored skeleton additions) · authoring
refusals.

## Proof artefact fixture bindings (labelled, of record)

`proof/g6-springs-proof.mp4`, sha256 `273858cb…` (H.264,
yuv420p, 960×540, 24 fps, +faststart verified). Fixture
character: hair ×3 chains (back 3-seg, l/r 2-seg), skirt ×4
(2-seg), breast ×2 (2-seg), authored via `author_aux_chains`.
Roots are code-authored integer-frame motion @ 24 fps × 96
frames (sway + bounce + two brisk lateral step-and-settle events
whose anchor acceleration excites the springs via `inert`).

Bindings: hair = defaults-table hair row; breast = cup-B runtime
basis 2.2581/0.461/0.41/0.03/32°/0.15; skirt = table `other`
base block 1.2/0.5/0.5/0.025/30°/0.2 — a FIXTURE binding,
labelled, because the table has no skirt row. Probe on the proof
payload's regions: hair 37.50%/74 · skirt 41.85%/70 · breast
45.39%/70 — all in band; C2 drag-0 control tripped (hair region
112.1% as emitted, settle 720). Determinism:
`proof/determinism.json` — twin-run hashes equal at checkpoints
0/24/48/72/95, first checkpoint `5cd83007…`.
