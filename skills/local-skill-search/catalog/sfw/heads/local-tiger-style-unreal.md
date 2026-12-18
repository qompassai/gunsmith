---
name: local-tiger-style-unreal
description: "Drive Unreal Engine 5.8 in the Owner's Tiger Style: UnrealEditor-Cmd commandlets and -run=pythonscript headless routes on scratch projects only (project Python/startup scripts auto-run, so project content is executable), RunUAT BuildCookRun packaging judged by log and outputs never exit code alone, named deterministic converters with deterministic asset GUIDs, static-only RE rules for studied Unreal games, and the Seahawk broker as the only agent GUI route (observe, ground, act_verified; execute-class default-deny; append-only op log). Use when working with .uproject projects, commandlets, Editor Python, morph targets and facial rigs, Movie Render Queue, or studied Unreal games. See references/TIGER_STYLE_UNREAL.md for the full guide and references/unreal-cli.md and references/unreal-python-api.md for the command and API tables."
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 1
    maturity: provisional
---


# Tiger Style Unreal Engine

> **Prerequisite:** `tiger-style-cpp` (sibling skill) — apply it first
> to every C++ file this skill produces or reviews. Python written
> under this skill follows `tiger-style-python`.
>
> **Terminology:** platform terms follow the estate register at
> `~/workspace/engine-terminology-20261103/TERMINOLOGY.md` (D-655) —
> Unreal's words in Unreal text, crosswalks resolved there.

## Purpose

Automate Unreal Engine the way its installed tooling supports it:
`UnrealEditor-Cmd` commandlets and Editor Python headless for
everything inside a project, `RunUAT` for build/cook/package, and
Seahawk — never raw GUI clicking — when an agent must touch the
Editor GUI. Safety order, always: **Safety > Performance >
Developer Experience.**

Version basis: **Unreal Engine 5.8.0 source build** at `/opt/Unreal`
on primo (`Engine/Build/Build.version`: Major 5, Minor 8, Patch 0 —
**S**). Upstream's latest is **5.8.4** per Azoth's forum citation
(**A/D**); primo does not run it, and no route in this package rests
on a 5.8.4-only behaviour. Every claim carries an evidence mark.
**R** means verified by run on primo on 2026-11-02 (the command is
named at the point of use). **S** means static read of an installed
file on 2026-11-02 (the file is named). **D** means official
documentation as cited by Azoth's drafts — the staged docs tree he
cited no longer exists on primo, so those citations cannot be
re-read there and stay **D**, never **S**. **A** means an Azoth
draft claim kept with attribution. **U** means UNVERIFIED. The full
reasoning is in
[references/TIGER_STYLE_UNREAL.md](references/TIGER_STYLE_UNREAL.md).
Verified tables are in `references/unreal-cli.md` and
`references/unreal-python-api.md`. This file is the operational
core. When it and the full guide disagree, the full guide wins.

Official sources (alphabetical):

- Facial mechanisms: `FACIAL-RIGGING.md` in the engine-tiger-guides
  workdir — settled there; this skill cross-references it and never
  re-derives it.
- Installed engine source: `/opt/Unreal/Engine/` (5.8.0).
- Seahawk surface record: `~/.local/share/seahawk/SURFACE.md` and
  the deployed config `~/.config/seahawk/seahawk.toml` (read-only).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-unreal/SKILL.md (~3020 est. tokens)
- references/TIGER_STYLE_UNREAL.md — 19948 bytes
- references/unreal-cli.md — 3284 bytes
- references/unreal-python-api.md — 2190 bytes
- skill.yaml — 1060 bytes
