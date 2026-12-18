---
name: local-studio-create-stories
description: Break one epic into stories sized for a single bounded work session, each with explicit artifacts-in, artifacts-out, acceptance criteria, the role seat that will do the work, its domain grant, and its gate references. Use when an epic has passed epic-readiness and the Owner asks to "write the stories", plan the next sprint, or prepare work for local-studio-dev-story. Do NOT use to break down an epic that has not passed epic-readiness, and do not execute the stories here — execution is local-studio-dev-story.
metadata:
  content_label: sfw
---

# Studio Create Stories — epic to stories

## Purpose

A story is a work order a single role can finish in one bounded
session and a reviewer can verify without archaeology. Everything a
story needs is named in the story; anything discovered mid-work that
the story did not name becomes a new story, not silent scope growth.

## The sizing rule

One story = one bounded work session, one primary role, one domain.
If a draft story needs two sessions, two roles working in parallel, or
writes in two domains, it is two stories. When in doubt, split —
small stories close cleanly; heroic stories stall.

## Inputs

- One epic that passed `epic-readiness` (or an Owner risk-acceptance
  on record), plus the GDD sections it cites.
- Gate registry, project config, state file; the role roster for
  seats and domain grants. Artefact names, homes, and formats per
  the single definition in `local-studio-start`
  (`~/workspace/custom-skills/local-studio-start/references/artefact-schemas.md`).

## Procedure

1. **Read by section.** Load the epic in full; load only the GDD
   sections the epic references. Designers wrote by section so this
   skill can read by section.
2. **Draft the stories** in dependency order. Each story carries:
   - Id and title.
   - **Primary seat** — one role from the roster (`gameplay-programmer`,
     `engine-specialist-unity`, `game-designer`, `artist-2d`,
     `audio-designer`, `narrative-designer`, `qa-tester`, or a lead
     where the work is genuinely lead-shaped).
   - **Domain grant** — the paths this story may write. Anything
     outside the grant is another story or a `producer` delegation.
   - **Artifacts-in** — named files, sections, or assets the work
     starts from; each must exist (`artifact-exists`) before the story
     can be ready.
   - **Artifacts-out** — named deliverables, including, for any story
     that changes something the player can see, the run-and-observe
     evidence (a retained screenshot) as a required artifact-out.
   - **Acceptance** — observable criteria only: what can be seen, run,
     or measured when the story is done. Cite the GDD's acceptance
     evidence for the parent system.
   - **Checks** — the deterministic checks closure will run:
     `tests-pass`, `build-clean`, `evidence-present`, `domain-grant`,
     as applicable.
   - **Gate references** — `story-ready` now; `code-review`,
     `test-coverage`, `art-direction` at execution/closure as the
     work's nature requires.
   - **Dependencies** — stories or decisions that must land first.
3. **Apply the sizing rule** to every draft; split failures before
   gating, and say which stories were splits.
4. **Run `story-ready`** per story (batch rulings allowed when the
   stories are homogeneous). Stories that fail return with the named
   deficiency — missing artifact-in, unobservable acceptance,
   oversized scope — and are fixed or deferred, never waved through.
5. **Write and record.** Story files plus the epic's story index;
   statuses (ready / deferred / blocked) in the state file.

## Outputs

- Story files in the shape above, each independently executable by
  `local-studio-dev-story`.
- An updated story index and state-file statuses.

## Gates

- `story-ready` — reviewer seat: `producer`, via
  `local-studio-gate-check`; deterministic layer includes
  `artifact-exists` on every artifact-in. Under `solo` process weight
  the deterministic layer alone confers readiness and the judgment
  layer is recorded NOT ASSESSED.

## Failure behavior

- Acceptance criteria come out as "works correctly": rewrite until
  observable, or the story is not ready. This is the skill's core
  refusal.
- An artifact-in does not exist: the story is blocked, not ready;
  record the blocker and which story or decision unblocks it.
- The epic decomposes into far more stories than its acceptance
  shape implied: that is scope evidence. Report it to `producer` and
  let the `scope` gate re-open rather than absorbing the growth here.
