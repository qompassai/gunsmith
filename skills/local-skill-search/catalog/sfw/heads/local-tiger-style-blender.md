---
name: local-tiger-style-blender
description: "Drive Blender from the CLI and bpy in the Owner's Tiger Style: headless census, conversion, renders and rigging gates with explicit contracts, the two-build rule (Arch build segfaults on IK/Rigify; official build pinned for rigging), autoexec discipline (-Y always, -y never), named deterministic converters, static-only RE rules, and the FACIAL-RIGGING cross-reference for facial work. Use when working with .blend or GLB files, Blender scripts, rigs, shape keys, studied-game 3D assets, the custom.blender connector, or the diver games/blender module. See references/TIGER_STYLE_BLENDER.md for the full guide and references/blender-cli.md and references/bpy-scripting-api.md for the flag and API tables."
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 5
    maturity: corroborated
license: Apache-2.0
compatibility: >
  Requires a pinned-by-path Blender build (official 5.3.0 pin for rigging-class work; see Binary choice for the current census) driven headless from the CLI and bpy scripts; usable by any coding agent that can invoke the binary under the canonical argv in this skill.
allowed-tools: Read Edit Bash
---


# Tiger Style Blender

> **Prerequisite:** `local-tiger-style-python` (sibling skill at
> `../local-tiger-style-python/SKILL.md`) — apply it first to every Python
> script this skill produces or reviews, including generated bpy
> scripts.
>
> **Terminology:** platform terms follow the estate register at
> `~/workspace/engine-terminology-20261103/TERMINOLOGY.md` (D-655) —
> Blender's words in Blender text, crosswalks resolved there.

## Purpose

Automate Blender the way the estate works: no window, a script, a
record. Use the connector for census and single frames, and bpy
scripts under the canonical argv for everything else. Safety order,
always: **Safety > Performance > Developer Experience.**

Version basis: **Blender 5.3.0** — the official build (commit
`02f0899d78e3`, built 2026-11-10), staged side-by-side at
`~/.cache/azoth/blender-official/blender-5.3.0-linux-x64/blender`
and pinned by path; adopted 2026-11-11 (D-1315) after the Vivienne
textured-GLB gate passed every item against 5.2.3 (census, shape
keys incl. blink, texture binding, pose drives, EEVEE render
equivalence — gate report:
`~/workspace/blender53-gate-20261111/GATE-REPORT.md`). Corrected census (2026-12-01, per
`~/workspace/blender-full-build-20261126/RECORD.md`, 2026-11-26,
which supersedes the earlier census on this point): there is
currently **no** `blender` on PATH in a non-interactive primo
shell and **no** `/usr/bin/blender` (`pacman -Q blender` returned
nothing), so the Arch build is **not** a currently installed
rollback. Primo also carries a fourth build the earlier census
never mentioned: the estate's own full build at primo
`~/blender-full/5.3.0` (source @ v5.3.0, commit `02f0899d78e3`),
which load-tested IK-clean on both Yanagi files (see Binary
choice). The official 5.3.0 pin above remains the pinned build
for rigging-class work; the full build is a separate artefact,
not a replacement pin. Whether the official 5.2.3 tarball tree
remains staged was not re-verified by the 2026-11-26 record —
**U**. 5.3.0's embedded Python version was not recorded by the
gate — **U**. Every claim carries an evidence mark. **R** means
verified by run on primo (2026-11-02 leg; the adoption gate's runs
are **R** dated 2026-11-11 where cited). **S** means static read of an
installed file (2026-11-02). **H** means the binary's `--help` text
captured 2026-11-02. **A** means an Azoth draft claim, attributed and
not re-verified. **U** means UNVERIFIED. The full reasoning is in
[references/TIGER_STYLE_BLENDER.md](references/TIGER_STYLE_BLENDER.md);
the verified tables are in `references/blender-cli.md` and
`references/bpy-scripting-api.md`. This file is the operational core.
When it and the full guide disagree, the full guide wins. Estate
stills practice (the NS02 template, the pass contract, the
NS40-ResolveFirst variant, the framing gate) lives in
`references/STILLS-LANE.md`. The render-lane verdict checklist
(NS35 series, D-1071) lives in
`references/CHECKLIST-RENDER-LANE.md`.

Official sources (alphabetical):

- Blender download + checksums: <https://www.blender.org/download/>
- Blender manual (5.3): <https://docs.blender.org/manual/en/5.3/>
- Command-line arguments: <https://docs.blender.org/manual/en/5.3/advanced/command_line/arguments.html>
- Python API (5.3): <https://docs.blender.org/api/5.3/>
- Rigify (manual add-ons chapter): <https://docs.blender.org/manual/en/5.3/addons/rigify/index.html>

(Doc links are **D**-class orientation only; every load-bearing claim
in this package rests on **R**/**S**/**H** evidence from the installed
tool, because Azoth's staged doc bundle no longer exists on primo.)


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-blender/SKILL.md (~3478 est. tokens)
- references/CHECKLIST-RENDER-LANE.md — 9571 bytes
- references/FACIAL-RIGGING.md — 77103 bytes
- references/STILLS-LANE.md — 8363 bytes
- references/TIGER_STYLE_BLENDER.md — 33417 bytes
- references/blender-cli.md — 12168 bytes
- references/bpy-scripting-api.md — 8711 bytes
- skill.yaml — 927 bytes
