---
name: local-face-state-measurement
description: >-
  Measure and gate generated character faces deterministically:
  the face-state metric set (lid aperture per eye, iris centroid
  fx/fy, crossing displacement, heart-pupil mass/solidity,
  pupil-visibility grade, mouth and fluid census), the grid-read
  manual method with automated-segmentation warning, the
  display-size small-read gate (wink test, pupil findability,
  set differentiation), the candidate selection protocol
  (measure all, reject by spec, name runner-up and swap
  condition), and the failure-mode diagnosis table mapping wrong
  reads to channel cause and recipe fix. The 3D method of
  record: panelbar / key-travel on the 56-key Fac_ panel.
  Companion to local-nsfw-face-states, which owns the state
  specs. Use when selecting keepers from a generation series,
  reviewing face candidates, or diagnosing why a face reads
  wrong. Trigger keywords: face measurement, aperture, iris
  centroid, heart mass, small read, 480px, wink test, candidate
  selection, face gate, panelbar, key travel, Fac_ panel, 3D
  face measurement.
content_label: sfw
---


# Face-State Measurement — the deterministic gate for generated faces

Terminology: platform terms (shape keys in Blender, blend shapes in
Unity, morph targets in glTF) follow the estate register at
`~/workspace/engine-terminology-20261103/TERMINOLOGY.md` (D-655).

Built 2026-10-26 from the Torogao rounds v5–v10. The Owner's eye
is the final gate; this skill exists so that what reaches his
eye has already passed every check that numbers can pass — and
so that when his read disagrees with the numbers (it happened
at v9 on both faces), the disagreement is diagnosable instead
of mysterious.

## 1. The metric set

Per face, per eye, at native resolution:

- **Aperture** — visible eye-opening height ÷ eye width.
- **Iris centroid (fx, fy)** — pupil/heart centroid as fractions
  of the eye box; fy low = iris high. Anchor: un-rolled fy
  ≈ 0.62–0.65.
- **Visible iris height** — px of iris visible below the upper
  lid (the half-visible peak reads ~half the full iris height).
- **Crossing displacement** — centroid offset toward the nose
  vs the character's un-crossed anchor, px.
- **Heart mass + solidity** — solid heart-pupil area px, and
  class: SOLID (filled mass) / OUTLINE (thin ring) / GHOST
  (pale, dissolved). Solidity class outranks area.
- **Pupil-visibility grade** — at the intended display size:
  FINDABLE (identifiable in < 1 s) / PRESENT (on inspection) /
  LOST.
- **Mouth** — class (closed / gasp / wide / slack / tongue /
  smirk) + openness grade.
- **Fluid census** — tears (none / film / streams), drool
  (none / strand / pool), saliva, sweat: present-or-absent,
  never assumed from the prompt.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-face-state-measurement/SKILL.md (~2799 est. tokens)
