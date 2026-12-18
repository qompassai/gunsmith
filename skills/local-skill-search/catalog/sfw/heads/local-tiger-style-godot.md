---
name: local-tiger-style-godot
description: "Drive Godot from the CLI and GDScript in the Owner's Tiger Style: headless imports, exports and tool scripts with explicit contracts, exact exit-code discipline (runtime errors can hang, not fail), named deterministic converters, blend-shape/skeleton discipline measured against FACIAL-RIGGING.md, static-only RE rules for studied Godot games, and version guards. Use when working with Godot projects, project.godot, .tscn/.tres files, GDScript tool scripts, .pck packs, studied-game Godot assets, or the diver Godot LSP/DAP wiring. See references/TIGER_STYLE_GODOT.md for the full guide and references/godot-cli.md and references/godot-gdscript-api.md for the flag and API tables."
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 1
    maturity: provisional
license: Apache-2.0
compatibility: >
  Requires Godot 4 (reference build 4.7.2) driven headless from the CLI and GDScript tool scripts; usable by any coding agent that can invoke the godot binary and honour the exit-code discipline in this skill.
allowed-tools: Read Edit Bash
---


# Tiger Style Godot

> **Prerequisite:** `local-tiger-style-gdscript` (sibling skill at
> `../local-tiger-style-gdscript/SKILL.md`) — apply it first to every
> GDScript file this skill produces or reviews, including tool
> scripts. This skill governs the engine around the language: CLI,
> projects, converters, and verification.

## Purpose

Automate Godot the way its command line actually behaves on the
installed build. Use flags for imports, checks, and packs; use
headless GDScript tool scripts for everything structural; never
drive the editor by clicking. Safety order, always: **Safety >
Performance > Developer Experience.**

Version basis: **Godot 4.7.2.stable** (Arch package `godot 4.7.2-2`,
`/usr/bin/godot`). Every claim carries an evidence mark. **B** means
present in the `--help` capture of 2026-11-02 (129 lines, 95 unique
long flags). **R** means run-verified on 2026-11-02 by a bounded
headless probe on a scratch project. **S** means static read of an
installed or generated file (2026-11-02). **D** means official docs
or a staged estate source. **U** means UNVERIFIED. The legend is
defined in `references/godot-cli.md`. The full reasoning is in
[references/TIGER_STYLE_GODOT.md](references/TIGER_STYLE_GODOT.md).
The verified tables are in `references/godot-cli.md` and
`references/godot-gdscript-api.md`. This file is the operational
core. When it and the full guide disagree, the full guide wins.

Official sources (alphabetical):
- Class reference: <https://docs.godotengine.org/en/stable/classes/>
- Command-line reference: <https://docs.godotengine.org/en/stable/tutorials/editor/command_line_reference.html>
- Exporting: <https://docs.godotengine.org/en/stable/tutorials/export/exporting_projects.html>
- GDScript reference: <https://docs.godotengine.org/en/stable/tutorials/scripting/gdscript/gdscript_basics.html>


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-godot/SKILL.md (~3508 est. tokens)
- references/TIGER_STYLE_GODOT.md — 46431 bytes
- references/godot-cli.md — 21059 bytes
- references/godot-gdscript-api.md — 17121 bytes
- skill.yaml — 899 bytes
