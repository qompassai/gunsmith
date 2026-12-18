---
name: local-animate-a-character
description: >-
  Take a character from "animate this" to a gated, shippable result: route
  selection across code-authored motion clips (torogao-motion-clip/2), the
  model workflow (canonical-base rig, Blender bench, A10.1 bend battery,
  A10.2 export census), the sprite/2D route, and hybrids; the
  reference-frame intake pattern (provenance, never shipped pixels);
  per-route procedures with their gates (identity lock Step 0, D-1397
  determinism, Rule 10 expression proof, verdict-pack discipline); and the
  estate failure-mode catalogue. Trigger when the Owner asks to animate a
  character, build a clip, pose a rig, make an idle loop, or add motion to
  any estate character in any medium.
content_label: sfw
---

# Animate a Character

The umbrella skill for giving any estate character motion that
ships. It owns route selection, the gate stack every route
passes, the reference-frame intake pattern, and the failure-mode
catalogue. It does not re-teach the crafts: the grammar family
skills own cadence and construction grammars, `local-sprite-acting`
owns 2D performance, `local-blender-rigify` owns rigging. This
skill decides which of them applies, in what order, and what
proof the result must carry.

Plain-English version: animation here is authored, never
generated into the shipped artefact. A hand (human, or an agent
through a bench) writes poses and curves into a frozen, hashed
spec; the compiler and renderer turn the spec into motion; the
gates judge the exported artefact, not the editor view.

The design of record is the Torogao hand-animation programme:
`~/workspace/torogao-hand-animation-20261126/` (DESIGN.md,
PLAN.md, STANDARDS.md, TOOLING.md). The programme goal it serves
is `~/workspace/goals/solve-the-cross-medium-animation-pipeline/`
— one pipeline across 2D rig, sprites, pixel art, 3D skeletal,
cel and composite, at Laplace3D parity or better (D-196).

## Doctrine — the non-negotiables

- **Shipped animation is code (D-1397).** A frozen, hashed scene
  spec or motion clip goes through the timeline compiler to
  rig/curve data, rendered by torogao/lumen. Diffusion image-to-
  video is reference only and never ships. The Kama bake-off
  closed this question: every generative route failed contact,
  identity, or loop closure; hand-authored pose sequences were
  exact and loop-closed because they ARE spec data.

- **Identity lock is Step 0 (D-1410).** No animation work on a
  character whose identity is not locked against canonical
  references (silhouette, palette, face/body proportions).
  Thumbnail recognizability is ruled by the Owner's eye.
  **Keeper-portrait precedence (Owner ruling, 2026-12-01):**
  for characteristics in body/animation specs of record, the
  keeper portrait governs over pin measurements — pins are
  artefact evidence; conflicts are reported and the portrait
  governs the canon entry. This includes cross-keeper rulings
  (e.g. Alma's hair is governed by the D-064 keeper, not the
  cow-maid keeper). Record:
  `~/workspace/keeper-portrait-canon-20261201/RECORD.md`.

- **Parts are the animation vocabulary.** A character animates
  as separable pieces assembled into a whole — mesh parts on a
  skeleton (3D), drawn parts under deformers (Live2D-class),
  sprite parts on a rig (2D/2.5D), part sheets on a grid (pixel
  art). Route selection therefore starts from a **part
  inventory**: each part named, with its pivot or seam, its
  draw order, its palette/material anchors, and the proportion
  reference it answers to. A hand-off (from extraction or from
  art production) that lacks a load-bearing field — geometry,
  draw order, and deformer data are the standing Live2D gaps
  (fathom G3) — names the field as a gap at intake; the lane
  does not silently fall back to treating the figure as one
  flat sprite, because piece granularity at build time is the
  motion vocabulary forever.

- **Time is integer frames** at a declared rational rate. Float
  time never enters a stored artefact. Loop closure is an
  integer comparison; ones/twos/threes is key cadence in the
  data, not a data type.

- **The freeze resolves everything.** Automatic tangents and
  easing presets are edit-time conveniences; at freeze they are
  replaced by explicit Hermite tangents (presets baked to keys
  plus tangents at a stated density and tolerance, with the
  preset name recorded as provenance). The frozen document is
  canonicalised and SHA-256 hashed; editing makes a new
  revision, never a mutation.

- **Verdicts live on the exported artefact.** A scene-only or
  editor-only pass satisfies nothing (A10.2). Frames shown to
  the Owner are captioned by class — fixture, construction,
  finished — and quality language attaches only to finished
  frames (Rule 9).

- **Expression is whole body, proven by mechanism (Rule 10).**
  An expression claim passes only from judged-size stills with
  the moving mechanism named from the spec: which joints and
  Fac_ channels move, cited from the clip's channel list, never
  inferred from a render and never from a morph's name.

- **Every conversion carries a loss report.** Exporters and
  converters state per channel what converted exactly, what was
  baked, approximated, or dropped. A loss found in the artefact
  but absent from its report fails the gate.

- **Terms follow the estate register (D-655)** at
  `~/workspace/engine-terminology-20261103/TERMINOLOGY.md`:
  estate-neutral text in glTF terms (animation, skin, joints,
  morph targets); platform sentences in the platform's own
  words.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-animate-a-character/SKILL.md (~7172 est. tokens)
- references/autorig.md — 4075 bytes
- references/failure-modes.md — 8291 bytes
- references/routes.md — 34064 bytes
- skill.yaml — 880 bytes
