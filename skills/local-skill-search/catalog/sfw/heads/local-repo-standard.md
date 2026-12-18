---
name: local-repo-standard
description: >-
  Apply the estate repo standard (adopted 2026-12-08): tiered
  per-repo file requirements — AGENTS.md and the Bloch .agents/ memory
  tree (base), server.json + .well-known/agent-card.json for MCP
  servers, the ACP agent/ tree kept separate, CITATION.cff as
  version home, and the derivation clause that keeps discovery
  metadata generated, never hand-rotted. Use when creating a repo,
  sweeping a repo for standard conformance, adding an agent card or
  server.json, seeding .agents/, or deciding whether an absence is drift
  or correct. Trigger keywords: repo standard, agent card,
  server.json, .well-known, .agents seed, bloch shape, tier, derivation
  clause, conformance sweep.
origin_lane: qompass
content_label: sfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Repo Standard — tiered conformance for estate repos

Source of record: `~/workspace/repo-standard-20261208/STANDARD.md`
(adopted by the Owner 2026-12-08). Census of record:
`~/workspace/repo-conventions-census-20261208/CENSUS.md`. This skill
is the operational summary; the STANDARD.md text governs on conflict.

## The tiers

- **Base (every repo):** `AGENTS.md` at root; `.agents/` memory tree
  (§ shapes); `CITATION.cff` where the repo versions independently.
- **MCP (repos shipping an MCP server):** base + `server.json` at
  root + `.well-known/agent-card.json`. `.well-known/mcp/server-card.json`
  (SEP-1649) is recommended, not required, in v1. `skills/` in Agent
  Skills format for skills the repo ships.
- **App:** cards only when the app exposes an MCP/A2A face.
- **Library/content:** base only.

Tier is a fact about the surface. A CLI is not MCP tier until it
grows an MCP face; an MCP **client** (sf-mcp) is not a server.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-repo-standard/SKILL.md (~1320 est. tokens)
