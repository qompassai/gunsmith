---
name: local-tiger-style-slint
description: >
  Write or review Slint in the Owner's Tiger Style: safety-first standard for the
  estate's one game face (Slint 1.19.1) with explicit contracts, bounded work,
  and disciplined ownership. Use when writing, regenerating, refactoring,
  reviewing, or debugging .slint files and their Rust hosts — app shells, game
  faces, editor surfaces (rig editor, workbench, lumen editors), menus,
  panels, and dialogs. Covers the exact version pin, component structure,
  property/state discipline (view state vs document state, host owns logic),
  globals for app-wide settings, the editor command-stack standard,
  software-renderer limits, and dual-usability (hand use plus surgical code
  drive). Motion values are NOT here: motion review is local-review-ui-motion
  (gate) and motion audit is local-improve-ui-motion — this skill owns Slint
  language/surface style only. Trigger keywords: Slint, .slint, component,
  AppWindow, slint-build, animate block, callback, global, software renderer,
  command stack editor.
license: Apache-2.0
compatibility: >
  Requires the pinned Slint 1.19.1 crates (slint + slint-build, exact
  pin) and a Rust host. Built for the estate's Slint surfaces (torogao
  apps, MoonDeep mobile, lumen editors, the rig editor, the desktop
  workbench); usable by any coding agent that can read the guide and
  invoke cargo.
content_label: sfw
metadata:
    evidence:
        strength: self-reported
        supporting-families: 0
        maturity: unrated
    language: slint
    lsp: not-configured
    formatter: not-configured
    dap: not-configured
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Slint

## Purpose

Apply the Owner's Tiger Style standard to Slint surfaces. Priority order,
always: **Safety > Performance > Developer Experience.** In Slint,
safety means the surface cannot reach state it was not handed, an
editor surface cannot mutate its document outside the command stack,
and motion can never endanger the user (OE-1b). The full guide lives
in [references/TIGER_STYLE_SLINT.md](references/TIGER_STYLE_SLINT.md);
this file is the operational core. When the two disagree, the full
guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-slint/SKILL.md (~2798 est. tokens)
- references/TIGER_STYLE_SLINT.md — 6944 bytes
- skill.yaml — 682 bytes
