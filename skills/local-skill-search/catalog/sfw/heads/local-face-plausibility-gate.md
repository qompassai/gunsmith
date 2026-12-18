---
name: local-face-plausibility-gate
description: >-
  Gate animated or rigged faces on anatomical possibility: a vision evaluator
  answers a five-item checklist — singularity, layer order, positional
  possibility, state possibility, temporal consistency — on crops taken from
  the FINAL encoded artifact at viewing size and at ≥6x, including expression
  extremes and mid-transition frames. Catches the failures the Owner's eye
  catches instantly: eyelids floating above the eyes, ghost pupils —
  configurations no real lid/iris/sclera arrangement can produce. One
  impossibility fails the artifact outright, regardless of other scores.
  Complements local-face-state-measurement (where things are), the D-216
  face-legibility gate, and the D-221 expected-vs-seen doctrine. Use before
  delivering any animated, rigged, or composited face — avatar rigs, idle
  strips, img2video output. Trigger keywords: plausibility, impossible eyes,
  superimposed, ghost eye, doubled pupil, lid above the eye, detached lid,
  face gate, pre-delivery.
content_label: sfw
---


# Face Plausibility Gate — could this face exist at all?

Terminology: platform terms (shape keys in Blender, blend shapes in
Unity, morph targets in glTF) follow the estate register at
`~/workspace/engine-terminology-20261103/TERMINOLOGY.md` (D-655).

Authored 2026-11-02, the day Prima avatar rig v2 passed the
face-legibility eval 9/9 and the Owner rejected it on sight:
take 1 had the eyelids *above* the eyes, and takes 2–3 still
carried blurry superimposed eyes. Every existing gate had done
its job — the numbers were in band, the paint was legible —
and none of them asked the question the Owner's eye asks
first: **could a real face be arranged like this?**

## Division of labour

Three face gates, three different questions. Run all that
apply; none substitutes for another.

- **Measurement** (`local-face-state-measurement`, specs in
  `local-nsfw-face-states`) — *where things are*: aperture,
  iris centroid, heart mass, against the state's bands.
- **Legibility** (D-216 gate; harness and RUBRIC.md in
  `~/workspace/ondine-smooth-20261027/legibility/`) — *whether
  the paint survives*: smear, feature drag, featureless blur,
  containment of the painted face under motion.
- **Plausibility** (this skill) — *whether the configuration
  could exist at all*: feature counts, layer order, anatomical
  position, state mechanics, frame-to-frame identity.

All three run inside the **D-221 doctrine**: a written
statement of what should be seen, crops from the final
delivered artifact at the size a person actually views, a
vision evaluator comparing seen vs should under a written
rubric with per-item PASS/FAIL in the gate report. Numeric
proxies are supporting evidence only and never carry the
verdict.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-face-plausibility-gate/SKILL.md (~4919 est. tokens)
