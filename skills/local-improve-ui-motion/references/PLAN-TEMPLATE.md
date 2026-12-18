# Plan Template — estate lane-brief form

Every plan written by `local-improve-ui-motion` follows this
structure. The executor is a fresh lane with zero context from
the audit and zero taste — the plan must contain everything,
exactly. No references to "the audit above" or "the easing we
discussed." Every motion value is pulled from
`AUDIT-SLINT.md` — never approximated from memory.

Adapted from Emil Kowalski's `improve-animations/PLAN-TEMPLATE.md`
(github.com/emilkowalski/skills @ `64eb3deb`, MIT): the commit
stamp, verbatim current code, exact target state, ordered steps,
hard boundaries, drift-stop rule, and mechanical + feel
verification are his. The estate additions are the gate section
(verifier clause), the review-gate step, the bloch line, and the
skill-trust step — the boilerplate every estate brief carries.

```markdown
# NNN — <Short imperative title>

- **Status**: TODO
- **Commit**: <output of `git rev-parse --short HEAD` in the target repo when this plan was written>
- **Severity**: HIGH | MEDIUM | LOW
- **Category**: <audit category from AUDIT-SLINT.md>
- **Mode**: fix | remove | add
- **Estimated scope**: <n files, rough size>
- **Bloch**: origin_lane=<lane>, content_label=sfw (UI-motion plans are
  SFW by construction; if a plan ever touches NSFW-surface motion, label
  it at birth and keep it out of qompassai repos/callers)

## Problem

What is wrong, where, and why it matters to how the product
feels. Cite every location as `path/to/file.slint:123` (or the
Rust host file) and include the current code verbatim:

​```slint
// ui/app.slint:176 — current
animate parallax { duration: 250ms; easing: ease-out; }
​```

## Target

The exact end state. Every value spelled out — curves,
durations, token names, state/transition shapes. Never "use a
nicer easing":

​```slint
// target: the property binds directly; no animate block.
​```

## Surface conventions to follow

How this surface already does it, with one exemplar the executor
imitates (token names, file placement, host/shell split):

- Motion tokens live in `global Motion` in <file>; add new values
  there, e.g. `out property <easing> ease-out-strong: cubic-bezier(0.23, 1, 0.32, 1);`
- <exemplar file:line that already does this correctly>

## Steps

1. <One concrete edit per step: file, what changes, resulting code.>
2. …

## Gates

- **Verifier**: <named verifier per gate — the build, the test
  suite, the sibling review gate, the Owner's eye>. The executor
  proposes; the named verifier accepts. Executor run output is
  evidence, not a verdict.
- **Positive control**: <the planted error / known-bad input /
  marker proving the claimed path ran — e.g. "in a scratch copy,
  restore the old `animate` block; the review check must flag
  it. A clean result without its control in the same session is
  UNVERIFIED, not PASS.">
- **Mechanical**: <exact commands — cargo build, tests, rg
  sweeps — with expected outcomes>.
- **Review gate**: the resulting diff passes
  `local-review-ui-motion` (Block/Approve) before the plan counts
  as done.
- **Feel check**: run the UI, trigger <interaction>, and confirm:
  - <observable check, e.g. "the layers track the pointer with no
    trailing drift after it stops">
  - <e.g. "spamming the toggle never restarts the motion from zero">
  - Slow it down (longer-duration scratch build or frame-stepped
    capture) and confirm <detail>.
  - On the slowest target device (physical handset for mobile
    surfaces), confirm <detail>. Emulation proves nothing.
  - With reduced motion on, confirm movement is dropped but
    opacity/state feedback remains.
  - The Owner's eye is the verdict on feel; the feel check exists
    to put the right frames in front of it, not to replace it.

## Boundaries

- Do NOT touch <files/components out of scope>.
- Do NOT change structure/markup — motion properties only (unless
  a step says otherwise).
- Do NOT add new dependencies.
- Do NOT pre-empt or alter settled motion documented as
  deliberate (cite it if adjacent).
- **Drift-stop rule**: if a step doesn't match the code you find
  (drift since the commit stamp), STOP and report instead of
  improvising. A stale plan is re-audited, not adapted on the fly.
- Record every gate and guard as TRIPPED, HELD-UNTESTED, or
  NOT RUN with its evidence.

## Skill-trust recording

On close, record outcomes for any custom skill materially used
via `~/workspace/bin/skill-trust.py record` (a lane recording its
own work labels it `self-reported`).

## Done when

<Machine- or eye-checkable completion criteria.>
```

## Notes for the plan author

- One plan per finding. Two findings may merge into one plan
  only if they share every file and the same fix pattern (e.g.
  the same token swap across components).
- For **remove** plans, the Problem section additionally carries:
  the gate-tree branch that condemned the item, the hazards
  checked (from the SKILL's removal-hazard list) with their
  outcomes, and the cleanup the removal orphans (dead `animate`
  blocks, unused tokens, host code that waited on the motion).
- For **add** plans (from find mode), the Problem section
  carries the four gate answers (frequency, purpose, speed,
  function) recorded during the audit.
- The feel check is not optional. Motion can be mechanically
  correct and still feel wrong; give the executor — and the
  Owner reviewing the result — concrete things to watch for,
  slowed down.
