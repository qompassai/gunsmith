---
name: local-fathom-game-extract
description: >
  Call fathom's game-extract lane: the clean-room reverse-engineering MCP's census and
  extraction tools for shipped game trees — Unity bundles and SerializedFiles, Live2D
  Cubism moc3 models, Ren'Py RPA, RPG Maker RGSS and MV/MZ media, Unreal pak / uasset /
  IoStore, GameMaker data.win, KiriKiri XP3, cross-engine audio, meshes, rigs, dialogue,
  and UI structure — under default-deny allow_tools config, confined atomic outputs, and
  a manifest entry for every outcome. The tools exist server-side; this skill is the
  tool-calling reference: exact config, build and launch discipline, proof numbers, and
  the named gaps the reader declines to route around. Trigger keywords: fathom census,
  game tree census, extract unity bundle, census cubism model, moc3 census, engine
  fingerprint.
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 3
    maturity: corroborated
---


# Fathom Game Extract

## Purpose

Fathom is a clean-room reverse-engineering MCP — Tiger Style, enterprise-grade,
security-conscious, methodologically in the Ghidra/NSA RE discipline. This skill teaches
precisely how to call its game-extract tools, with what config, and what they cannot do.
It invents no tool, argument, or schema: argument shapes come from the server's live
registry at call time, never from this file or from memory.

**Lane note.** Fathom is a qompassai-lane server used on NTRanch-lane study material.
Specs it emits are engine-neutral. Verbatim game text stays RE-side: a downstream spec
carries a hash plus a locator for dialogue or story text, never the text itself.

**Gate state (2026-11-02, as landed; push state superseded — see below).** The lane landed as 24 local commits on primo branch
`pax/game-extract-lane`, base `c930fb5`, tip `9ad3340`, in primo `~/.GH/Qompass/fathom` —
at that date LOCAL ONLY, not pushed. **That push state no longer stands:** fathom work
has since been pushed via the Git Data API route — the 2026-11-27 addendum below records
its branch landed @ `a5f8e88` "pushed byte-identical via the Git Data API" — so do not
cite this header as evidence fathom is unpushed. Programme gates at landing: workspace tests 589 passed / 0 failed; strict
clippy clean (`--all-targets -- -D warnings`, clippy 0.1.100) on the pinned
`nightly-2026-09-25`; Diver headless-nvim diagnostics 0 errors / 0 warnings on all 19 lane
files; `nix build` and `nix flake check` rc 0. Evidence: `GATE-REPORT.md` in
`~/workspace/fathom-game-extract-20261102/` and the primo work dir below.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-fathom-game-extract/SKILL.md (~6071 est. tokens)
