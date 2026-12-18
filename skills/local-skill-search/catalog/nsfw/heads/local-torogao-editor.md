---
name: local-torogao-editor
description: >-
  Operate the Torogao editor app itself as a user: the 12 Persona
  areas (Playroom, Creator, Scenes, Effects, Audio, Writer, Video,
  Tracking, Toolbox, Convert, Tutorials, Settings), Persona stage
  vs Nerd mode, rig/scene/playroom workflows, and the editor
  command skeleton. Use when opening, driving, touring, or
  teaching Torogao the application, when a lane must use the
  editor UI rather than author animation through code, or when
  checking what an area does. Distinct from
  local-animate-a-character (which owns animation construction
  routes and gates) and local-torogao-cli (the CLI/MCP surface).
  Trigger keywords: torogao editor, Persona stage, Nerd mode,
  Playroom, Creator area, torogao-app, area previews,
  --persona-audit.
origin_lane: ntranch
content_label: nsfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Torogao Editor — operating the app

Torogao (repo `NTRanch/torogao`, version of record **0.5.3**) is
Nice Thoughts Ranch's character-animation editor: 2D puppet rigs,
governed expressions, scenes, and a playroom. Began as a fork of
Inochi Creator / inochi2d (D, BSD-2-Clause), ported to **100%
Rust** (phases A–F gate-passed); the D build is the frozen
reference. The app crate is `crates/torogao-app`.

## Two presentations, one skeleton

- **Persona stage (default)** — whole-UI stage: rail, title, host
  strip, command stage. Model in `torogao-app/src/persona.rs`.
- **Nerd mode** — traditional panel UI, user toggle, default OFF.

Both drive the **same commands, state, and records**; every
registry capability reachable in Nerd mode must be reachable in
Persona (parity is a gate, checked headlessly with
`--persona-audit`, which prints the Persona model's twelve
readability-rule checks). Per the estate editor command-stack
standard, mutations flow through named commands — never invent a
direct-mutation path the app does not expose.

Audio silence is structural here: the Persona build plays no
audio; confirmation is motion + proportion + palette, and
refusals read as typed, visible refusals.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-torogao-editor/SKILL.md (~1283 est. tokens)
