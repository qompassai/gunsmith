---
name: local-meister
description: >-
  Work on Meister, the Qompass lane's SFW game-maker MCP server
  (ai.qompass/meister): project spine above lumen — scaffold, canon,
  authored content, media handoff, playtest and release handoff for SFW
  titles as structured game data with provenance, behind a decide()-class
  gate on canonical writes. Use when editing meister code, docs or tests,
  adding or changing a meister tool, checking its bundled canon-core
  parity, syncing its version surfaces (Cargo.toml / server.json /
  agent-card), or deciding whether a capability belongs in meister,
  lumen, phlow or slipway. Trigger keywords: meister, ai.qompass/meister,
  SFW game maker, project spine, canon gate, meister-console.
origin_lane: qompassai
content_label: sfw
---


# Meister — the SFW game-maker MCP

Meister is the project spine above lumen: one maker surface for
building SFW games end to end (teaching games, the puzzle line,
narrative games, future Qompass titles). It is an authoring and
project-state server — **not** a runtime/orchestration replacement
for phlow, **not** a media engine (that is lumen), **not** a
publishing surface (that is slipway). Repo: `qompassai/meister`,
primo mirror `~/.GH/Qompass/meister`. Rust on rmcp, MCP modern era
only (2026-07-28), fleet rmcp pin `=3.8.0`.

## Lane law (Bloch, absolute)

- Meister is the SFW counterpart to the NTRanch lane's maker MCP.
  The pair share a spine and a shape and **nothing else crosses**:
  no content, no records, no canon data.
- Meister skills and records carry SFW mechanism only. Canon *data*
  is lane-local by ruling; the bundled `canon/demo-canon.json` is a
  synthetic fixture (single fixture entry), never a fleet record.
- Canonical writes pass a decide()-class gate before they land;
  a refused write leaves state byte-identical.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-meister/SKILL.md (~1383 est. tokens)
