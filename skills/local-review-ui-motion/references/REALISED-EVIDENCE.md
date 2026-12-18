# Realised-Motion Evidence — judging what the motion did

The gate's standards judge what a diff *declares*. This
reference covers the second kind of input: a **realised-motion
capture** — a frame-burst contact sheet + timing log of the
running app performing the interaction the diff changes,
produced by the capture method in
`~/workspace/custom-skills/local-improve-ui-motion/references/REALISED-CAPTURE.md`
(that file lives in the sibling audit skill, not in this
skill's `references/`; full path given 2026-12-01, U-MEDIA)
(fixed-cadence bursts, trigger script, manifest). Where such a
capture exists, the review judges declared *and* realised
motion; a contradiction between them is itself a finding.

Pattern provenance: the measure-the-running-thing stance is
MotionLint's (`io.github.bobaba99/motionlint`, MIT), banked
REFERENCE-ONLY by the MCP Registry motion review, 2026-11-27
(`~/workspace/mcp-registry-motion-review-20261127/REVIEW.md`
§3.2). **No MotionLint tooling is installed, run, or depended
on, and none of its checks are imported.** Its standards set
duplicates this gate's ten standards almost rule for rule —
its named catches (ease-in dropdowns, 600 ms modals,
scale-from-0) are Standards 3, 4, and 5 here, in Slint form,
with the OE-1b override it has no concept of. That overlap is
recorded as **convergence** — an independent tool arriving at
the same rules — not as a source. What the estate took is the
methodological residue its own gate lacked: deterministic
capture of realised motion as a gate input. MotionLint's
vision-LLM review half was not taken at all: its judging
providers are external APIs, fenced by the Owner's
local-only constraint and the rose-only serving rule.

## When a capture is valid evidence

Judge a capture only if its manifest establishes:

- Build commit matches the diff under review (or the capture
  is explicitly a *before* baseline for it).
- Renderer is named, and is the renderer the surface ships
  on. Software-renderer captures of transform motion read as
  pops by construction — a pop visible only there is a
  renderer note, not a finding against the diff.
- Trigger script is present and exercises the interaction the
  diff changes. A capture of a different interaction is
  evidence about that interaction only.
- Cadence mode is stated (per-frame, or fixed 50 ms burst —
  the latter cannot attribute individual dropped frames, so
  dropped-frame findings need per-frame captures).
- Reduced-motion state is recorded; a capture taken with it
  on is judged against the reduced-motion expectations, not
  the standard ones.

A capture failing any of these is noted as invalid evidence
and the review proceeds on the diff alone — it does not make
the verdict UNVERIFIED (the control pair does that), and it
never upgrades a verdict.

## Declared vs realised — the mismatch table

| Realised reading | Declared (diff) | Finding |
| --- | --- | --- |
| Realised duration exceeds the Standard 4 budget (or the element's per-element budget) | Declared duration within budget | Standards 4 + 7: something per-frame is costing time (layout-fed property, binding fan-out, host per-tick work). Cite the capture's timing log beside the `file:line`. |
| Dropped frames inside the animation's window (per-frame capture) | Any | Standard 7 performance finding, tier 3. Frame cost is the severity evidence. |
| Pointer-follow drift tail > 1 frame interval after input stops | Property bound to the pointer | Standard 6 in realised form: smoothing on a pointer-follow path, whatever the code shape that produces it. |
| Motion present in the capture | No corresponding `animate`/transition/host driver in the inventory | Inventory failure — say so in the verdict; motion the review cannot attribute is motion it cannot clear. |
| Rapid large per-frame luminance swings anywhere in the sheet | Any | **Automatic Block** under the OE-1b override — the capture is the flicker evidence the diff alone might not prove. |
| No motion in the capture where the diff declares some | `animate` block / transition present | The declared motion does not realise (dead binding, unreachable state, renderer fallback). Finding against the diff: it ships inert motion code. |
| Realised matches declared, no dropped frames, no luminance issue | — | Supports Approve on the mechanical standards it touches. It says nothing about feel — the Owner's eye still closes that, as always. |

## What realised evidence is not

- **Not a replacement for the diff review.** The ten
  standards run in full regardless; a clean capture does not
  excuse `ease-in` in the code, and a dirty capture does not
  block a diff whose declared motion is clean but whose
  *host* is overloaded — cite which side each finding lives
  on (diff, capture, or the contradiction).
- **Not Keyframer/MotionLint output.** No registry tool
  produces captures for a Slint surface. The companion loop
  that *acts* on captures — rank by frame cost, tune,
  re-measure to closure — is `local-improve-ui-motion`'s
  measure mode; this gate only judges.
- **Not an Owner-verdict substitute.** A contact sheet is one
  of the artifacts that can be put in front of the Owner's
  eye; the sheet's existence never upgrades a mechanical
  Approve into an admission of the motion.
