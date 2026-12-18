---
name: local-character-art-production
description: >-
  Produce a game's full character-art set to a verified keeper standard:
  canonical design governance (two-model rule, governing-reference rulings,
  quarantine), anchor construction, and gated generation of portraits, face
  sets, whole-body expression portraits, chibi sheets, and idle animation
  strips — with deterministic pixel repairs preferred over regeneration for
  measurable defects. Trigger when starting, auditing, regenerating, or
  extending character art for any game: new character art, design
  convergence, expression/face sets, idle strips, or 'make the art
  consistent'.
content_label: sfw
---



# Character Art Production

The umbrella process for taking a cast of characters from "art exists"
to "every asset shows the same approved person, at production quality,
with the receipts." It exists because AI generation drifts: designs
multiply, filenames lie, prompts that solved a defect get lost, and
plausible-looking output fails the user's eye. Every stage below was
paid for by a real failure; the references carry the evidence.

Plain-English version: settle who each character IS (her keeper
portrait governs each trait in specs of record), build one trustworthy reference picture of her,
derive everything else from that picture in small gated steps, fix
measurable defects with pixel math instead of re-rolling the dice,
write down every keeper and every rejection, and never call anything
done until a human has actually looked at it.

## Parameters (set per game before Stage 0)

| Parameter | Meaning | Light-show values (example) |
|---|---|---|
| `CAST` | character list + their disciplines/roles | 10 companions |
| `CANON_DIR` | where canonical refs live in staging | `~/workspace/light-show-readme-idles/refs/` |
| `STAGING` | per-program staging dir + its record file | `~/workspace/<program>/` + `README.md`/`MANIFEST.md` record |
| `FACE_SPEC` | face-set shape: emotions × variants, delivery size | 11 emotions × base/talk/blink, 512×512 WebP |
| `STRIP_SPEC` | idle strip geometry + deploy size/timing | 3840×640 strip → 144×288 frames @ 200 ms |
| `DEPLOY` | in-repo destinations + naming convention | per `readme-media-refresh` |

Sibling skills own the mechanics this one orchestrates:
`art-direction-loop` (single-image iteration discipline),
`companion-idle-animation` (strip generation/assembly mechanics),
`readme-media-refresh` (README deployment), `mature-avatar-pipeline`
(deterministic sprite-sheet variants), `sprite-acting` (motion
principles), `lumen-sprite-to-3d` (2D→3D).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-character-art-production/SKILL.md (~3257 est. tokens)
- references/01-canonical-governance.md — 5022 bytes
- references/02-anchors.md — 3907 bytes
- references/03-generation-tactics.md — 7014 bytes
- references/04-failure-taxonomy.md — 6393 bytes
- references/05-measurement-gates.md — 4210 bytes
- references/06-deterministic-repairs.md — 6321 bytes
- references/07-process-discipline.md — 4871 bytes
- references/08-consistency-escalation.md — 8110 bytes
- skill.yaml — 812 bytes
