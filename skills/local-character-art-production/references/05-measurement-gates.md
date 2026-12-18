# 05 — Measurement gates

Gate order is the lesson: **the read first, structure second,
numbers last.** Every gate below exists because the one after it
once passed something the one before it would have caught.

## Gate 1 — The read (primary, human, at deployment size)

- **Loop-read (animation):** assemble the preview at the exact
  deployment size and timing and watch it loop. Does a named part
  travel a designed arc? Does the face live? Does closure (last →
  first frame) pass unnoticed? If the motion doesn't read as
  animation, FAIL — regardless of any number.
- **Strip-read (animation):** the frozen row itself must show the
  story: pose variety across figures (hand heights, leans, head
  angles, expression states). A row that reads as one stance repeated
  fails even if its loop diffs measure well.
- **Contact-sheet read (sets):** the whole set at once, at the size
  the user reviews. Identity uniform? Every emotion reads as itself?
  Pairwise body uniqueness (expression portraits)? GAP cells labeled?
- **Enlargement read:** 2× crops of heads/hands/props; full-size view
  for cleanliness (residue, speckle, stray components, drawn panel
  furniture). What passes at thumbnail and fails at 2× fails.

## Gate 2 — Structural audits (programmatic)

- **Figure count, component-verified:** connected-component analysis
  per panel/half — exactly N figures, **one component each**, zero
  strays above a small px threshold. Legitimate detached pieces
  (a cable run) are named exceptions, measured, and recorded.
- **Framing:** every figure fully inside the canvas — bbox margins
  on all sides; boots/head clipped = fail; figures bridging into a
  neighbor's column (merged content groups) = fail.
- **Seam audit (multi-half work):** the two halves must agree at the
  join — same design rendering (braid mass/length/pattern, outfit),
  compatible stance family, seam diff in family with the row's other
  steps. Halves from different generations drift; measure the join,
  don't assume it.
- **File spec:** exact dimensions, format, background value
  (e.g. flat #FF00FF), alpha convention (binary where the pipeline
  expects it).

## Gate 3 — Numeric measurements (sanity floors + targeted audits)

- **Diff metrics (animation):** consecutive + quarter-cycle mean
  |Δ| and % px changing, against the reference strip's band.
  Use: catching near-clone frames. Never use: proving motion —
  diffuse micro-drift scores in-band while nothing travels.
- **Landmark proportion audit:** on the idle/rest row, measure
  segments (crown→chin, chin→belt, belt→sole, shoulder→hand,
  hairline→chin) with gridded crops (5× overlays help). Compare to
  the **governing reference's measured plan** — which is a specific
  character's audited numbers when the user names one, not a fleet
  median by default (a median matched nobody when the user's eye was
  comparing against one specific character). Tolerance ±2 px at
  sheet scale; bbox equality alone is NOT a pass.
- **Color verification by sampling:** when a value matters (hair
  color vs a recorded target, emblem colors), measure it with one
  declared sampling discipline (region masks by hue/sat/val windows;
  braid and crown sampled separately — a whole-figure mask drowns in
  pants/outline pixels). **Calibrate the discipline against a source
  with a recorded value first** (reproduce the record, then trust
  the comparison). Report mean + median per channel and Δ vs target.
- **Diff confinement audits (repairs):** changed-px count + bbox of
  the change region + explicit zeros where nothing may change
  (protected zones), alpha byte-identity where claimed.

## Verdict discipline

- Gates run in order; a fail stops the round for that attempt —
  record which gate, with the evidence (crop, number, quote).
- Partial passes are keeper material, not installs: a passing half,
  a passing expression journey on a bridged strip — preserved,
  named, and built on next round.
- Disclose residuals with the pass: closed-eye figures, thin
  margins, a slimmer second half, a braid-weave artifact of scaling.
  The user overrules or accepts with eyes open; nothing rides along
  silently.
