---
name: local-tiger-style-aseprite
description: "Drive Aseprite from the CLI and Lua in the Owner's Tiger Style: headless batch exports, sprite-sheet pipelines, and scripted pixel work with explicit contracts, isolated runs, named deterministic converters, version guards, static-only RE rules, and a documented LibreSprite divergence table. Use when working with .aseprite files, sprite sheets, frame exports, palettes, studied-game sprite assets, or the diver games/aseprite module. See references/TIGER_STYLE_ASEPRITE.md for the full guide and references/aseprite-cli.md and references/aseprite-scripting-api.md for the flag and API tables."
license: Apache-2.0
compatibility: >
  Requires Aseprite 1.3.18.6 (reference build, /usr/bin/aseprite) driven headless in batch mode (-b) from the CLI and Lua scripts; usable by any coding agent that can invoke the CLI and run Lua under the batch contract in this skill.
content_label: sfw
metadata:
    language: lua (Aseprite scripting)
    lsp: none catalogued for Aseprite Lua in this skill
    formatter: none catalogued
    dap: none catalogued
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Aseprite

> **Prerequisite:** `local-tiger-style-lua` (sibling skill at `../local-tiger-style-lua/SKILL.md`) — apply it
> first to every Lua script this skill produces or reviews, including Lua
> embedded in generated Aseprite scripts.

## Purpose

Automate Aseprite the way its docs describe it. Use the CLI for exports and
introspection and Lua scripts for pixel-level work, always in batch mode
for headless pipelines. Safety order, always: **Safety > Performance >
Developer Experience.**

Version basis: **Aseprite 1.3.18.6** (`aseprite 1.3.18.6-1`,
`/usr/bin/aseprite`, prints `1.3.18.6-dev`), scripting API level 41.
Every claim carries an evidence mark. **B** means binary `--help` capture
(2026-10-15, re-verified by run on 2026-11-02). **S** means static read of
an installed file (2026-11-02). **D** means official docs. **U** means
UNVERIFIED. Where a run on 2026-11-02 settled a claim, the text says
"run-verified 2026-11-02" (see `VERIFY-aseprite.md` in the
engine-tiger-guides workdir for the per-item record). The legend is
defined in `references/aseprite-cli.md`. The full reasoning is in
[references/TIGER_STYLE_ASEPRITE.md](references/TIGER_STYLE_ASEPRITE.md).
The verified tables are in `references/aseprite-cli.md` and
`references/aseprite-scripting-api.md`. This file is the operational core.
When it and the full guide disagree, the full guide wins.

Official sources (alphabetical):
- API changes (version guards): <https://aseprite.com/api/Changes>
- API index: <https://www.aseprite.org/api/>
- CLI: <https://www.aseprite.org/docs/cli/>
- LibreSprite releases: <https://github.com/LibreSprite/LibreSprite/releases/tag/v1.3>
- LibreSprite scripting API: <https://github.com/libresprite/libresprite/blob/v1.3/SCRIPTING.md> (v1.3 tag; the divergence table was re-verified against it on 2026-10-15)
- Scripting overview: <https://www.aseprite.org/docs/scripting/>


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-aseprite/SKILL.md (~5700 est. tokens)
- references/TIGER_STYLE_ASEPRITE.md — 38093 bytes
- references/aseprite-cli.md — 14239 bytes
- references/aseprite-scripting-api.md — 24575 bytes
- skill.yaml — 818 bytes
