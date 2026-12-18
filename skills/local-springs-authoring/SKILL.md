---
name: local-springs-authoring
description: >-
  Author and evaluate aux chains (hair / skirt / breast) with the
  estate's deterministic springs runtime: the torogao-springs crate
  (branch pax/animation-g6-springs-20261211) evaluates
  ai.qompass.torogao.softbody v1 payloads as per-segment angular
  spring-dampers at fixed-step integer frames, proven deterministic
  by a SHA-256 state_hash twin-run; authoring is data —
  AuxChainSpec lists the parametric builder surface and a hand
  editor both consume. Use when adding secondary motion to a rig,
  deriving or probing a spring payload (gate-5b band discipline),
  or reviewing a springs claim. Trigger keywords: springs,
  torogao-springs, aux chain, AuxChainSpec, softbody payload,
  gate 5b, spring probe, TG-SPR, hair chain, skirt chain.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: animation-gap-g6-20261211
  category: animation-motion
  content_label: sfw
---

# Springs Authoring — the aux-chain runtime discipline

Built 2026-12-11 (gap G-6). Record of record:
`~/workspace/animation-gap-g6-20261211/RECORD.md` (sealed
`3feef3f1…`). Crate: `torogao-springs` on torogao branch
`pax/animation-g6-springs-20261211` (tip `76e21578`, base
`ccfdbaa4`; merge-ready, **not on main** at distillation time).
Ownership of record: this runtime is the estate's one springs
solver — the clean-room 3D programme consumes it for staging and
does not build a second solver.

References index (load on demand, not by default):
- `references/probe-and-calibration.md` — the DRAG_SHAPE
  calibration scan, gate-5b probe numbers of record, the battery
  list, and the proof artefact's fixture bindings.

Plain-English version: hair, skirt, and breast chains are not
keyframed — they are simulated by a small deterministic spring
model whose parameters come from the payload the fleet derivers
already emit. Same payload + same root motion = byte-identical
state hash, every run. Authoring a chain is writing a spec row,
not writing solver code.

## The model (and why it is this model)

Per-segment **angular spring-dampers** — the references' own
model (Hypno's `BreastSpring`/Bouncer class). Fixed-step,
integer-frame, at a declared rate. Per segment: gravity torque
`(d × ĝ)·(g·gravity_power/L)`, spring torque
`(d × rest_dir)·(stiffness · SPRING_SCALE=22)`, anchor-acceleration
pseudo-force coupled by `inert`, drag retention
`1 − drag · DRAG_SHAPE` with **DRAG_SHAPE = 0.20** (a solver
constant set by calibration scan — see the reference — never
per-payload tuning), exact Rodrigues rotation, hard per-segment
angle-limit clamp.

**The Verlet chain was built first and REJECTED on measurement**
(investigate-and-reproduce): a Verlet particle chain with
Gauss-Seidel length projection read step-response overshoot
**128%** on the breast region, pinned at the angle limits —
projection pumps energy at projection-carry 0 / 0.25 / 0.5 /
0.75, and carry 1.0 kills the swing entirely (0%). The angular
model is a clean damped oscillator per segment, monotone in
drag. Do not re-propose a Verlet chain for this runtime without
new measurements that answer that record.

Second measured defect, cured in the runtime: rest geometry
frozen from a POSED state makes the angle limit fight the pose
(chain froze at exactly 25°−18° = 6.97°). Rest geometry freezes
at build time from `ChainRest.anchor_rest`.

## Determinism proof

`state_hash()` = SHA-256 over frame + all segment directions /
angular velocities (f64 LE bits, payload order). The battery's
twin-run check requires hash equality across two full runs, plus
a drag-mutated sensitivity control (the hash must *change* when
the physics changes). The proof artefact's checkpoints
(0/24/48/72/95) hash-equal, first checkpoint `5cd83007…`.

## Authoring — AuxChainSpec

`authoring.rs::author_aux_chains` is the parametric builder
surface. A spec is data: `AuxChainSpec` {kind `hair`/`skirt`/
`breast`, root_joint, label, segments, segment_len, rest_dir,
params} → skeleton additions `sb_<kind>_<label>_<i>` parented
root→tip with rest offsets, grouped into one payload region per
kind whose chains reference exactly those joints. The spec list
is what a hand surface edits; the function is the code surface —
dual usability, per estate doctrine. `skirt` is a payload kind
admitted by the parser for this authoring (the defaults table
carries no skirt row — fixture bindings must say so when they
borrow another row's values).

## Named refusals

- `TG-SPR-001` — parameter out of band (stiffness must be in
  (0, 150); the planted 150 is refused).
- `TG-SPR-002` — unknown payload kind.
- `TG-SPR-003` — malformed payload.
- `TG-SPR-004` — authoring refusal: missing root, duplicate
  label, name collision, segments outside 1..=8, segment_len
  outside (0, 0.5], zero rest_dir, per-kind params disagreement.

## Gates

- **Gate-5b probe**: 25° displacement, 720 steps @ 60 Hz, swing
  measured against each chain's own rest direction; band =
  overshoot ∈ (0.5, 60)%, settle < 720 steps, equilibrium
  stable. The probe measures PARAMS over the canonical chain —
  not the authored geometry (the record's breast end_offset
  probe read 0%/720 through the authored forward-pointing
  geometry; both facts are of record, neither was bent).
- **Battery of record**: `cargo test -p torogao-springs` —
  **10/0**, including the planted controls: C1 stiffness 150 →
  `TG-SPR-001`, C1 unknown kind → `TG-SPR-002`, C2 drag-0 breast
  out of band (100.51% overshoot, settle 720 — tripped, as a
  control must).
- **Proof artefact**: `proof/g6-springs-proof.mp4` (H.264,
  yuv420p, +faststart, sha256 `273858cb…`) — a fixture character
  (no canon character) with hair ×3 + skirt ×4 + breast ×2
  chains under code-authored root motion. **Keeper-CANDIDATE
  only**: every frame is captioned CONSTRUCTION CLASS and the
  Owner's eye has not run. It is the first spring payload
  evaluated inside a runtime clip in the estate — claim exactly
  that, no more.

## Honest limits (named in the record; do not exceed them)

- **Anchors translate only.** v1 rest directions are world-frame;
  a rotating head/torso anchor frame needs rest dirs carried by
  the anchor's frame — next increment, not approximated.
- **No collision solver.** `hit_radius` is parsed and
  band-checked but is not yet a collision solver.
- **No cloth.** Inter-segment coupling is FK-position only; no
  segment-to-segment torque transfer. This runtime closes
  springs, not cloth — cloth remains absent, as the census said.
- Population-scale performance (~609 segments) is **not**
  measured in the source record; do not claim a step cost.
