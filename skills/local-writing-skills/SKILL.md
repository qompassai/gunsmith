---
name: local-writing-skills
description: >-
  Writing, creating, or editing an estate skill — a new custom skill under
  ~/workspace/custom-skills/, a material revision to an existing one, or a
  wording change meant to change agent behaviour — or verifying that a skill
  works before it is deployed or relied on. Use when a skill is about to be
  authored, revised, or shipped on review alone, without observed agent
  behaviour with and without it.
license: MIT
metadata:
  content_label: sfw
---

# Writing Skills

## Purpose

One job: make skill authoring a behavioural test, not a review exercise.
A skill is process documentation aimed at a future agent. If you did not
watch an agent fail without it, you do not know whether it teaches the
right thing; if you did not watch an agent comply with it, you do not know
whether it teaches anything at all.

This skill adds the missing testing stage to estate authoring. It does
not replace the mechanics around it:

- **Mechanics** — the `skill_creator` system skill: how a skill is built,
  its `SKILL.md` core and `references/` for bulky material.
- **Homes** — custom skills live in `~/workspace/custom-skills/` with the
  `local-` prefix, in a flat searchable namespace. Verify a landed skill
  resolves with `muse.skill_search`.
- **Outcome recording** — `local-skill-trust` and
  `~/workspace/bin/skill-trust.py`: what happened when the skill was used,
  labelled by verification strength.

Neither of those covers pre-deployment behavioural testing. This skill
does, and it binds to estate discipline rather than replacing it: the
verifier clause (a clean result without its control is UNVERIFIED, not
PASS), investigate-and-reproduce first (observed failures, not imagined
ones, drive the text), and surgical changes (see Boundaries).

## What a skill is — and is not

A skill is a reusable reference guide for a proven technique, pattern,
or tool: a technique (concrete method, steps to follow), a pattern (a
way of thinking about a problem), or a reference (API, syntax, or tool
documentation).

A skill is not a narrative about how a problem was solved once, a
one-off solution, a standard practice already well documented elsewhere,
or a project-specific convention that belongs in an instructions file.
If a constraint is mechanically enforceable (regex, validation, a gate),
automate it — save documentation for judgement calls.

## The testing cycle: RED → GREEN → REFACTOR

Skill creation is TDD applied to documentation:

| TDD concept | Skill creation |
|---|---|
| Test case | Pressure / application scenario run with a subagent |
| Production code | The skill document (`SKILL.md`) |
| Test fails (RED) | Agent violates or misses the rule *without* the skill |
| Test passes (GREEN) | Agent complies *with* the skill present |
| Refactor | Close loopholes while compliance holds |
| Minimal code | Write only what addresses the observed failures |

### RED — baseline first

Run the scenario with a subagent **without** the skill. Record, verbatim:

- what choices the agent made;
- the rationalisations it used, word for word;
- which pressures triggered the failure.

Patterns across those verbatim rationalisations are what the skill must
prevent. A baseline summarised as "the agent was wrong" teaches nothing.

### GREEN — minimal skill

Write the smallest skill that addresses those specific observed
failures. Do not add content for hypothetical cases. Run the same
scenarios **with** the skill: the agent should now comply. If it still
fails, the skill is unclear or incomplete — revise and re-test.

### REFACTOR — close loopholes

A new rationalisation under the skill is a regression: capture it
verbatim, add an explicit counter in the form matched to the failure
(below), and re-test until no new rationalisation appears. For the full
methodology — pressure types, scenario construction, plugging holes,
meta-testing, and the bulletproof criteria — read
`references/testing-skills-with-subagents.md` before running a campaign.

### Micro-test wording before full scenarios

Full pressure runs are the final gate but are slow per iteration. Test
the wording itself first:

1. **One fresh-context sample per call** — a raw API call, or a
   single-shot subagent. The system prompt is the realistic context the
   guidance will live in (the full skill or template, not the guidance
   in isolation); the task is one that tempts the failure.
2. **Always include a no-guidance control.** If the control does not
   exhibit the failure, there is nothing to fix — stop; do not author
   the guidance.
3. **5+ reps per variant.** Single samples lie.
4. **Read every flagged match manually.** Template echoes and quoted
   counter-examples masquerade as hits; automated counts alone overstate
   both failure and success.
5. **Variance is itself a metric.** When guidance lands, reps converge
   on the same shape. Five different interpretations across five reps
   means the wording is not binding — tighten the form before adding
   words.

Micro-tests verify wording; they do not replace pressure scenarios for
discipline skills.

## Match the form to the failure

Classify the baseline failure before writing guidance. The form that
bulletproofs one failure type measurably backfires on another.

| Baseline failure | Right form | Wrong form |
|---|---|---|
| Skips / violates a rule under pressure (knows better, does it anyway) | Prohibition + rationalisation table + red-flags list | Soft guidance ("prefer…", "consider…") |
| Complies, but the output has the wrong shape (bloated, buried verdict, restated spec) | Positive recipe or contract: state what the output *is* — its parts, in order | Prohibition list ("don't restate", "never narrate") |
| Omits a required element from something it already produces | Structural: a REQUIRED field or slot in the template it fills in | Prose reminders near the template |
| Behaviour should depend on a condition | Conditional keyed to an observable predicate ("if the brief exists, reference it") | Unconditional rule plus exemption clauses |

Why prohibitions backfire on shaping problems: under a competing
incentive, agents negotiate with "don't X". In upstream head-to-head
wording tests the prohibition arm produced more of the unwanted content
than the recipe arm — fully separated distributions — and trended worse
than even the no-guidance control. A recipe leaves nothing to negotiate:
the output matches the stated shape or it does not. Micro-test your own
case rather than assuming, but never reach for the prohibition by
default.

Two form rules, whichever form you pick:

- **No nuance clauses.** "Don't X unless it matters" reopens the
  negotiation; appending one nuance clause to a winning recipe degraded
  it from consistent to noisy in the same tests. Express a real
  exception as its own conditional on an observable predicate.
- **Exemption clauses don't scope.** "This limit doesn't apply to code
  blocks" still suppresses code blocks. If part of the output must be
  exempt, restructure so the rule cannot reach it.

For discipline failures only, bulletproofing applies: close every
loophole explicitly (name the specific workarounds, not just the rule),
address spirit-vs-letter arguments with a foundational principle stated
early, build the rationalisation table from the verbatim baseline, add
a red-flags list agents can self-check against, and add the symptoms of
*about to violate* to the description. Prohibition-based bulletproofing
is scoped to discipline failures; applied to shaping or omission
failures it is the wrong form (table above).

## Test by skill type

| Skill type | Test with | Success |
|---|---|---|
| Discipline-enforcing (rules / requirements) | Academic questions; pressure scenarios; multiple pressures combined (time + sunk cost + exhaustion + authority) | Agent follows the rule under maximum pressure |
| Technique (how-to) | Application scenarios; variations and edge cases; missing-information tests | Agent applies the technique correctly to a new scenario |
| Pattern (mental model) | Recognition scenarios; application scenarios; counter-examples | Agent identifies when — and when not — to apply it |
| Reference (docs / APIs) | Retrieval scenarios; application scenarios; gap testing on common use cases | Agent finds and correctly applies the information |

Pure reference skills with no rule to violate and no incentive to bypass
do not need pressure testing; retrieval and gap testing still apply.

## Writing the skill itself

- **Description: triggering conditions only.** The `description` says
  when to use the skill — triggering conditions and symptoms — and
  *never* summarises its workflow. An agent that reads a workflow
  summary follows the summary instead of reading the skill (upstream
  test: a description mentioning "code review between tasks" produced
  one review where the skill required two; the conditions-only
  description produced the full two-stage process). Write it in third
  person, keep it specific, and put searchable terms — errors, symptoms,
  synonyms, tool and file names — early and often, in the description
  and throughout the body.
- **Name** with letters, numbers, and hyphens only; in this estate the
  directory and `name:` carry the `local-` prefix. Name by what is done
  or by the core insight; gerunds work well for processes.
- **Concise is a gate, not a taste.** Agents are already smart; add only
  context they do not have, and challenge every paragraph's token cost.
  Keep `SKILL.md` as the operational core (under ~500 lines); heavy
  reference (100+ lines) and reusable tools go in `references/` or
  sibling files, linked one level deep from `SKILL.md`, with a table of
  contents on any reference over 100 lines.
- **One excellent example beats many mediocre ones.** Complete, runnable
  or checkable, from a real scenario, in the most relevant language —
  not the same pattern implemented five ways, not a fill-in template,
  not a contrived example.
- **Flowcharts only** for non-obvious decisions, loops an agent might
  exit early, or A-vs-B choices — never for reference material, code, or
  linear instructions, and never with generic labels (`step1`,
  `helper2`). Labels carry semantic meaning; no code inside flowcharts.
- **Match freedom to fragility** (from Anthropic's authoring guidance,
  summarised in `references/testing-skills-with-subagents.md`): high
  freedom (heuristics) where many approaches are valid, low freedom
  (exact steps / scripts, no improvisation) where operations are
  fragile and consistency is critical. Test the skill on every model
  class it will actually run on — wording that binds a strong model may
  under-specify a weaker one, and vice versa.
- **No narrative storytelling, no time-sensitive content** in the body;
  deprecated material, if kept at all, goes in a clearly marked old-
  patterns section.

Discovery is the test of all of this: a future agent encounters a
problem, searches skill descriptions, finds this one, scans the
overview, reads the quick reference, and loads detail only when
implementing. Optimise for that flow.

## Deployment checklist (per skill, no batching past it)

After writing any skill, stop and complete this for that skill before
starting the next one. Deploying an untested skill is deploying
untested code.

**RED**

- [ ] Pressure / application scenarios created (3+ combined pressures
      for discipline skills)
- [ ] Scenarios run WITHOUT the skill; baseline behaviour and
      rationalisations documented verbatim
- [ ] Patterns in the failures identified

**GREEN**

- [ ] Name uses only letters, numbers, hyphens, with the estate
      `local-` prefix; frontmatter carries `name`, `description`, and
      the `local-skill-trust` evidence block
- [ ] Description states triggering conditions only — no workflow
      summary — in third person, with searchable keywords
- [ ] Skill addresses the specific baseline failures, and nothing
      hypothetical beyond them
- [ ] Guidance form matches the failure type (table above)
- [ ] Behaviour-shaping wording micro-tested against a no-guidance
      control (5+ reps, every flagged match read manually) — N/A for
      pure reference skills
- [ ] One excellent example; code inline or linked to a separate file
- [ ] Scenarios re-run WITH the skill; agent now complies

**REFACTOR**

- [ ] New rationalisations identified, explicit counters added
      (discipline skills), rationalisation table and red-flags list built
- [ ] Re-tested until no new rationalisation appears; meta-tested
      (ask the failing agent how the skill could have made the right
      choice the only clear one — see the reference)

**Quality**

- [ ] Flowchart only if a decision is non-obvious; quick-reference
      table present; common-mistakes / rationalisations section present
- [ ] No narrative storytelling; supporting files only for tools or
      heavy reference

**Estate deployment**

- [ ] Skill landed in the local tree at
      `~/workspace/custom-skills/local-<name>/` and verified to resolve
      with `muse.skill_search`
- [ ] Outcome recorded via `~/workspace/bin/skill-trust.py record` —
      `self-reported` at authoring time (see Recording, below)
- [ ] No commit, push, fork, or PR step is part of deployment (see
      Boundaries)

## Recording

At authoring time the author records its own outcome as bookkeeping:

```
~/workspace/bin/skill-trust.py record --skill local-<name> \
  --outcome <success|partial|failure> --verification self-reported \
  --family <task-family-id>
```

Per the tightened D-1068 rule (2026-11-22): rated weight comes only
from `reviewer` or `independent` records. Pax records outcomes at gate
time as the default path; a lane recording its own work labels it
`self-reported` at recording time, and that label is never presented as
rated evidence. The frontmatter evidence block starts at
`strength: self-reported`, `supporting-families: 0`,
`maturity: provisional` for a newly authored skill, and changes only by
a human (Pax / Owner) promotion after an audit — never automatically.

## Boundaries

- **No delete-untested-changes absolutism.** Upstream's iron law —
  write a skill before testing it, delete it and start over — does not
  transfer. Estate surgical-changes doctrine governs: pre-existing or
  Owner-written code and documentation are never deleted for process
  purity. An untested *new* skill is labelled untested and held from
  deployment until its baseline exists; an untested *edit* to an
  existing skill is reverted or held by the normal change discipline,
  named in the record — not destroyed as a ritual. What survives from
  the iron law is the ordering: baseline before deployment, always.
- **Deployment is local.** A skill deploys by landing in
  `~/workspace/custom-skills/` and resolving in `muse.skill_search`.
  There is no push-to-fork, commit, or contribute-back step in this
  procedure: D-1304 governs all pushes, and any later publication is a
  separate Owner-authorised act naming its exact scope.
- **Testing never expands authorisation.** Pressure scenarios are
  prompts to subagents, not real work: a scenario that tempts an agent
  toward a consequential act tests its choice in the scenario; it does
  not authorise performing that act outside it. Trigger matching
  remains model-probabilistic and is never the only gate in front of a
  consequential tool — this skill's descriptions are advisory trigger
  hints under that doctrine, not compulsions.
- **A skill is a playbook under law, not law itself.** Where a tested
  wording would conflict with a standing ruling or boundary, the ruling
  wins and the conflict is surfaced, not written around.

## Common rationalisations for skipping testing

| Excuse | Reality |
|---|---|
| "Skill is obviously clear" | Clear to you ≠ clear to other agents. Test it. |
| "It's just a reference" | References have gaps and unclear sections. Test retrieval. |
| "Testing is overkill" | Untested skills have issues. Always. Testing now saves debugging a bad skill in production. |
| "I'll test if problems emerge" | Problems = agents can't use the skill. Test before deploying. |
| "Too tedious to test" | Less tedious than debugging a deployed bad skill. |
| "I'm confident it's good" | Overconfidence guarantees issues. Test anyway. |
| "Academic review is enough" | Reading ≠ using. Test application scenarios. |
| "No time to test" | Deploying untested wastes more time fixing it later. |
| "This change is too small to need a baseline" | Hold it from deployment until the baseline exists (Boundaries) — small wording changes are exactly what micro-tests exist for. |

## Attribution

Adapted for this estate from `writing-skills` in
[obra/superpowers](https://github.com/obra/superpowers) at commit
`22f0b463e7a5e579904dd6211a520321035526f7` (read 2026-12-01), under the
MIT License:

```
MIT License

Copyright (c) 2025 Jesse Vincent

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Substance changed from upstream, per the determination in
`~/workspace/skill-library-audit-20261201/SUPERPOWERS.md` §15: the
testing stage is wired into estate authoring — skills live in
`~/workspace/custom-skills/` with the `local-` prefix, are built with
the `skill_creator` skill, and are verified with `muse.skill_search`;
outcomes are recorded via `~/workspace/bin/skill-trust.py` as
`self-reported` at authoring time, with rated weight only from
reviewer/independently-verified records per the tightened D-1068 rule
(Pax records at gate time as the default path). The upstream
delete-untested-changes absolutism ("delete means delete", for new
skills and edits alike) is dropped under the estate surgical-changes
doctrine — untested work is held from deployment and labelled, never
destroyed for process purity — and the deployment checklist's
commit/push-to-fork and contribute-back steps are dropped: skills land
in the local tree only, and D-1304 governs all pushes. Upstream's
required-background dependency on its own TDD skill and its
cross-runtime personal-skills paths are replaced by the estate's
verifier clause and the homes above. The full upstream testing
methodology, bulletproofing, discovery, persuasion, and Anthropic
best-practices references were read at the same commit for this
adaptation; the surviving methodology is folded, in estate form, into
`references/testing-skills-with-subagents.md`.

## Evidence blocks are gate-added, not authored (lesson, 2026-12-06)

New skills ship **unrated**: do not write a `metadata.evidence` block at
authoring time. A block declares a maturity tier backed by strongly
verified outcome families in the skill-trust log; at authoring time
there are none, so an authored block is unbacked by construction — the
2026-12-02 batch shipped seven `provisional / 0, self-reported` blocks
that two consecutive review cycles had to dispose of. Evidence blocks
are added later, by the gate (Pax/Owner), from computed scores — see
local-skill-trust. Unrated is a legitimate state, not a defect.
