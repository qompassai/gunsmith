---
name: local-studio-create-epics
description: Break an approved GDD (or, at lean weight, the one-page brief) into epics for the studio pipeline's pre-production phase. Each epic is one coherent player-visible capability with a player-terms goal, the pillar it serves, the systems it touches, an acceptance shape, and the gates that will apply to it. Use when entering pre-production, when the Owner asks to "break this into epics" or plan a milestone, or when a new approved system needs production planning. Do NOT use to write individual stories (local-studio-create-stories) or to rescue an unapproved design — unapproved systems route back to local-studio-design-system first.
metadata:
  content_label: sfw
---

# Studio Create Epics — GDD to epics

## Purpose

Epics are the unit of production planning: big enough to name a
capability the player will notice, small enough that a milestone can
contain a countable number of them. Stories are written against epics;
if the epic's acceptance shape is vague, every story under it inherits
the vagueness.

## Inputs

- Approved GDD set, or the one-page brief at lean weight.
- The systems map (epics are drawn along its boundaries).
- Project config (milestone budget, if set), gate registry, state
  file — artefact names, homes, and formats per the single
  definition in `local-studio-start`
  (`~/workspace/custom-skills/local-studio-start/references/artefact-schemas.md`). Phase should read
  `pre-production`; if `local-studio-start` says otherwise, surface
  that before planning.

## Procedure

1. **Verify inputs deterministically.** `artifact-exists` and
   `artifact-parses` on every GDD the plan will cite;
   `required-sections` on each. A system whose design is not approved
   is not planned around — it is listed as a dependency risk.
2. **Draw epic boundaries along capabilities, not code.** One epic =
   one player-visible capability ("the player can recruit a companion
   and see them react in dialogue"), usually one system, occasionally
   one cross-system feature. An epic that names an internal refactor
   with no player-visible change must say so and cite its enabling
   epic.
3. **Write each epic with this shape:**
   - Title and id.
   - Goal, in player terms — what becomes true in the played game.
   - Pillar served (cite pillar ids).
   - Systems touched, from the systems map; cross-domain epics are
     flagged for `producer` coordination.
   - Acceptance shape — the observable end state and the kind of
     evidence that will prove it (playable moment, screenshot,
     measurement). Story-level detail comes later; the *shape* is
     fixed here.
   - Story seeds — titles only, enough to show the epic decomposes.
   - Dependencies — other epics, assets, or decisions that must land
     first; undecided dependencies named as risks.
   - Gates that will apply — `epic-readiness` now; `story-ready`,
     `code-review`, `test-coverage`, `art-direction` downstream as
     relevant.
4. **Order the epics.** Dependency order first, then by milestone
   value: the earliest milestone should prove the core loop, not the
   most content. One decision at a time where the Owner must choose
   between orderings — present the trade-off, recommend, wait.
5. **Run the gates** (below), then draft → approval → write the epic
   files and the epics index, and record the plan in the state file.

## Outputs

- One file per epic plus an epics index, ordered, each epic in the
  shape above.
- A milestone grouping if the config sets a milestone budget.

## Gates

- `epic-readiness` — reviewer seat: `producer`, run via
  `local-studio-gate-check` on the batch before story-writing begins.
- `scope` — same seat, whenever the batch exceeds the configured
  milestone budget or pulls in a system with no approved GDD. A scope
  CONCERNS verdict is resolved by cutting or deferring epics, and the
  cut list is recorded — scope is settled by removal, not optimism.

## Failure behavior

- A capability cannot be stated in player terms: it is probably two
  epics or an internal task. Split it or reclassify it before writing.
- Dependency cycle between epics: stop and escalate to `producer`
  with the cycle drawn. Do not break a cycle by quietly dropping a
  dependency.
- An epic's story seeds cannot be listed: the design is not ready to
  plan. Route back to `local-studio-design-system` for that system
  rather than writing a hollow epic.
