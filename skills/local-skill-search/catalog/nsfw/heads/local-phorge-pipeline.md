---
name: local-phorge-pipeline
description: >-
  Plan a new game with phorge: walk a title through the eleven
  phorge axes (language stack, engine, animation type, genre, scope,
  reuse, load, dual-target cost, determinism class, time-to-playable,
  slate synergy) with evidence-or-assumed stamped per axis, name the
  Torogao layer or record a TOROGAO-MODEL-GAP, score a slate, and
  apply the T0-T9 studio template to produce a repo PHORGE-PLAN.
  Use when planning a new game, phorge-planning a title, scoring a
  slate, or writing a PHORGE-PLAN.md. Trigger keywords: phorge,
  plan a new game with phorge, phorge-path, TOROGAO-MODEL-GAP,
  studio template, T0-T9, slate scoring.
origin_lane: ntranch
content_label: nsfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Phorge Pipeline — axes 1–11 and the T0–T9 studio template

Source of record: `NTRanch/phorge` (primo mirror) — `README.md`, `docs/PIPELINE.md`, `docs/DECISION-TREES.md`, `docs/SLATE-SCORING.md` (worked slate, 14 titles), `docs/STUDIO-TEMPLATE.md` (D-1261; status: Draft 0.2, prose stamp only — the template is DRAFT for the Owner's gate, nothing built from it is self-authorised). A project is the path it took through the trees, not a pile of preferences.

## T0 — Walk the eleven axes

| # | Axis | Decides |
|---|---|---|
| 1 | Language stack | A *stack*, not a language: primary (Rust default; GDScript = fast-iteration primary) + Lua mix-in / shader / tooling + language-agnostic RON data layer with refusing loaders. Study titles are spec-only, rewritten in Rust, never linked. |
| 2 | Engine | Torogao is the build engine of record; routes: Torogao layer, Godot 4 (fast-iteration 2D), Bevy / custom Rust host. Unity/Unreal/Ren'Py/RPG Maker/GameMaker are study targets, never build targets. |
| 3 | Animation type | 2D stills/CG, frame sprites/pixel art, 2D puppet rig (Inochi2D in production; Live2D studied/read only), 3D skeletal + morph, cel loops, composites/parallax, kinetic UI. Video is reference only, never shipped. |
| 4 | Genre | Core verb → production kit: read/choose → node/story, duel-with-deck → card, grid → grid, manage-over-time → tick sim, beat → rhythm; run-and-gun → locked-timestep craft exception, not a kit. |
| 5 | Scope class | How big the finished thing is. |
| 6 | Asset-pipeline reuse | What the estate already owns that this title consumes. |
| 7 | Content-production load | Where the hours and the verdicts sit. |
| 8 | Dual-target cost | Linux + Android is law, so platform is a cost, not a free choice. |
| 9 | Determinism / testability class | Stamped on every project: is a full playthrough replay-hashable? No → locked-timestep craft exception. |
| 10 | Time-to-playable | Distance to a slice a person can judge. |
| 11 | Slate synergy | What building this builds for the others. |

**Selection method / stamping rules:** every axis value carries its **evidence or the word *assumed*** — an unstamped assumed cell is a defect (the current slate carries twelve assumed cells, counted in the template). Gates-before-scores: licence/provenance risk is a fail-closed gate applied *before* scoring, never a gradient. Lane (SFW/NSFW) is a content label on every record, not an axis. Rejected as axes (do not re-add): monetisation, novelty/prestige, storefront-first, engine-native fit (already decided by Axes 1–2). **Every emitted combination names its Torogao layer or records a named, tracked, blocking TOROGAO-MODEL-GAP** — nothing is silently unbuildable; a gap on Axis 2 stops the walk.

Output: a `phorge-path` record — the eleven values, each evidence-stamped.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-phorge-pipeline/SKILL.md (~1379 est. tokens)
