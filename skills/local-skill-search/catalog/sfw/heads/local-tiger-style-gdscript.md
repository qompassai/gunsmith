---
name: local-tiger-style-gdscript
description: >
  Write or review GDScript code in the Owner's Tiger Style: safety-first GDScript
  standard with explicit contracts, bounded work, and disciplined ownership.
  Use when writing, regenerating, refactoring, reviewing, or debugging
  GDScript - especially gameplay logic, tools, and data code in Godot 4
  projects that must behave identically in the editor and in exported builds.
  Toolchain pairing: the Godot editor's built-in language server for LSP (TCP,
  port from GDScript_Port, default 6005), gdformat for formatting and gdlint
  for linting (both from the godot-gdscript-toolkit; neither is installed on
  the reference machine, so format/lint gates there are honestly absent), and
  the Godot editor's built-in DAP server (default port 6006) for debugging.
  Covers static-typing discipline, assert-is-debug-only validation, bounded
  frame work and loops, signal and scene-tree ownership, and half-adversarial
  test splits. Trigger keywords: GDScript, Godot 4, class_name, signals,
  _process, typed arrays, gdformat, queue_free.
license: Apache-2.0
compatibility: >
  Requires Godot 4 (reference build 4.7.2) with its editor language server for LSP and DAP support; gdformat/gdlint from the godot-gdscript-toolkit are the catalogued formatter and linter where installed. Built for Neovim with the Owner's diver config (lsp/gdscript_ls.lua, formatters/gdformat.lua, linters/gdlint.lua, lua/dap/godot.lua); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    evidence:
        strength: independent
        supporting-families: 2
        maturity: corroborated
    language: gdscript
    lsp: gdscript
    formatter: gdformat
    dap: godot
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style GDScript

## Purpose

Apply the Owner's Tiger Style standard to GDScript. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_GDSCRIPT.md](references/TIGER_STYLE_GDSCRIPT.md);
this file is the operational core. When the two disagree, the full
guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-gdscript/SKILL.md (~1898 est. tokens)
- references/TIGER_STYLE_GDSCRIPT.md — 41165 bytes
- skill.yaml — 1315 bytes
