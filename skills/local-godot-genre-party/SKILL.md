---
name: local-godot-genre-party
description: >-
  Party / minigame-collection template for ardor and boudoir: minigames
  as data definitions, tournament state held outside minigame scenes,
  a dynamic input router that maps physical devices to player slots at
  runtime (joins and dropouts handled as events), standardised controls
  across every minigame, one-sentence instruction screens, 1v3
  asymmetric balance, and per-player viewports for split-screen. Use
  when scaffolding a minigame collection or a local-multiplayer party
  title. Trigger keywords: party game, minigame, local multiplayer,
  dynamic input router, player join, dropout, 1v3, tournament scoring,
  split-screen.
license: Apache-2.0
metadata:
  origin_lane: skills-adaptation-20261216/tranche2-godot
  content_label: sfw
---

# Genre Template — Party / Minigame Collection

## Source

Adapted in the estate's own words from the `godot-genre-party` skill
in the primo Godot skills pack (`/home/phaedrus/.godot/skills` on
primo, a primo path), reviewed in hatch
`~/workspace/godot-skills-review-20261216/` (CENSUS.md, verdict
ADAPT-AS-SKILL, rank (c)5, first item of the genre/loop tranche).
Licence: none found anywhere in the source pack; treated as most
permissive under the estate NO-LICENCE standard (Owner ruling
2026-12-16); the terms ledger records "licence: none found". No source
prose or code copied. Boudoir link: this template is a candidate
catalogue pattern — register it in boudoir when a title adopts it.

## The loop

Lobby (join, pick identity) → meta layer (board or vote) → short
minigame (roughly 30 s – 2 min) → scoring → repeat until a round or
score limit ends the tournament.

## Architecture

- **Minigame as data.** Each minigame is a definition record: title,
  scene reference, one-sentence instruction, player-count range,
  team shape (free-for-all / 2v2 / 1v3), thumbnail. The collection is
  a table of these records; adding a minigame is adding a record plus
  a scene, never editing the manager.
- **Tournament state lives outside minigames.** Scores, round count,
  player identities and device assignments sit in a session-level
  holder that survives scene changes. A minigame receives the player
  table at start and returns a results record at end; it stores
  nothing between rounds.
- **Dynamic input router.** Physical devices map to player slots at
  runtime. Joining is an event: a button press on an unassigned
  device claims the next free slot. Nothing is hardcoded to a device
  index, and no per-player action sets are baked into the input map —
  the router translates device input into the slot's standard
  actions.
- **Dropout is a state, not a disappearance.** A disconnected device
  pauses or AI-covers its slot per the title's ruling; the slot and
  its score persist for reconnection.
- **Standard controls across all minigames.** One confirm action, one
  cancel action, one movement idiom, everywhere. A minigame that
  needs a special verb maps it onto the standard set and says so on
  its instruction screen.
- **Instructions are one sentence plus a loop.** A short looping
  demonstration and a single sentence ("Mash confirm to climb!") —
  never a text page. Loading for the minigame happens behind this
  screen.

## Balance and presentation rules

- **1v3 asymmetry is compensated, never cosmetic.** The solo side gets
  real mechanical advantage (stronger abilities, more health, wider
  information); the trio's advantage is numbers and coordination.
- **Handicaps are explicit and opt-in** (speed or score modifiers for
  trailing players), visible to the table, so competition stays
  social instead of quietly rigged.
- **Split-screen is per-player viewports** over one shared world
  where the design allows it, each with its own UI layer; layout is
  container-driven, never hand-sized. Shared-screen titles use a
  group camera that frames all players instead.
- **Gamepad focus is designed.** Every menu reachable by pad has
  explicit focus and neighbours; a mouse-only menu in a party title
  is a defect.
- **Minigames stay light.** Assets per minigame are small enough that
  transitions never become downtime; heavy content preloads during
  the instruction screen.

## Review checklist

- [ ] Minigames defined as data records; manager untouched by additions.
- [ ] Tournament state outside minigame scenes; results returned as records.
- [ ] No hardcoded device indices; join/dropout handled as events.
- [ ] Control standard identical across minigames and stated per game.
- [ ] 1v3 compensation mechanical and playtest-noted.
- [ ] Instruction screens: one sentence plus a looping demo.
