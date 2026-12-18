---
name: local-godot-genre-tower-defense
description: >-
  Tower-defense template for ardor and boudoir: waves as data, towers
  as small state machines with named targeting priorities (first,
  last, strongest, weakest, closest) ranked by path progress,
  projectile lead prediction, throttled target acquisition, pooled
  projectiles and enemies, mazing only with path-existence validation
  before placement, and an economy with interest and early-call
  bonuses that cannot death-spiral. Use when scaffolding a TD or
  lane-defense title or reviewing its wave/targeting design. Trigger
  keywords: tower defense, wave manager, targeting priority, path
  progress, mazing, lead prediction, early call, interest economy.
license: Apache-2.0
metadata:
  origin_lane: skills-adaptation-20261216/tranche2-godot
  content_label: sfw
---

# Genre Template — Tower Defense

## Source

Adapted in the estate's own words from the `godot-genre-tower-defense`
skill in the primo Godot skills pack (`/home/phaedrus/.godot/skills`
on primo, a primo path), reviewed in hatch
`~/workspace/godot-skills-review-20261216/` (CENSUS.md, verdict
ADAPT-AS-SKILL, rank (c)5, third item of the genre/loop tranche).
Licence: none found anywhere in the source pack; treated as most
permissive under the estate NO-LICENCE standard (Owner ruling
2026-12-16); the terms ledger records "licence: none found".
Navigation-server baking specifics from the source stay Godot-side;
the transferable patterns are below. No source prose or code copied.
Boudoir link: candidate catalogue pattern — register in boudoir when
a title adopts it.

## The loop

Prepare (build/upgrade) → wave (enemies traverse the path) → defend
(towers act autonomously) → reward (kills pay) → escalate (next wave
is harder or stranger).

## Architecture

- **Waves are data.** A wave is a record: groups of (enemy type,
  count, interval, delay). The wave manager interprets records and
  counts live enemies by events (spawned / exited / killed), emitting
  wave-cleared when the count reaches zero. Wave compositions are
  never code, so balance iteration never touches the manager.
- **Towers are state machines.** Idle → acquire → attack → cooldown.
  Each tower owns a distinct niche (area slow, armour piercing,
  anti-air, burst single-target, splash); a roster where one tower
  dominates every niche is a balance defect, not a player discovery.
- **Targeting is a named priority over path progress.** Priorities:
  first (greatest progress toward the exit), last, strongest,
  weakest, closest. Progress along the path — a single comparable
  number per enemy — is the ranking key for first/last, and the
  reason fixed-path designs are cheap to target on. Priorities are
  an enumerated type in the data, never string comparisons in a loop.
- **Acquisition is throttled, tracking is cached.** Towers refresh
  their in-range set on events or on a staggered cadence (every few
  frames, offset per tower), never by scanning all enemies every
  frame. Projectiles and enemies are pooled (see
  `local-godot-performance-optimization`).
- **Shots lead the target.** Predicted position = current position +
  velocity × (distance ÷ projectile speed), refined if the title's
  projectiles are slow enough for the target to turn.
- **Grid logic is integer logic.** Placement, path cells, and range
  checks in cell coordinates convert to world coordinates at the
  boundary only.

## Mazing rule

If players may place towers in the path: a placement is legal only
if a path from entry to exit still exists afterwards, checked before
the placement commits, and the check is cheap or off-thread —
recomputing the whole navigation solution synchronously per placement
attempt is a frame hitch by design. A sealed exit is never a legal
position, including temporarily during build animations.

## Economy rules

- Kills pay immediately; that is the feedback loop.
- **Interest on unspent currency** and an **early-call bonus** for
  starting the next wave before the timer reward saving and tempo —
  and together they are the exit from a death spiral: a player who
  leaks early can bank, earn interest, and recover, instead of
  watching an inevitable loss.
- In any multiplayer/co-op variant, currency changes are validated by
  the authority, never trusted from a client.

## Review checklist

- [ ] Waves fully data-driven; manager contains no compositions.
- [ ] Live-enemy count event-driven; wave-cleared cannot fire early.
- [ ] Every tower has a named niche; priorities enumerated, not strings.
- [ ] Acquisition staggered; projectiles and enemies pooled.
- [ ] Mazing placements path-validated before commit.
- [ ] Interest and early-call present, or their absence ruled explicitly.
