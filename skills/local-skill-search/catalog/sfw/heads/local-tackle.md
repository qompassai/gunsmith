---
name: local-tackle
description: >-
  Operate tackle, the live game-editor broker MCP: a running
  Unity editor connects to tackle's local bridge
  (ws://127.0.0.1:9770/editor) and tackle exposes its scene and
  objects over stdio — U1 read core, U2 write core. Use when an
  agent needs to inspect or modify a live Unity scene through
  the broker instead of batchmode, or when checking tackle's
  standardization state. Trigger keywords: tackle, live editor
  broker, U1 read core, U2 write core, editor bridge, 9770.
origin_lane: qompass
content_label: sfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Tackle — live game-editor broker (Unity first)

Source of record: primo `~/.GH/Qompass/tackle` (main
`8906267f`, version **0.3.2**, verified 2026-12-02). Census:
SERVERS.md §tackle — **stale**: it records tackle as
pre-standardization, code never landed, seed-only GitHub repo
@ `5681f5f`. The live tree contradicts that (landed 0.3.2
tree, U1+U2 in the README/server.json description). Trust
the tree; flag the census entry for correction, never edit
the census mid-run to match (contract-testing discipline).

## Shape

- The editor-side package connects **to** tackle's local
  bridge (`ws://127.0.0.1:9770/editor`); tackle serves MCP
  over stdio to agents. If no editor is connected, scene
  tools have nothing to broker — check bridge state before
  diagnosing a tool failure.
- U1 = read core (scene/object inspection; 33/33 tests and a
  live Unity smoke at the U1 record, 2026-10-24). U2 = write
  core. Write-class calls mutate a **live editor session** —
  the scene the human may also be looking at. Name the
  target scene before any write, and treat unsaved editor
  state as the user's work (git-wip-guard posture applies
  to the project tree).
- Binary name: `tackle`. Registry identity:
  `ai.qompass/tackle`, crate `tackle-mcp`.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tackle/SKILL.md (~710 est. tokens)
