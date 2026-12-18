---
name: local-godot-genre-survival
description: >-
  Survival-genre template for ardor and boudoir: activity-scaled needs
  decay with gradual (never instant) starvation consequences, tiered
  tool yields, stack-and-weight inventory discipline, recipe discovery
  instead of recipe guessing, spawn safe zones, and the world-state
  separation (clock and world state held outside UI). Use when
  scaffolding a survival, gathering, or crafting title, or reviewing
  its balance tables. Trigger keywords: survival, needs, hunger,
  decay rate, crafting, recipe discovery, tool tier, safe zone,
  stack limit, weight capacity.
license: Apache-2.0
metadata:
  origin_lane: skills-adaptation-20261216/tranche2-godot
  content_label: sfw
---

# Genre Template — Survival

## Source

Adapted in the estate's own words from the `godot-genre-survival`
skill in the primo Godot skills pack (`/home/phaedrus/.godot/skills`
on primo, a primo path), reviewed in hatch
`~/workspace/godot-skills-review-20261216/` (CENSUS.md, verdict
ADAPT-AS-SKILL, rank (c)5, second item of the genre/loop tranche; the
review noted its inventory half overlaps the pack's own inventory
skill — the inventory here is the genre-level pattern only). Licence:
none found anywhere in the source pack; treated as most permissive
under the estate NO-LICENCE standard (Owner ruling 2026-12-16); the
terms ledger records "licence: none found". No source prose or code
copied. Boudoir link: candidate catalogue pattern — register in
boudoir when a title adopts it.

## The systems

- **Needs decay scales with activity.** Hunger, thirst, and stamina
  drain at rates multiplied by what the character is doing (sprinting
  costs multiples of idling). A single constant drain rate makes
  activity free and waiting optimal — both wrong.
- **Empty is a warning state, not a death.** A need reaching zero
  starts gradual health loss with distinct visual and audio warnings
  and time to respond. Instant death on a timer expiring is a
  frustration mechanic, not a survival one.
- **World clock is world state.** Day/time lives in the world-state
  holder, read by UI and systems alike; a clock computed inside a UI
  script desynchronises the moment a second consumer appears.
- **Tiered tools are the progression.** Yield per hit and harvest
  time improve by tool tier (hand < stone < metal < powered), so
  advancement is felt in the core verb, gathering, not only in menus.
- **Inventory is bounded on purpose.** Stack limits and/or weight
  capacity force the carry-vs-return decision that structures a
  survival run. Item definitions are data records (id, stack limit,
  weight, consumption effects); per-instance state such as durability
  is a copy, never the shared definition (see
  `local-godot-resource-data-patterns`).
- **Recipes are discovered, not guessed.** A recipe unlocks when its
  key material is first acquired (or is found as knowledge in the
  world); crafting itself is a checked transaction — verify all
  ingredients, remove them, add the result, or change nothing.
- **Safe zones are spawn rules.** No hostile spawns within a radius
  of beds/respawn anchors; the check happens at spawn selection, with
  re-selection bounded (never an unbounded retry loop).

## Performance notes for the genre

- Foliage and scatter are instanced in bulk, never one node per blade
  or stone; world chunks load asynchronously; generation and noise
  work run off the frame thread (see
  `local-godot-performance-optimization`).
- Crafting and item tables are data files tuned without code changes;
  a balance constant buried in a script is a defect.

## Common failure modes

- **Tedium:** harvest times that never improve. Cure: tool tiers.
- **Clutter:** many unstackable uniques. Cure: generous stacks,
  storage, and a sink for surplus.
- **Drift:** survival with no direction. Cure: a tech tree or a
  named long goal the needs pressure pushes the player toward.

## Review checklist

- [ ] Decay rates tabulated per activity, not a single constant.
- [ ] Zero-need state gradual, warned, and survivable for a stated time.
- [ ] Clock in world state; UI only reads it.
- [ ] Tool tiers change yield and time in the data table.
- [ ] Crafting transactional; discovery rule stated per recipe.
- [ ] Safe-zone radius enforced at spawn selection, retries bounded.
