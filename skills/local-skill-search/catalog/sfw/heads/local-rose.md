---
name: local-rose
description: >-
  Operate rose, the estate's agent runtime server, from its /opt
  install: the serve/ask/route/chat subcommands, the deployed
  rose-serve unit's actual binary (the mirror-tree build, NOT the
  /opt binary — the switchover is readiness row 22, still open),
  and the deployment posture of record (loopback-only bind, no
  API token). Use when a lane needs rose's installed surface, its
  version state, or the truth about which build is deployed.
  Trigger keywords: rose, rose-serve, /opt/rose, row 22,
  loopback, runtime server.
origin_lane: qompassai
content_label: sfw
---


# Rose — agent runtime server (install of record)

## Install of record (/opt) — 2026-12-08

- Binary: `/opt/rose/bin/rose` (sha256 `96cc5ab1…`), a
  Go build from the clean tree at `f59e824e` (the mirror
  main has since merged forward; the /opt binary is the
  `f59e824e` build).
- **Version gap:** the binary reports **0.0.0** — the
  build carries no version stamp. There is no server.json;
  the card at `/opt/rose/specs/agent-card.json` uses the
  CLI binding and omits a registry name by design.
- Subcommands: `serve`, `ask`, `route`, `chat`, `init`,
  `version`, `help`. No config artefacts by design: the
  live `~/.rose` tree is runtime state, not estate
  configuration; `/opt/rose/config/` stands empty.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-rose/SKILL.md (~471 est. tokens)
