# The Record→Recheck Loop — runtime motion measurement

Measure mode's method. The estate's UI-motion skills were
static: the gate judges what a diff *declares*, the audit reads
what the code *says*. This loop is the runtime half: instrument
the running app, record the motion it actually performs, rank
the defects by what they cost in frames, write tuned constants
back, and re-measure until the numbers converge. The loop
terminates on **measured convergence, not on opinion**.

Pattern provenance: the loop shape is Keyframer Inspector's
(`dev.keyframer/inspector`; SDKs MIT, hub closed-source),
banked REFERENCE-ONLY by the MCP Registry motion review,
2026-11-27 (`~/workspace/mcp-registry-motion-review-20261127/
REVIEW.md` §3.1). **No Keyframer tooling is installed, run, or
depended on** — the hub is a macOS-only closed desktop app, its
npm tools are Functional-Source-Licensed, and it has no SDK
for Slint; it cannot run on primo at all. What is banked is
the *loop*, re-based on the estate's stack and split across
the estate's existing boundaries (below). The capture
artifacts the loop consumes are specified in
`references/REALISED-CAPTURE.md`.

## The loop

0. **Preconditions.** The surface builds and runs; the
   renderer to capture on is named (shipping renderer;
   software-renderer captures labelled, per REALISED-CAPTURE's
   caveat); the trigger scripts for the interactions under
   measurement are written before the first capture.
1. **Record.** Capture each scripted interaction per
   REALISED-CAPTURE.md: frame burst + timing log + contact
   sheet + manifest. One baseline set per surface per build.
2. **Screen for safety first.** Before any ranking, read every
   sheet's luminance swings (OE-1b). A rapid large swing is a
   HIGH finding routed *out* of the loop — to remove mode and
   the review gate — never a tuning candidate. This step is
   not optional and not reorderable.
3. **Rank by frame cost.** Per triggered animation: frame cost
   (dropped frames + over-budget time, REALISED-CAPTURE.md),
   realised-vs-declared duration mismatch, drift tail for
   pointer-follow. Rank descending by frame cost. Declared
   values from the code are cited beside realised ones — the
   gap between them is often the finding.
4. **Tune — as a plan, not an edit.** This skill never writes
   source (Hard Rule 1), so the loop's write-back is a plan
   per `references/PLAN-TEMPLATE.md` carrying the tuned
   constants exactly: new values in the surface's
   `global Motion` token block (durations, easing tokens), or
   the structural fix the measurement points at (delete the
   smoothing `animate`, Timer → `animate` block). The plan is
   dispatched as a lane; its diff passes
   `local-review-ui-motion` like every other change. *This is
   the one deliberate divergence from the Keyframer original,*
   which writes back from inside the tool: the estate splits
   the write across the audit → dispatch → gate boundary that
   already governs every change these skills propose.
5. **Recheck.** After the lane lands, re-capture with the
   *same* trigger scripts, renderer, and cadence. Recompute
   the **full** ranking, not just the tuned item — a fix that
   pushes cost elsewhere has moved the defect, not closed it.
6. **Closure.** The loop closes on an item when its measured
   frame cost reaches zero dropped frames and zero
   over-budget frames in its window (or the motion is gone,
   per a gate-approved removal, and the recheck shows the
   removal), **and** no new defect has entered the ranking.
   Loop cap: two consecutive iterations with no cost movement
   on the top defect → stop tuning constants; the defect is
   structural (layout cost, binding fan-out — AUDIT-SLINT §5)
   and routes to audit mode or a build lane with the captures
   as its evidence.

## Standing constraints (not waivable by the loop)

- **OE-1b (D-785) outranks the loop.** Dynamic-stage
  transitions are measured for flicker safety first (step 2)
  and are **never "tuned" faster** by this loop — the only
  direction the loop may propose for a stage transition is
  slower/safer, and even then the loop cannot close it:
  dynamic-stage landings are held until slower, flicker-free
  clips pass the Owner's eye. A fast stage transition with a
  beautiful frame-cost number is still a safety finding.
- **Frame cost ranks; it does not admit.** Measured cost
  decides what gets attention first and whether a fix
  converged. It does not decide that motion is *good*.
  Where the defect is a feel defect (lag, drift, a settle
  that reads wrong), the Owner's eye closes the loop — the
  numbers get the loop to the recheck; the eye admits.
  Nothing in this method automates, pre-empts, or substitutes
  for the Owner's verdicts.
- **Settled motion stays settled.** Clock-driven ambient
  cycles documented as deliberate (Hard Rule 5) appear in
  captures as background. The loop measures triggered
  animations' windows; it does not rank the ambient set.

## Worked example (paper exercise — labelled as such)

*No capture was run for this example; it walks the loop on
paper against a real surface and a real, already-written plan
so the shape is concrete before any harness exists. Numbers
marked "expected" are derived from the declared code, not
measured.*

Surface: MoonDeep Slint prototype,
`~/workspace/moondeep-slint-proto-20261126/moondeep-slint/ui/app.slint`
(977 lines, commit `71c1058`). Its motion inventory is known
from this skill's self-test audit: two `animate` blocks
(toggle knob `x`, 120 ms ease-out, :119; pointer `parallax`,
250 ms ease-out, :175–176) plus the settled 50 ms Rust-clock
ambient set (breathing/sway/pendulum/blink — Hard Rule 5,
background only).

1. **Record (planned).** Trigger script: on the title screen,
   sweep the pointer left-edge → right-edge in ~600 ms, hold
   500 ms, sweep back. Per-frame capture on the shipping
   renderer. Expected artifact: contact sheet showing the
   three parallax layers (−12/+8/+16 px at :594/:640/:668)
   still travelling after the pointer stops.
2. **Safety screen.** No full-screen luminance content in this
   interaction; the trance grade is hold-driven and out of
   this script's window. Nothing routed out.
3. **Rank (expected).** Parallax: declared 250 ms smoothing on
   a pointer-follow property → expected drift tail ≈ 250 ms
   (≈15 frames at 60 Hz past pointer-stop) — the top defect,
   a feel defect (the scene trails the hand). Toggle knob:
   declared 120 ms, occasional-tier, expected cost ~0.
   Ambient set: not ranked (settled).
4. **Tune.** Already written as plan 001 in the self-test
   record: delete the `animate parallax` block at :176 so the
   property binds 1:1. Dispatched as a lane; diff through the
   review gate.
5. **Recheck (planned).** Same script, same renderer. Closure
   reading: layers settle within one frame interval of
   pointer-stop (drift tail ≤ 16.7 ms), zero dropped frames
   in the sweep window, knob unchanged in the ranking.
6. **Closure.** Numbers converge per step 5; because the
   defect is a feel defect, the loop's last act is putting
   the before/after contact sheets in front of the Owner's
   eye — his verdict, not the tail measurement, admits the
   fix.
