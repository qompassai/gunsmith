---
name: local-blender-rigify
description: "Rig Blender characters in the Owner's Tiger Style. The production route is parametric: the D-654 builder (build_character.py) authors skeleton and weights by construction from a foundry spec, verified by the A10.1 rotation-from-rest battery and the A10.2 export census. Rigify is a named legacy/special-case route in this skill — meta-rig placement, the bone-roll gate, weight painting, IK/FK conventions — for characters the parametric route does not cover. Use when building or verifying a parametric fleet rig, running the A10 gates, diagnosing a weight-transfer failure, or rigging a special case with Rigify in Blender. Distilled in part from Noggi's beginner Rigify tutorial (YouTube KgAdfoa32IA), with the Blender manual as primary source where the two differ."
content_label: sfw
---


# Blender Character Rigging — parametric route primary, Rigify legacy

## Purpose

Produce character rigs that deform correctly, survive adversarial poses,
and export cleanly into the estate's hub format. Safety order, always:
**Safety > Performance > Developer Experience.** Two routes live in this
skill, in this order:

1. **The parametric route (production, primary).** The D-654 parametric
   builder (`build_character.py`) authors the skeleton, skin weights and
   morph panel from the character's foundry spec in one pass — the rig
   is carried by construction, there is no skeleton fit and no weight
   transfer, and the A10 gates (§Production verification surface) are the
   verification surface. This is how the fleet is built
   (`~/workspace/fleet-buildout-20261201/RIGS-BATCH1-RECORD.md`,
   `RIGS-BATCH2-RECORD.md`; ledger L-159).
2. **The Rigify route (legacy / special-case).** Place a meta-rig,
   generate the control rig, customize, weight-paint, gate — the full
   craft in §§1–8 below. It is retained for characters and jobs the
   parametric route does not cover (one-off control-rig authoring,
   non-spec characters, the Source annex's export discipline). It is
   **not** the production doctrine for fleet characters any more; do
   not start a fleet rig here.

Anything this file states about Blender behavior that matters to a
gate gets verified on primo's actual Blender before it is relied on (see
Determinism and version rules).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-blender-rigify/SKILL.md (~8887 est. tokens)
