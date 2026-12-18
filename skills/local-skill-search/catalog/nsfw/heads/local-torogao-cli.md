---
name: local-torogao-cli
description: >-
  Drive Torogao through its CLI, MCP and A2A surface: the torogao
  binary (crates/torogao-cli, server.json registry listing
  io.github.NTRanch/torogao), the decide-apply-op-log manifest
  verbs (49 rig verbs, 27 game verbs), torogao-format and
  torogao-canon-gap work, torogao-edit-broker, render3d rung
  gates, the mobile Slint/GPUI bake-off, and release version
  sync. Use when calling torogao as a tool/server, scripting it,
  checking its tool census, migrating formats, running render3d
  gates, or cutting a Torogao release. Distinct from
  local-torogao-editor (the GUI app) and
  local-animate-a-character (animation construction).
  Trigger keywords: torogao cli, torogao mcp, server.json,
  torogao-cli, edit-broker, canon-gap, render3d rung,
  mobile bake-off, torogao release sync.
origin_lane: ntranch
content_label: nsfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Torogao CLI — the tool/server surface

The `torogao` binary package is `crates/torogao-cli` (crates.io
name `torogao`). Run with no arguments it prints the tool
surface; in `mcp` mode it serves MCP. Registry listing:
`server.json` — name `io.github.NTRanch/torogao`, description
"registry, MCP/A2A servers, scenes, writer, tutorials, toolbox,
and conversion". Source modules in `crates/torogao-cli/src/`
(`mcp.rs`, `mcp_server.rs`, `a2a.rs`, `registry.rs`, `scenes.rs`,
`writer.rs`, `tutorials.rs`, `tracking.rs`, `video.rs`, …) — read
the module, never guess a verb.

**Census discipline:** the consolidation probe of record found
**57 tools, 0 malformed** for the 0.5.3 build. Re-probe the
installed binary (`/opt/torogao/bin/torogao`) before citing a count;
a count from memory is not evidence.

## Manifest verbs: decide → apply → op-log

Authoring mutations (`torogao-author`) flow through one pipeline:
`decide()` returns a verdict, `apply` runs only on
`Verdict::Apply`, and every applied op lands in the op-log. There
is no direct-mutation route.

- **Rig verbs: 49 accounted** — 41 implemented, 8 descoped by
  recorded ruling with each capability's home named (CHANGELOG
  0.5.0, G-10).
- **Game verbs: 27 implemented** — the Amendment's 22 plus Phase 2
  additions (G-01/G-02), same pipeline, with expression evaluator,
  interpreter, and game save schemas.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-torogao-cli/SKILL.md (~1657 est. tokens)
