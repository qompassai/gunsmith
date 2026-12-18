---
name: local-readme-media-refresh
description: >-
  Regenerate light-show README companion media: animated GIFs from the
  sprite sheets, 64x64 profile PNGs, consistent sizing, transparency
  cleanup, blank-image detection, and table updates. Trigger when README
  companion art looks wrong, has blank images, or needs new GIFs.
content_label: sfw
---



# README Media Refresh

Regenerate the companion GIFs and profile images for the light-show README.
Covers the full pipeline: sheet → GIF, profile extraction, blank detection,
and table markup.

Plain-English version: turn the sprite sheets into clean, same-sized animated
GIFs and profile icons, catch the ones that come out blank, and update the
README table.

## 1. Sheet layout

- Base: `game/assets/sprites/<char>/<char>_sheet_fullbody.png` — 384×1152,
  frames 96×192, 4 cols × 6 rows.
- Mature: `game/assets/sprites/<char>/<char>_sheet_fullbody_mature.png` —
  1152×3456, frames 288×576, 4 cols × 6 rows.
- Output GIFs: **144×288**, all four companions identical.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-readme-media-refresh/SKILL.md (~1195 est. tokens)
- skill.yaml — 493 bytes
