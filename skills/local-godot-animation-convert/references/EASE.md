# Godot `Math::ease` — the true table

The fleet-shared reference for Godot's per-key transition
curve. The reference implementation is
[`godot_ease.py`](godot_ease.py) (stdlib-only, self-verifying);
this annex is the same law in prose.

**Provenance.** Read from the Godot engine source
(`core/math/math_funcs.cpp`, `Math::ease`) and
measurement-verified by the Modification App animation rung
(lane C, RECORD-C addendum 4 — hatch
hatch `~/workspace/modification-app-pipeline-20261217/RECORD-C.md`,
sealed `f1921385…`). The corpus census behind it: 106 keys
with transition != 1 across the title's animation population,
two routes agreeing — 0.0 ×64, −2.0 ×18, 2.0 ×16, 0.5 ×7,
1.035265 ×1.

**The struck law.** The naive statement "the eased curve is
the power curve u^p" is STRUCK: it holds only for p ≥ 1. It
was the conversion law's P1 form and produced a measured
deviation artefact of 6,534.86 (u^(−2) exploding at the
sampler's first point) before the engine source replaced it.
Do not reintroduce it.

## The law

With u clamped to [0, 1] and p the key's transition value:

| class | ease(u, p) | d/du at u=0 | d/du at u=1 | d/du at u=½ |
|---|---|---|---|---|
| p > 1 | u^p | 0 | p | p·(½)^(p−1) |
| p = 1 | u | 1 | 1 | 1 |
| 0 < p < 1 | 1 − (1−u)^(1/p) (ease-out) | 1/p | 0 | (1/p)·(½)^(1/p − 1) |
| p = 0 | 0 (constant — the segment holds its start value) | 0 | 0 | 0 |
| −1 < p < 0 | out-in: ½·(2u)^(−p) for u < ½, mirrored above ½ | ∞ | ∞ | −p |
| p = −1 | u (exactly the identity) | 1 | 1 | 1 |
| p < −1 | in-out: ½·(2u)^(−p) for u < ½, mirrored above ½ | 0 | 0 | −p |

For p < 0 both halves meet at (½, ½) with slope exactly −p;
the two negative classes differ only in their endpoint
derivatives (infinite for −1 < p < 0, zero for p < −1).

## How converters use it

- A segment whose start key carries transition p is
  represented in torogao-motion-clip/2 as: p = 0 → `step`;
  p = −1 → `linear`; otherwise `cubic` whose endpoint
  tangents are the segment secant scaled by the endpoint
  derivatives above (for −1 < p < 0 the infinite derivatives
  are approximated by the midpoint slope −p at both ends — a
  named approximation, never a silent one).
- Every eased segment's fidelity is **measured**: the max
  interior deviation between this curve and its Hermite
  representation, sampled at 33 points (value space; theta
  space on rotation channels), recorded per segment in the
  conversion sidecar and aggregated in the run report.
- On cubic-interpolated source tracks the transition's
  interior effect is a named UNMEASURED class (whether
  Godot's cubic evaluator applies transitions is not
  established); endpoints remain exact.

## Verification

`python3 godot_ease.py --verify` — 43 checks: per-class
endpoint derivatives and midpoint slopes by finite difference
against this table (with the convergence-law measurement for
p barely above 1, where a fixed-h quotient cannot resolve
the 0 derivative), the closed-form special cases (identity,
step, u², 1−(1−u)²), midpoint continuity at p = −2, and the
corpus population exercised value by value. Proven run
2026-12-17: 43 PASS, 0 failures.
