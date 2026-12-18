---
name: local-kotama-style
description: >-
  Produce artwork of the estate's own cast in the Kotama-style register —
  a codified stage of the character-art pipeline that re-renders an
  identity-locked character in a measured style grammar (palette, line,
  cel/shading structure, lighting, composition, proportions) without ever
  touching identity. Clean-room: style grammar only, never the source
  artist's characters, assets, or compositions. Driven by a per-character
  job file (prompts-as-data) that a driver executes mechanically or a
  human runs by hand. Trigger when the Owner asks for cast artwork "in the
  Kotama style", a Kotama-register portrait / full-body / expression
  piece, or to enrol / extend the Kotama-style pipeline.
origin_lane: kotama-style-pipeline-20261201
content_label: nsfw
---


# Kotama-Style Register — style grammar over identity lock

NTRanch lane (origin_lane: kotama-style-pipeline-20261201,
content_label: nsfw). Commissioned by the Owner 2026-12-01 20:55 PT:
the Kotama art style becomes a first-class, repeatable stage of the
torogao character pipeline.

Plain-English version: pick one of OUR characters — her approved
keeper portrait decides who she is, and that never changes — then
render her in a different drawing register: the palette discipline,
line weight, cel-shading structure, lighting habits, composition
habits, and proportion system measured from the Kotama-style census.
The style changes how she is drawn, never who she is. Every piece is
driven by one job file, gated against a written SHOULD-be-seen
statement, and recorded in a keeper chain.

## Where this stage sits

This skill is the **"Kotama-style register" stage** of the character
pipeline owned by `local-character-art-production`. It sits beside
that pipeline's existing artwork routes (portraits, face sets,
whole-body expression portraits, chibi sheets, idle strips, and the
`local-manga-pages` route) and consumes the same upstream artefacts:

- **Stage 0/1 outputs are prerequisites, not inputs to redo.** The
  character's canonical governance and her anchor/keeper portrait
  come from `local-character-art-production` Stages 0–1. This stage
  never re-litigates identity; if the keeper is contested or absent,
  stop and route back to Stage 0 (the no-keeper path there governs:
  no keeper admitted → no Kotama-register piece for that character).
- **Mechanics are inherited, not reinvented.** Iteration discipline
  is `local-art-direction-loop` (style authority, snapshot chaining,
  one focused change per edit, keeper chain). Measurement and verdict
  discipline is the estate visual-evaluation doctrine (see Gates).
  Media conformance, where a piece ships as audio/video, is
  `local-media-qa-gate`.
- **Downstream is unchanged.** A Kotama-register keeper is an artwork
  artefact in the program staging record; deployment into a game repo
  remains its own authorized step (character-art-production Stage 6).
  A Kotama-register piece is NEVER an identity source: it does not
  feed foundry specs, rigs, or keeper governance. Identity flows
  keeper → register piece, never back.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-kotama-style/SKILL.md (~4742 est. tokens)
- references/job-file-schema.md — 3404 bytes
- references/kotama-job-template.json — 2317 bytes
- references/style-spec-template.json — 2967 bytes
