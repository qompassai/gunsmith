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
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: qompass
  content_label: sfw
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

## `.agents/` — Bloch's tree, two shapes

`.agents/` is Bloch lane-law memory. It is **not** ACP — ACP is the
separate `agent/` tree (design/specs/milestones/tasks/patterns,
`progress.yaml` authoritative), present only where adopted (Diver).

**Cutover note (2026-12-11):** `.agents/` is the standard home as of
the atomic .agents cutover (programme record:
`~/workspace/agents-cutover-20261211/RECORD.md`). The tree previously
lived at `.ai/` — same shape, new root. During the dual-read window
Bloch reads `.agents/` preferred and falls back to legacy `.ai/`;
writes and `init` go only to `.agents/`. A `.ai/` tree in a repo is
pre-cutover history / legacy-pending-sweep, not the standard shape,
and historical records citing `.ai/` paths stay as written.

**Seed shape** (default; repos not under active agent development):

```
.agents/memory/{INDEX.md, current.md, decisions.md, patterns.md, inbox/.gitkeep, archive/.gitkeep}
```

INDEX.md is the memory contract: read INDEX + current.md at session
start; agents file durable discoveries in `inbox/`; curated files
are edited only on promotion. A stale seed tree is **correct by
design** — never fabricate activity in one, never "refresh" one.

**Bloch (live) shape** (repos under active agent development):

```
.agents/lane, .agents/roadmap.md (bloch:roadmap schema comment),
.agents/memory/attempts.jsonl, .agents/memory/{INDEX,current,decisions,patterns}.md,
.agents/memory/{inbox,evidence,archive}/
```

Written by Bloch and real work only. Seeding the live shape means
creating the empty skeleton marked as seeded — never invented lane
state, attempts, or roadmap tasks. `.agents/` freshness is Bloch's
census concern, never a release gate.

## Discovery metadata — derived, never hand-maintained

`.well-known/agent-card.json` (D-1606/D-1607 profile) and
`server.json` are **derived artefacts**: generated from the server's
real surface (live `tools/list`, package metadata) at release time.

- The card is an MCP capability/discovery manifest in A2A-shaped
  JSON. Its own text says so; it is not an A2A endpoint declaration.
  A2A content is added only where the repo actually speaks A2A.
- The card's `https://qompass.ai/extensions/mcp-interface/v1`
  extension params carry the invocation facts (command, args,
  transport stdio, protocolEra `2026-07-28`, registryName) a client
  config generator needs to wire the server from the card alone.
- Registry names: qompassai → `ai.qompass/<name>`; NTRanch →
  `io.github.NTRanch/<name>`. `server.json` lives at repo root
  (mesmer's `.well-known/server.json` is a one-off, not a pattern).
- **Release gate:** a surface-changing release fails if the
  committed card/manifest disagrees with the release build's live
  `tools/list` / version. Ungateable cards are stamped
  `"pending": true` with a reason and named in the release record.
- **Provenance stamp** inside the file: `generatedFrom:
  {sourceCommit, date, generator}` — in the card's extension params;
  in `server.json` under the publisher-provided `_meta`.

## Running a conformance pass

1. Census the repo's current tree against its tier (presence +
   shape, from the default branch — mirror checkouts sit on lane
   branches; verify against `origin/<default>` or live GitHub).
2. Add only what the tier requires and the repo lacks. Additive
   metadata only: `AGENTS.md`, `.agents/`, `.well-known/`,
   `server.json`, `CITATION.cff`, `skills/`.
3. Land on `pax/repo-standard-<date>` from the default branch; no
   main merges. Dirty or lane-checked-out mirror → separate
   worktree, or skip-and-name. Never disturb lane state.
4. Itemize per repo in the pass report with push read-back
   (`ls-remote` == pushed commit). A flag stop is skip-and-name
   with its call_id; the pass continues.

## Correct absences (do not "fix")

Non-MCP repos without cards/server.json; CLIs without an MCP face;
repos without `agent/` that haven't adopted ACP; unversioned repos
without CITATION.cff; old seed `.agents/` trees; MCP clients lacking
server artefacts.
