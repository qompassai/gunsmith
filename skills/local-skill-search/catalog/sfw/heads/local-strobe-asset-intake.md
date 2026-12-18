---
name: local-strobe-asset-intake
description: >
  Screen third-party models, rigs, and packs for the publishable
  Strobe game (Track B): inventory a drop in the Strobe trials
  inbox on primo, read its license in full before any technical
  inspection, run Blender headless dumps (armatures, meshes,
  shape keys, actions, textures), and verdict it on the
  PUBLISHABLE-CLEAN / REFERENCE-ONLY / REJECT / NOT PROCESSED
  scale into VERDICTS.md, staging only publishable-clean
  material with attribution. Use when the Owner drops files into
  the Strobe trials inbox, when screening any third-party
  asset for Strobe, or when asked what a dropped model/rig/pack
  actually is and whether it can ship. Trigger keywords:
  strobe asset intake, strobe trials inbox, third-party asset
  screening, publishable-clean, asset verdict.
---


# Strobe Asset Intake — screening third-party models, rigs, and packs

Use when the Owner drops files into the Strobe trials inbox
(primo `~/strobe-trials/inbox/`), when screening any
third-party asset for the publishable Strobe game (Track B),
or when asked what a dropped model/rig/pack actually is and
whether it can ship. Born from the first intake round,
2026-10-19 (verdicts at primo `~/strobe-trials/VERDICTS.md`).

## The layout (primo)

- `~/strobe-trials/inbox/` — the Owner's drop box. Archives,
  loose models, anything. Untracked by git; a workbench.
- `~/strobe-trials/screened/` — PUBLISHABLE-CLEAN material
  only, staged as hardlink trees (`cp -al`) with an
  ATTRIBUTION.txt and an INDEX.tsv of usable clips/files.
- `~/strobe-trials/VERDICTS.md` — the running verdict record.
- `~/strobe-trials/README.md` — the rules the Owner sees.

Quarantine rule: nothing crosses from the trials tree into
`~/strobe-trackb` except PUBLISHABLE-CLEAN material, copied
deliberately, attribution file attached. The trials tree
never touches the factory trees (`~/factory-stage3/`,
lumen) — different quarantines, different purposes.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-strobe-asset-intake/SKILL.md (~1955 est. tokens)
- references/dispatch-brief.md — 1831 bytes
- references/extract.md — 1226 bytes
- references/inspect.py — 1364 bytes
- references/inspect.sh — 1241 bytes
- references/inventory.sh — 1004 bytes
- references/inventory2.sh — 1500 bytes
