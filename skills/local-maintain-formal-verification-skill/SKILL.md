---
name: local-maintain-formal-verification-skill
description: "Bring a formal check back in line with code that changed without it: find the commits that touched verified code, update the model, harness, or properties from the code, rerun, prove the updated check can still fail, and say whether each failure is drift in the verification or a bug in the code. Use after merges or refactors that touched verified code, when a verify skill's sync commit is behind HEAD, or when asked whether a model is still true to the code."
license: MIT
metadata:
  content_label: sfw
---

# Maintain a Formal Verification Skill

A formal check proves a property of what it describes. When the code
moves and the description does not, the check can keep passing about
code that no longer exists. That pass looks like a proof, so it is the
dangerous case. This skill is the upkeep loop for a verify skill made
with `local-create-formal-verification-skill`, or for any skill that
runs a model checker, prover, or code verifier against named code.

The generated verify skill handles a change made while using it. This
skill handles the changes that skipped it: merges, edits by other
lanes, and drift across many commits.

## Outcomes

Give every check exactly one headline outcome:

| Outcome | Meaning |
| --- | --- |
| in sync | Nothing since the sync commit alters what the check describes, and it passes |
| updated | The code changed, the check now describes the new code, and it passes |
| bug | The check describes the current code, and the code breaks the property |
| blocked | The check could not be aligned or could not run; say exactly why |

A check can be updated and then bug. Report both.

## Edit scope

Edit only the verification: models, harnesses, property files, and the
verify skill. Never edit product code here unless the user asks. Never
weaken a property or a model to turn a failure into a pass.

## Pass

1. **Find the checks.** For each, collect the property, the covered
   files and functions, the bounds and assumptions, the rerun command,
   and the sync commit. No verify skill: stop and point at
   `local-create-formal-verification-skill`. No sync commit recorded:
   use the last commit that changed the verification files, and say so.
2. **Run it untouched.** Record the result. A pass means the old
   description still holds, not that the code is right. A failure may
   be drift or a bug; do not decide before step 5.
3. **Read every change to covered code** from the sync commit to the
   commit under check. Follow covered functions that were renamed,
   split, or moved. Look for new code that reaches the same guarded
   state. Put each change in one class:
   - **No effect.** Judge this against the model, not the commit message.
   - **Description is stale.** One indivisible step is now two, a
     branch or check moved, a new path reaches the state, a range changed.
   - **Promise changed on purpose.** Cite the evidence: a doc comment,
     a test, a changelog, a ruling, or the commit message.
   - **Promise may be broken.** The code changed and nothing says the
     promise did. A failure that follows is a bug candidate.
4. **Update from the code, not from the result.** Write the update
   before rerunning. Each changed part points at code a reviewer can
   open, and one indivisible step in the code stays one step in the
   model. Change a property only for a promise changed on purpose, and
   record the old wording, the new wording, and the evidence. Keep the
   bounds; if one must shrink, report it.
5. **Rerun and judge.**
   - **Pass:** prove it can still fail. Break the new code the way the
     property guards against, confirm the check catches it, then
     restore. Break only a scratch copy or a clean tree you can restore
     exactly (`local-git-wip-guard`).
   - **Fail:** replay the counterexample against the real code step by
     step. A step that cannot happen means the model is wrong: fix it
     and say what was wrong. If every step can happen, it is a bug:
     name the commit that introduced it and state the harm in one
     sentence. A cheap reproduction goes in the report, not the product.
6. **Update the verify skill:** coverage, command, bounds, assumptions,
   and the sync commit. Set the sync commit to the commit you checked.
   Never move it for a blocked check. Then follow the verify skill once
   as the next agent would.

## Report

For each check: the outcome and the commits read; what changed in the
verification and why; the rerun result with tool version, bound, and
exit status; the break that shows it can still fail; each bug as steps
in the code's words; and what stays uncovered, including new code that
should be covered. If a check passed before the update and fails after,
say outright that the old pass was on a stale description.

Keep verification updates in their own change, apart from any product
fix. Committing follows the repo's and the Owner's rules, not this skill.

## Validation

- `bespoke skill-verify` and `bespoke adapt-verify` results are in the
  lane record named below.
- Not done: no agent has been observed with and without this skill, so
  it is unrated under `local-skill-trust` and untested in the sense of
  `local-writing-skills`.

## Provenance

Rewritten 2026-12-17 for the estate from `cursor/plugins`
(https://github.com/cursor/plugins),
`pstack/skills/maintain-formal-verification-skill`, read at commit
21fd23b108e61ccfbc99f48a07a3168dbec8e052. MIT License, Copyright (c)
2026 Lauren Tan.
Lane record: `~/.local/share/claude/skills-deep-pass-20261217/RECORD.md`,
for the hatch record pstack-review-20261217.

Estate changes: the break test is bound to `local-git-wip-guard`;
rulings count as evidence that a promise changed; numbers cite the run;
the manual-only flag is dropped because estate skills are found by
description; commit authority stays with the repo and the Owner.
