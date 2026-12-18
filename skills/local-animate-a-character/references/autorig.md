# Autorig — getting a foreign mesh onto the canonical hierarchy

Route B assumes a batteried canonical rig exists. This reference
owns how a mesh that did **not** come from the template — a lumen
output, a new cast member, a studied-game-derived mesh — acquires
one. Survey and spike of record: `~/workspace/autorig-20261127/`
(SURVEY.md, SPIKE.md, 2026-11-27). Read them before re-litigating
the route choice.

## The decomposition

The canonical hierarchy is 162 joints: the 65-bone `mixamorig:`
core plus estate layers (hair, cloth, twist). Autorig's job is
**only the core, fitted**. The layers are existing estate process
and are added after the core passes its battery. Template-derived
characters never come here — derivation carries the rig.

## The adopted route — canonical-fit (clean-room, estate-built)

A deterministic tool, built in rungs F0–F3 (scope in SPIKE.md):

1. **Landmarks** from cross-section profiles of the actual mesh
   (neck from the width minimum, crotch from the two-cluster split,
   limb joints from cluster centroids). Every joint is recorded
   measured or assumed; an unmeasurable mesh is a typed refusal,
   never a silent bad rig.
2. **Armature emission** with canonical names, hierarchy, and rest
   conventions — the same core the pose library and the bend
   battery already speak.
3. **First-pass weights** that cannot leak by construction:
   geodesic-aware assignment plus region masks (arm bones never
   own torso-front weight — the A10.1 named failure made
   impossible structurally, not tuned away), sharpened until the
   battery's under-rotation is ≤2°.
4. **The A10.1 battery runs as the tool's own gate.** A fitted rig
   that fails the battery is a starting rig, labelled as such;
   it does not advance to an animation verdict.

Spike evidence (Kaisa, unrigged, 110,594 verts): end-to-end 32 s
on a loaded primo; battery FAIL on v0 weights (achieved angles
−4.6°…−8.8° under target; arm→belly leak 2.65%) — the failure that
defines rung F1's work, measured instead of asserted.

## The probe candidate — Make-It-Animatable (not adopted)

MIA (MIT, CVPR 2025) predicts joints + weights for the fixed
Mixamo skeleton — the canonical core's own topology — in <1 s.
It is the quality-ceiling candidate and is **not adopted**: per
D-1461 it earns adoption only through a behavioural probe (its
own venv — the pinned torch/bpy stack must not touch the Blender
5.3 bench; same mesh, same battery, plus one true ~6.7-head mesh;
its numbers against canonical-fit's decide). Provenance note of
record: MIA is trained on Mixamo's library; the estate uses
released weights only and does not train on Mixamo content.
UniRig and SkinTokens are behind it in the probe queue (free-form
topologies need a retarget the canonical core makes unnecessary;
UniRig's skinning and VRoid checkpoints were unreleased at survey
time — re-check before probing either).

## Rejected routes (do not re-propose without new evidence)

- **Mixamo the service** — online-only, unautomatable, no raw-file
  redistribution, ML-training prohibition. Its *topology* is the
  canonical core; the service is not a pipeline.
- **AccuRIG** — Windows GUI, login-gated, commercial licence for
  the free app unverified, strips morph targets.
- **Rigify as autorig** — it generates control rigs over a
  hand-fitted metarig and does not skin; the bottleneck is fitting
  + skinning. Its control-rig role is unchanged.
- **Blender bone heat on raw generated meshes** — measured total
  failure (0 / 110,594 verts weighted) on a real estate mesh. Heat
  weights are admissible only after a mesh-cleaning stage
  guarantees a single clean shell, and any route using them must
  verify coverage — Blender warns, it does not raise.

## What stays hand work

Weight polish after the battery, face channels, and the estate
layers. That residue — not skeleton creation — is what hand-rigging
craft codifies. A character is "rigged" for Route B when the
*fitted export* passes A10.1 + A10.2, never when a tool exits 0.
