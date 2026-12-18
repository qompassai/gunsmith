---
name: local-scan-wrap
description: "Carry a scanned subject into the estate's standard topology: local photogrammetry (Meshroom/AliceVision) from a photo set, then non-rigid wrapping of a factory standard-topology basemesh onto the scan (NICP with Laplacian-smoothed displacement field, shape-key field transfer), so the result keeps the basemesh's topology, UVs, weights, rig and expression panel while taking its form from the scan. Use when the Owner asks to scan-wrap a subject, fit a basemesh to a scan, build a digital double, or evaluate the MetaHuman/Wrap route locally. Local/free only; MetaHuman itself is grammar study, never a dependency (its licence bars AI training and it cannot carry estate titles)."
content_label: sfw
---


# Scan-Wrap — photogrammetry → standard-topology wrap

Run end-to-end 2026-12-04 (industry-methods programme lane 1):
Wrenna photo set (60 rendered views) → Meshroom reconstruction
(60/60 views solved, rc=0) → Prima factory basemesh wrapped onto the
scan → rigged GLB through a bend gate. **CORRECTION (2026-12-04,
rule 13): an earlier version of this skill claimed the route "proven";
the wrapped artefact's stills show tangled hair/outfit shells — the
pipeline runs end-to-end and every mechanical gate passes, but the
wrap quality is NOT proven and the keeper bar was NOT REACHED. See
the lane VERDICT.md.** Lane record:
`~/workspace/industry-methods-programme-20261204/scan-wrap/`
(EXPLORATION.md / VERDICT.md / ADAPTATION-LEDGER.md).

## The grammar (what the industry route actually is)

- **The scan is the source of truth for form; the basemesh is the
  source of truth for topology, UVs, rig and panel.** Never ship the
  raw scan mesh as a character: it has no rig, no panel, no edge flow.
- **MetaHuman Identity is the same sentence in Epic's grammar**: a
  scan/sculpt fitted to "the same topology and the same standard rig
  as all MetaHumans", after which performance solves onto that rig's
  controls as editable curves. The estate analogue of the Animator
  solve is the motion-clip freeze: performance becomes deterministic
  rig/curve data, never a driven mesh. MetaHuman is **studied, not
  adopted**: UE-licence + AI-training bar + engine lock; the grammar
  transfers, the dependency does not.
- **Wrap4D's lesson**: correspondence over time (same topology across
  expressions) is what makes expression libraries blendable. The
  estate form of that rule is the shape-key field transfer below.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-scan-wrap/SKILL.md (~1664 est. tokens)
- scripts/bend_gate.py — 3481 bytes
- scripts/gt_chamfer.py — 2529 bytes
- scripts/render_photos.py — 5167 bytes
- scripts/render_still.py — 2048 bytes
- scripts/run_recon.sh — 628 bytes
- scripts/wrap.py — 11315 bytes
