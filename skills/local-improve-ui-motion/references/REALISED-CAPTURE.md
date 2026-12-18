# Realised-Motion Capture — frame bursts and contact sheets

The supporting method behind measure mode
(`references/RECORD-RECHECK.md`) and behind the review gate's
realised-evidence step (`local-review-ui-motion`). Everything
else in the estate's UI-motion skills judges *declared* motion —
the `animate` blocks and bindings as written. This method
captures *realised* motion: what a running app actually did,
frame by frame, when a named interaction fired.

Pattern provenance: the measure-the-running-thing stance and
the 50 ms frame-burst → contact-sheet shape are MotionLint's
(`io.github.bobaba99/motionlint`, MIT), banked REFERENCE-ONLY
by the MCP Registry motion review, 2026-11-27
(`~/workspace/mcp-registry-motion-review-20261127/REVIEW.md`
§3.2). **No MotionLint tooling is installed, run, or depended
on.** Its deterministic audit targets a live DOM via
Playwright; the estate ships no DOM. What is banked here is the
method, re-based on Slint: deterministic capture of realised
motion as an evidence artifact. (MotionLint's *standards* were
not banked — they duplicate `local-review-ui-motion`'s ten
standards almost rule for rule, a convergence the review
records, not a gap.)

## The artifact set

One capture produces four things, kept together:

1. **Trigger script** — the exact input sequence, written down
   *before* capturing: pointer path and timing, keypresses,
   the state the surface starts in. Rechecks reuse it verbatim;
   a capture without its script cannot be re-run and is not
   evidence.
2. **Frame burst** — frames sampled at a fixed cadence across
   the interaction's active window (below).
3. **Timing log** — one line per presented frame: timestamp
   offset from the trigger (ms), frame interval (ms), and a
   dropped-frame flag (interval ≥ 2× the frame budget).
4. **Contact sheet** — the burst frames assembled in capture
   order into one grid image, each cell stamped with its
   timestamp offset, assembled mechanically (e.g. ffmpeg's
   `tile` filter). The sheet is evidence, not illustration: it
   is what a reviewer — or the Owner's eye — actually looks at.

Plus a **manifest**: build commit, renderer (named — see the
caveat below), window size, cadence mode, trigger-script id,
reduced-motion and other motion-relevant settings, capture
tool and date.

## Cadence

Two modes; state which one a capture used, never mix within
one loop iteration:

- **Per-frame** (preferred): every presented frame, via
  whatever frame/screenshot hook the surface's harness already
  exposes. This is the only mode that sees dropped frames
  directly.
- **Fixed-interval burst**: one frame every **50 ms** across
  the window (MotionLint's cadence). Sees realised duration,
  drift tails, and luminance swings; cannot attribute
  individual dropped frames — say so in the manifest when this
  mode is used.

The method constrains the capture's *shape*, not its
implementation. Until a Slint motion-capture harness is
commissioned, captures come from hooks the surface already has
(renderer frame callbacks, screenshot facilities, screen
recording on primo sliced at the cadence). A capture whose
provenance cannot be stated in the manifest is not evidence.

## Determinism rules

A recheck is only comparable to its record if all of these
hold; the manifest exists to prove them:

- Same build (commit-stamped), same window size, same
  renderer, same cadence mode, same trigger script, same
  settings. Any deliberate change is a new baseline, labelled
  as such — never silently compared against the old one.
- **Renderer caveat:** transforms do not exist on Slint's
  software renderer — a transform entrance captured there
  reads as a pop that the shipping renderer would not
  produce, and vice versa. Capture on the renderer the
  surface ships on; where a surface can fall back to the
  software renderer, capture both and say which sheet is
  which.
- **Ambient motion is in frame.** Clock-driven cycles settled
  by design (the D-1397 layered-plates pattern — breathing,
  sway, blink) run during any capture. The analysis window is
  the *triggered* animation's window; the ambient cycle is
  background, not a finding (Hard Rule 5 applies to captures
  exactly as to code).

## What gets measured

From the timing log and sheet, per triggered animation:

- **Realised duration** — first frame where the driven
  property departs its start value → first frame where it
  settles within ε of target and stays settled for 2
  consecutive frames. Compare against the declared duration;
  a mismatch is data for the gate, not a rounding error.
- **Frame cost** — over the animation's active window:
  dropped frames (count) plus total over-budget frame time,
  Σ max(0, interval − budget), where budget is the target
  display's frame interval (16.7 ms at 60 Hz). This is the
  ranking number in the record→recheck loop.
- **Drift tail** (pointer-follow motion) — time between the
  trigger input's last change and the driven property's
  settle. Pointer-follow tracks 1:1 (AUDIT-SLINT §4); a tail
  beyond one frame interval is realised lag, measurable here
  even when the code "looks" direct.
- **Luminance swing** — per-frame mean-luminance deltas across
  the sheet. This is the OE-1b screen, run on every capture
  before anything else is read from it (see
  RECORD-RECHECK.md): rapid large swings are a safety
  finding, never a tuning candidate.

## What a capture is not

- **Not a verdict.** A capture ranks and evidences; it does
  not admit motion. Feel is the Owner's eye, as everywhere in
  the estate; the gate's Block/Approve still runs on the diff.
- **Not a substitute for the diff.** Declared-vs-realised
  disagreement cuts both ways: realised motion can be clean
  while the code is a Timer-stepping maintenance trap, and
  the gate judges the code too.
- **Not Keyframer or MotionLint output.** No registry tool
  produced, or can produce, these artifacts for a Slint
  surface. They are estate artifacts made by an estate method
  that two registry tools independently pointed at.
