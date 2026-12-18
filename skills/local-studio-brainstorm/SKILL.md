---
name: local-studio-brainstorm
description: Develop a game concept and its design pillars for the studio pipeline's concept phase. Works one decision at a time — premise, player fantasy, core loop, pillars — each with options, costs, and a recommendation, and requires every pillar to be a testable statement a reviewer can check against a running build. Ends with a short concept doc and a numbered pillar list ready for the pillars gate. Use when starting a new game or slate title, when the Owner says "brainstorm", "new game idea", or "work on the concept", or when pillars are missing or disputed mid-project. Do NOT use for designing individual systems (that is local-studio-design-system) or for reskinning an existing, pillared concept.
metadata:
  content_label: sfw
---

# Studio Brainstorm — concept and pillars

## Purpose

Turn an idea into a concept the rest of the pipeline can build against:
a one-page concept and a small set of pillars strong enough to settle
later arguments. A pillar that cannot be checked against a running
build is a slogan, not a pillar, and this skill's main work is refusing
slogans.

## Inputs

- The Owner's idea, in whatever form it arrives (a sentence is fine).
- The project config and state file (run `local-studio-start` first if
  the stage is unknown). Existing concept doc, if the run is a revision.
  Artefact names, homes, and formats per the single definition in
  `local-studio-start` (`~/workspace/custom-skills/local-studio-start/references/artefact-schemas.md`).

## Procedure

1. **One decision at a time**, in this order: premise → player fantasy
   → core loop → pillars → anti-pillars. At each step present the
   options, their costs, and a recommendation, and wait for the Owner's
   call. Never batch decisions into one message.
2. **Premise.** One or two sentences: who the player is, what they do,
   why it is this game and not another.
3. **Player fantasy.** The feeling the game exists to deliver, stated
   from the player's side. If two fantasies compete, that is the
   decision — name the cost of each (audience, scope, tone).
4. **Core loop.** The repeatable action cycle, in verbs. A loop that
   cannot be drawn in five boxes is two loops; split it or pick one.
5. **Pillars.** Draft three to five. Each pillar must pass the
   testability check: *a reviewer watching a build can point at a
   moment of play and say whether the pillar held or broke.* Rewrite
   until each pillar names an observable behavior, a system, or an
   experience with a failure mode. "Fun combat" fails; "every fight is
   winnable without taking damage if the player reads the tells" is
   testable.
6. **Anti-pillars.** Two or three things the game refuses to be. These
   exist to settle scope arguments later, cheaply.
7. **Draft, then approval.** Show the concept doc draft before writing
   it. Writing is the last step, not the first: a brief that names the
   destination path pre-approves the new file; edits to an existing
   concept doc always need fresh approval.
8. **Record** the decisions (one line each: decision, why) in the
   decision log and update the state file.

## Outputs

- The concept doc — at lean weight, one page: premise, fantasy, core
  loop, numbered pillars (P1…Pn), anti-pillars.
- The pillar list, in the exact form the `pillars` gate and later GDD
  alignment checks will cite.

## Gates

- `pillars` — judgment gate, reviewer seat: `design-authority`. Run it
  via `local-studio-gate-check` once the draft is approved. Verdicts
  are advisory; the Owner decides. A REJECT returns the draft here with
  the reviewer's named objections, not a silent rewrite.

## Failure behavior

- A pillar cannot be made testable after two rewrite attempts: surface
  it to the Owner as a slogan risk and let them keep it knowingly or
  cut it. Never quietly soften the testability bar.
- The Owner cannot decide a step: record it as an open decision in the
  state file and stop. An undecided fantasy is cheaper than a wrong
  one discovered in production.
- Scope explodes during premise work (sequel features, live-ops
  dreams): park them in the state file as out-of-concept notes; the
  `scope` gate and the `producer` own them later, not this skill.
