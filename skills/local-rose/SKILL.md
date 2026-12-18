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
metadata:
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

## Deployment truth (do not conflate with the install)

The deployed `rose-serve` systemd unit does **not** run
the /opt binary: it runs the mirror-tree build
(sha256 `7db6deab…`, built with vcs.modified=true).
Switching the unit to /opt is readiness row 22, still
open at census time. Deployment posture from the
2026-12-08 auth-pattern audit: loopback-only bind, and
no API token configured — the bind is the mitigation of
record. The Neovim-side client surface is a different
skill (`local-rose-nvim`); this skill is the server's
install record.
