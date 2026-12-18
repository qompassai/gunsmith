---
name: local-scan-wrap
description: "Carry a scanned subject into the estate's standard topology: local photogrammetry (Meshroom/AliceVision) from a photo set, then non-rigid wrapping of a factory standard-topology basemesh onto the scan (NICP with Laplacian-smoothed displacement field, shape-key field transfer), so the result keeps the basemesh's topology, UVs, weights, rig and expression panel while taking its form from the scan. Use when the Owner asks to scan-wrap a subject, fit a basemesh to a scan, build a digital double, or evaluate the MetaHuman/Wrap route locally. Local/free only; MetaHuman itself is grammar study, never a dependency (its licence bars AI training and it cannot carry estate titles)."
metadata:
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

## Route

1. **Photo set.** Real photos, or — for an estate-held subject — a
   rendered orbit set (Blender official build, Eevee): rings at
   ~8°/32° elevation ×24 azimuth + a high ring ×12, 900×1100.
   - **Speckle rule (proven necessary for toon/flat subjects):**
     flat-shaded surfaces starve SfM feature extraction. Apply a
     procedural speckle material override + a textured ground disc
     for the photo pass only (the projected-speckle analogue from
     real scan stages). The subject's own materials are untouched.
   - Blender 5.3 note: the Eevee engine enum is `BLENDER_EEVEE`,
     not `BLENDER_EEVEE_NEXT`.
2. **Reconstruct.** Meshroom (`meshroom_batch`) from the estate trial
   prefix on primo
   (`~/.local/share/pax/trial4-meshroom-20261130/`, MPL-2.0). Pin the
   GPU by UUID (`CUDA_VISIBLE_DEVICES=GPU-…`) when another programme
   owns a card; nice the run under shared load. SfM output is
   up-to-scale and in an arbitrary frame — that is expected, the wrap
   alignment stage absorbs it.
3. **Wrap** (`scripts/wrap.py`, Blender official, headless):
   ground-plane RANSAC → up axis; height-anchored uniform scale
   (character height is the scale anchor of record); azimuth search +
   rigid ICP; then NICP: per-vertex nearest-scan-point targets,
   displacement field Laplacian-smoothed over the mesh graph,
   step/stiffness schedule fixed in the script, outlier verts
   (distance > 6% of height) get zero target weight.
   - **Shape-key field transfer (binding rule):** shape keys store
     absolute coordinates, so editing the Basis alone corrupts the
     panel. Apply the *same per-vertex displacement field* to every
     key block. Armature, weights, UVs and materials ride untouched —
     that inheritance is the whole value of wrapping.
   - **Mandatory positive control:** run `--selftest` (basemesh
     against itself) in the same session first. It must return
     displacement 0.0 and Chamfer 0.0 exactly; a non-zero self-test
     invalidates the session's wrap numbers.
   - **Crop rule (proven necessary 2026-12-04):** the ground disc
     reconstructs as ~78% of scan verts and poisons ICP scoring and
     NICP targets alike (v1 ICP residual 1.22 → 0.14 cropped). Always
     run with `--crop-scan` (character column: above the ground band,
     within 0.34 × height of the centroid axis).
   - **Tangling fence (the lane's hard lesson):** unconstrained
     per-vertex nearest-point NICP tangles thin shells (hair,
     outfit) even when every Chamfer number improves — Chamfer is
     blind to face tangling. A wrap is not done until a rendered
     still has been LOOKED at; numeric fit alone is UNVERIFIED.
     Landmarks/correspondence constraints or a normal-aware target
     rule are the named cure, unbuilt.
   - Metrics are mechanical: symmetric Chamfer (KD-tree, fixed seed)
     before/after, displacement mean/p95/max, in a JSON sidecar.
4. **Finish gate.** A10.2 census on the exported GLB (Y-1 census tool)
   + bend gate (`scripts/bend_gate.py`): pose elbow/knee/neck/
   shoulder, verify finite verts, unchanged counts, mean motion above
   threshold, bbox ratio < 1.6. The zero-weights control copy must
   TRIP the gate (no motion) — a gate that passes a weightless mesh
   is not a gate.

## By hand (dual usability)

Every stage has a hand route in Blender's UI: Shrinkwrap modifier +
sculpt brushes for the wrap, Data Transfer for weights, the same
census/bend checks from the properties panels. The scripts exist so
the route is deterministic and inspectable; the parameters (tau,
step schedule, smoothing lambda schedule) are named constants a human
can set identically by hand.

## Fences

- NO-SPEND, local/free tooling only. No model loads (nothing here
  needs the model gate; if a future variant adds a learned stage,
  gate v1.1 applies before first load, exit-code-only).
- Identity lock: a scan of a cast character is a *measurement* of her;
  keeper-portrait governance is untouched and the wrapped result is
  checked against the subject's ground truth where it exists.
- Primo heavy compute is one job at a time across programmes: check
  load, nice, pin GPUs by UUID, never kill another lane's work.
