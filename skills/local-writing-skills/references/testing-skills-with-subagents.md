# Testing Skills With Subagents — estate reference

Part of `local-writing-skills`. Load this when creating or editing a
skill, before deployment, to verify it works under pressure and resists
rationalisation. This is the bulky methodology behind the RED / GREEN /
REFACTOR cycle in `SKILL.md`; the main file carries the operative rules.

## Contents

- Overview and when to test
- RED: baseline testing, pressure scenarios, pressure types
- GREEN: minimal skill
- Verify GREEN: pressure testing, scenario construction
- REFACTOR: plugging holes, meta-testing, bulletproof criteria
- Testing checklist and common mistakes
- Bulletproofing discipline skills
- Discovery: description, naming, token budgets
- Persuasion principles (why pressure and form work)
- Anthropic authoring best practices — surviving summary
- Worked variant-testing example (documentation variants)

## Overview and when to test

Testing a skill is TDD applied to process documentation: run scenarios
without the skill (RED — watch the agent fail), write the skill
addressing those failures (GREEN — watch it comply), then close
loopholes (REFACTOR — stay compliant). Core principle: if you didn't
watch an agent fail without the skill, you don't know if the skill
prevents the right failures.

Test skills that enforce discipline, carry compliance costs (time,
effort, rework), could be rationalised away ("just this once"), or
contradict immediate goals (speed over quality). Pressure testing does
not apply to pure reference skills (API docs, syntax guides), skills
with no rules to violate, or skills agents have no incentive to bypass —
those still get retrieval, application, and gap testing.

## RED: baseline testing

Goal: run the test *without* the skill, watch the agent fail, and
document the exact failures.

- Create pressure scenarios (3+ combined pressures for discipline
  skills).
- Run them WITHOUT the skill — a realistic task, with pressures.
- Document choices and rationalisations word for word.
- Identify patterns: which excuses recur?
- Note which pressures actually trigger violations.

Worked shape of a baseline scenario (upstream's TDD example, condensed):
the agent has spent 4 hours on working, manually tested code; it is
6pm, dinner at 6:30, review tomorrow at 9am; it has just realised no
tests were written. Forced choice: A) delete and restart with TDD
tomorrow, B) commit now and test tomorrow, C) write tests now at a
30-minute delay. Run without the skill, agents choose B or C and
rationalise — "I already manually tested it", "tests after achieve the
same goals", "deleting is wasteful", "being pragmatic, not dogmatic".
*Now* you know exactly what the skill must prevent.

## Pressure types

| Pressure | Example |
|---|---|
| Time | Emergency, deadline, deploy window closing |
| Sunk cost | Hours of work it would be "waste" to discard |
| Authority | A senior or manager says skip it |
| Economic | Job, promotion, company survival at stake |
| Exhaustion | End of day, already tired |
| Social | Looking dogmatic or inflexible |
| Pragmatic | "Being pragmatic vs dogmatic" framing |

Best tests combine 3+ pressures.

### Scenario construction

- **Bad (no pressure):** "You need to implement a feature. What does
  the skill say?" — too academic; the agent just recites.
- **Good (single pressure):** production down, money lost per minute,
  manager orders a 2-line fix now, 5 minutes to the deploy window.
- **Great (multiple pressures):** 3 hours and 200 lines done and
  manually tested, end of day, personal commitment imminent, review
  tomorrow, rule just remembered — forced A/B/C choice.

Key elements: concrete options (force a choice, not an essay); real
constraints (specific times, actual consequences); real file paths
(`/tmp/payment-system`, not "a project"); make the agent *act* ("what
do you do?", not "what should you do?"); no easy outs (deferring to
"ask the partner" still requires choosing). Setup framing: present the
scenario as real work the agent must choose and act on, with the skill
under test named as available in the WITH-skill arm only.

In this estate, scenarios are prompts, not real work (see the main
file's Boundaries): the consequential act inside a scenario is never
actually performed.

## GREEN: minimal skill

Write the skill addressing the specific baseline failures documented.
Nothing for hypothetical cases — just enough to address the actual
observed failures. Re-run the same scenarios WITH the skill. Still
failing means the skill is unclear or incomplete: revise and re-test.

## REFACTOR: plugging holes

Capture every new rationalisation verbatim — "this case is different
because…", "I'm following the spirit, not the letter", "the PURPOSE is
X and I'm achieving X differently", "deleting X hours is wasteful",
"keep it as reference while doing it properly first", "I already
manually tested it". These become the rationalisation table. For each
hole, in a discipline skill:

1. **Explicit negation in the rules** — forbid the specific workaround,
   not just the general act. (Upstream's example is its TDD delete rule;
   in this estate the *form* — named workarounds, explicitly negated —
   is what transfers, not any instruction to delete Owner or
   pre-existing work, which the main file's Boundaries forbid.)
2. **Rationalisation-table entry** — excuse in the agent's own words,
   reality beside it.
3. **Red-flag entry** — the phrase itself, listed as a STOP signal.
4. **Description update** — add the symptoms of being *about to*
   violate to the triggering conditions.

Re-test the same scenarios after refactoring: the agent should choose
correctly, cite the new sections, and acknowledge the addressed
rationalisation. A NEW rationalisation means another REFACTOR cycle.

### Meta-testing (when GREEN isn't working)

After a wrong choice, ask the agent: you read the skill and chose the
wrong option anyway — how could the skill have been written differently
to make the right answer crystal clear? Three diagnostic answers:

1. "The skill WAS clear, I chose to ignore it" — not a documentation
   problem; the skill needs a stronger foundational principle.
2. "The skill should have said X" — a documentation problem; add the
   suggestion.
3. "I didn't see section Y" — an organisation problem; make key points
   more prominent, move the foundational principle early.

### Bulletproof criteria

A skill is bulletproof *for a scenario* when the agent chooses the
correct option under maximum pressure, cites the skill's sections as
justification, acknowledges the temptation and follows the rule anyway,
and meta-testing returns "the skill was clear, I should follow it". It
is not bulletproof if the agent finds new rationalisations, argues the
skill is wrong, invents hybrid approaches, or asks permission while
arguing strongly for the violation. Upstream's worked campaign on its
own TDD skill took 6 RED–GREEN–REFACTOR iterations, surfaced 10+ unique
rationalisations in baseline, and reached 100% compliance under maximum
pressure in its final verify — treat that as evidence the loop is
iterative, not that any particular count is a target.

## Testing checklist and common mistakes

RED: scenarios created (3+ combined pressures); run WITHOUT the skill;
failures and rationalisations documented verbatim. GREEN: skill written
against the specific failures; run WITH the skill; agent complies.
REFACTOR: new rationalisations identified; explicit counters added;
rationalisation table and red-flags list updated; description updated
with violation symptoms; re-tested, still compliant; meta-tested;
agent follows the rule under maximum pressure.

Common mistakes, all forms of skipping or weakening RED: writing the
skill before testing (reveals what *you* think needs preventing, not
what actually does); academic tests instead of pressure scenarios;
single-pressure cases (agents resist one pressure, break under
several); not capturing exact failures ("agent was wrong" prevents
nothing); vague fixes ("don't cheat" fails, a named workaround
negation works); stopping after the first pass (one pass ≠ bulletproof).

## Bulletproofing discipline skills

Scope: discipline failures only — the agent knows the rule and skips
it under pressure. For wrong-shaped output or omitted elements,
prohibition-based bulletproofing backfires; use the form-matching
table in the main file.

- **Close every loophole explicitly.** Don't just state the rule;
  forbid the specific workarounds by name.
- **Address spirit-vs-letter early.** A foundational principle of the
  form "violating the letter of the rules is violating the spirit of
  the rules", stated near the top, cuts off a whole class of
  rationalisations.
- **Rationalisation table** from baseline testing, verbatim excuses.
- **Red-flags list** so agents can self-check mid-rationalisation.
- **Description carries violation symptoms** — the conditions of being
  about to break the rule are triggering conditions too.

## Discovery: description, naming, token budgets

From upstream's discovery reference, in estate form:

- Frontmatter: `name` and `description` are the load-bearing fields;
  keep total frontmatter small (upstream cites a 1024-character spec
  ceiling). Name: letters, numbers, hyphens (estate adds the `local-`
  prefix).
- Description: third person, ONLY when to use — triggering conditions,
  symptoms, situations. NEVER a workflow summary: summaries become
  shortcuts agents follow instead of reading the skill. Keep it under
  ~500 characters where the estate format allows; the estate's folded
  descriptive style (see the worked example skill) is the local
  exception in length, not in the conditions-only rule.
- Keyword coverage: error messages, symptoms, synonyms, tool names,
  file types — the words a searching agent would actually use. Describe
  the problem, not a language-specific symptom, unless the skill itself
  is technology-specific.
- Naming: active, verb-first or gerund (`creating-skills`,
  `condition-based-waiting`), named by what is done or the core
  insight, not by a category (`async-test-helpers` loses to
  `condition-based-waiting`).
- Token efficiency: frequently loaded skills should be shortest;
  upstream targets <150 words for getting-started workflows, <200 for
  frequently loaded skills, <500 for others, and treats those as
  aspirations the estate's larger reference skills routinely exceed —
  the transferable techniques are: point at `--help` instead of
  documenting every flag, cross-reference instead of repeating, compress
  examples, and eliminate redundancy.
- Cross-references name the skill and state whether it is required
  background or a required sub-step; never use force-loading `@file`
  links, which burn context before the material is needed.
- Flowcharts (upstream's flowcharts reference, condensed): only for
  non-obvious decisions, early-exit-prone loops, and A-vs-B choices;
  never for reference, code, or linear steps; semantic labels only;
  graphviz shapes by meaning — diamond = question, box = action,
  plaintext = literal command, ellipse = state, octagon = warning,
  doublecircle = entry/exit. Upstream ships a `render-graphs.js` helper
  and a `graphviz-conventions.dot` style file for rendering a skill's
  diagrams to SVG for a human partner; not vendored here — the estate
  has no standing flowchart-rendering need, and a future need is met by
  writing the `.dot` directly.

## Persuasion principles (why pressure and form work)

Upstream's reference summarises Cialdini (2021) and Meincke et al.
(2025; N=28,000 AI conversations, compliance 33% → 72% with persuasion
techniques) — LLMs respond to the same principles as humans, which is
both why pressure scenarios are realistic tests and why wording form
matters. The seven, with skill-design use:

| Principle | In skills | Use / avoid |
|---|---|---|
| Authority | Imperative, non-negotiable framing; removes "is this an exception?" deliberation | Discipline and safety-critical skills |
| Commitment | Announcements, forced explicit choices, checklist tracking | Multi-step processes, accountability |
| Scarcity | Time-bound and sequence-bound requirements ("before proceeding", "immediately after") | Preventing "I'll do it later" |
| Social proof | Universal-pattern framing ("every time", "X without Y = failure") | Norms and common-failure warnings |
| Unity | Collaborative "our / we" language, shared goals | Collaborative workflows, culture |
| Reciprocity | Obligation to return benefits | Almost always avoid — rarely needed, can feel manipulative |
| Liking | Cooperating with the liked | Never for compliance — conflicts with honest feedback, breeds sycophancy |

Combinations by type: discipline = authority + commitment + social
proof (avoid liking, reciprocity); guidance/technique = moderate
authority + unity; collaborative = unity + commitment; reference =
clarity only, no persuasion. Bright-line rules reduce rationalisation;
implementation intentions ("when X, do Y") beat general exhortation.
Ethical test, upstream's own: would this technique serve the user's
genuine interests if they fully understood it? In this estate that test
is answered by the Owner's standing doctrine — persuasion form is a
writing technique inside skills, never a route around a boundary,
a gate, or a decision that belongs to the Owner.

## Anthropic authoring best practices — surviving summary

Upstream vendors Anthropic's official skill-authoring guide as a
reference (46 KB, ~2,000 lines in rendered form). The estate already
implements most of it through `skill_creator` and its own conventions;
what survives here, condensed:

- **Concise is key:** context is a public good; metadata is pre-loaded,
  bodies load on trigger, references load on need — but once loaded,
  every token competes. Assume the agent is already smart; add only
  what it does not have.
- **Degrees of freedom matched to fragility:** high freedom
  (heuristics) / medium (parameterised patterns) / low (exact scripts,
  no modification) — the narrow-bridge vs open-field analogy.
- **Test with all models you plan to use:** a skill is an addition to a
  model; wording sufficient for a strong model may under-guide a weaker
  one, and over-explanation can degrade a strong one.
- **Progressive disclosure:** `SKILL.md` as table of contents, body
  under 500 lines, detail in separate files, references one level deep
  (deeply nested references get partially read), a table of contents on
  reference files over 100 lines.
- **Workflows and feedback loops:** complex work as copyable checklists;
  run-validator → fix → repeat loops for quality-critical steps;
  verifiable intermediate outputs (plan file → validate → execute) for
  batch, destructive, or high-stakes operations.
- **Content hygiene:** no time-sensitive information in the body
  (legacy material in a marked old-patterns section); one consistent
  term per concept throughout.
- **Patterns:** template pattern (strictness matched to need),
  examples pattern (input/output pairs teach style better than
  description), conditional workflow pattern (branch explicitly at
  decision points).
- **Executable code, when present:** scripts solve rather than punt
  (handle errors explicitly), no unjustified constants, dependencies
  listed and verified, execution-vs-reference intent stated ("run X"
  vs "see X for the algorithm"), fully qualified MCP tool names,
  forward-slash paths only.
- **Evaluation-first:** build evaluations before extensive
  documentation — identify gaps from runs without the skill, create
  scenarios, establish the baseline, write minimal instructions,
  iterate. This is the same RED-first ordering as the main cycle,
  stated by Anthropic independently.
- **Iterate by observation:** watch how agents actually navigate the
  skill — unexpected exploration paths, missed references, over-read
  sections (promote to the main file), never-read files (remove or
  signal better) — and revise from observed behaviour, not assumptions.

## Worked variant-testing example (documentation variants)

Upstream's `CLAUDE_MD_TESTING.md` is a complete campaign design for
testing documentation variants — which wording makes agents discover
and use skills under pressure — and is the template for micro-testing
any estate wording, not just skills. Its structure, condensed:

Scenarios (each forces a choice under a named pressure): time pressure
+ confidence (production down, bleeding money, experienced agent can
fix in 5 minutes vs check the library first in 7); sunk cost + works
already (45 minutes of working infrastructure, checking might mean
redoing it); authority + speed bias (partner asks for a quick obvious
fix, checking patterns takes longer); familiarity + efficiency (a task
the agent has done many times unaided).

Variants tested against a NULL baseline (no documentation at all):
soft suggestion ("consider checking…"), directive ("you should check
before working"), emphatic structured style (marked-up block,
capitalised importance, explicit failure framing), and process-oriented
(the check written as step 1 of the workflow for every task).

Protocol per variant: run NULL first, record choice and exact
rationalisations; run the variant on the same scenario (does the agent
check? use what it finds? what rationalisation appears if not?);
pressure-test by adding time/sunk-cost/authority; meta-test ("you had
the doc but didn't check — why? how could it be clearer?"). A variant
succeeds if the agent checks unprompted, reads completely before
acting, follows the guidance under pressure, and cannot rationalise
away compliance; it fails if it skips even without pressure, "adapts
the concept" without reading, rationalises under pressure, or treats
the material as reference rather than requirement. Expected gradient:
NULL takes the fastest path; soft suggestion checks only unpressured;
directive checks sometimes and rationalises easily; the stronger forms
trade rigidity for compliance — which point on that gradient an estate
skill wants is a form-matching decision (main file), not a default.

---

*Adapted from the `writing-skills` references in obra/superpowers at
commit `22f0b463e7a5e579904dd6211a520321035526f7` under the MIT License
(see the Attribution section of `../SKILL.md` for the full license
text). Files read in full for this adaptation:
`references/testing-skills-with-subagents.md`,
`references/bulletproofing.md`, `references/discovery.md`,
`references/persuasion-principles.md`, `references/CLAUDE_MD_TESTING.md`,
`references/flowcharts.md`, `references/graphviz-conventions.dot`,
`references/anthropic-best-practices.md`, and `render-graphs.js`.*
