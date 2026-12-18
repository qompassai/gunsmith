---
name: local-studio-dev-story
description: Execute one ready studio story end to end. Seats the role named in the story, works only inside that role's domain grant, runs validation (tests, build) before any review gate, and for visual stories captures run-and-observe evidence from the launched game before handoff. Use when the Owner says "dev this story", "work story <id>", or when running the production loop on a story whose story-ready verdict is on record. Do NOT use on a story that has not passed story-ready (route it to local-studio-create-stories or local-studio-gate-check), and do not close the story here — closure is local-studio-story-done.
metadata:
  content_label: sfw
---

# Studio Dev Story — execute one story

## Purpose

Do exactly the work the story names, with the right role seated,
inside its domain, validated before it is reviewed. The story file is
the brief; this skill's discipline is refusing everything the brief
did not authorize.

## Inputs

- One story file with its readiness on record: a `story-ready`
  APPROVE, or — at `solo` process weight — the deterministic-pass
  record with the judgment layer recorded NOT ASSESSED (at solo
  weight the Owner's weight choice is itself the risk acceptance;
  no per-story acceptance is required), or an Owner risk-acceptance
  logged. Its artifacts-in present.
- Project config (process weight), gate registry, state file —
  artefact names, homes, and formats per the single definition in
  `local-studio-start` (`~/workspace/custom-skills/local-studio-start/references/artefact-schemas.md`).

## Procedure

1. **Precondition checks, deterministic first.** `artifact-exists`
   on every artifact-in; confirm the seated role and resolve its
   domain grant to concrete paths (`domain-grant`). If either fails,
   stop and report — starting anyway converts a planning gap into a
   production mess.
2. **Seat the role.** The story's primary seat does the work:
   `gameplay-programmer` for gameplay logic; `engine-specialist-unity`
   seated alongside when the story touches engine subsystems on a
   Unity project; `artist-2d`, `audio-designer`,
   `narrative-designer`, `game-designer`, `qa-tester` for their
   crafts. The seat sets the judgment standard the work is held to —
   code is written as the programmer seat, art as the art seat.
3. **Work inside the grant.** Writes stay within the domain grant.
   Work discovered outside it stops the story at the boundary:
   escalate to `producer`, who delegates a new story or amends this
   one. Never widen a grant silently, never edit a neighboring domain
   "while you're in there."
4. **Escalate by domain, early.** Design ambiguity → `game-designer`,
   then `design-authority`. Technical conflict → `technical-lead`.
   Cross-domain impact → `producer`. A blocked story files a partial
   report immediately; it does not wait quietly in a corner.
5. **Validate before review.** Run the story's named checks —
   `tests-pass`, `build-clean`, and the project's own gates for the
   files touched (per-file IDE/lint gates where the estate requires
   them). Validation failures are fixed in-domain and re-run. No gate
   is invoked on work that has not passed its own checks; review is
   for judgment, not for catching compile errors.
6. **Run-and-observe for visual stories.** If the story changes
   anything the player can see: launch the game by the project's own
   launch route (the route named in the project config — the family
   defines no launch tool of its own), reach the changed content,
   observe it, and retain a screenshot as evidence, recorded against
   the `evidence-present` check. A parse check is not a run, and a
   build check is not a look. The screenshot is an observation, not a
   verdict — the Owner's eye judges art; this step guarantees there is
   something real to judge.
7. **Review gates named by the story** (`code-review`,
   `art-direction`, `test-coverage`) via `local-studio-gate-check`.
   CONCERNS: fix in-domain if small; otherwise carry the named risk
   to handoff for the Owner's acceptance. REJECT: the work returns to
   step 3 with the reviewer's objections as the new brief.
8. **Hand off to `local-studio-story-done`** with: artifacts-out as
   produced, every check result, evidence paths, gate verdicts,
   deviations from the story (there should be few, all named), and
   any new work discovered, as proposed follow-up stories.

## Outputs

- The story's artifacts-out, in place.
- A work record: checks run and their results, evidence, verdicts,
  deviations, blocks encountered and how they were resolved.

## Failure behavior

- Validation cannot pass within the domain: stop, file the partial
  report with the failing check's output, escalate by domain. Do not
  disable a check, loosen a test, or narrow the story to make the
  failure disappear.
- Run-and-observe is impossible (no launchable build): the story is
  not visually verified, full stop. Hand off with `evidence-present`
  marked failed and the reason named; closure decides what that
  means — this skill does not substitute a screenshot of an editor
  viewport and call it the game.
- The story proves impossible as written (artifact-in wrong, design
  contradiction): stop and route back to `local-studio-create-stories`
  / `local-studio-design-system`. A story that cannot be done is
  information, delivered promptly.
