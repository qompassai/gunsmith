---
name: local-writing-plans
description: >-
  Write an implementation plan for an implementer with no context — a
  fresh lane worker, a future session after compaction, or the Owner himself
  working by hand — from a spec or requirements for a multi-step task,
  before touching code. Map the file structure first, right-size tasks
  to the smallest unit with its own test cycle and a reviewer's gate,
  give each task exact Files and Interfaces and checkbox steps with
  exact commands and expected outputs, name the Review Focus the spec
  implies but no task yet exercises, and self-review for coverage and
  proportion. Use whenever a spec, design, or commissioned multi-step
  task needs a plan or lane brief in this estate.
license: MIT
metadata:
  content_label: sfw
---

# Writing Plans

## Purpose

One job: make a plan carry every decision the implementer cannot make
alone, and nothing else. The implementer — a fresh lane, a future
session, or the Owner by hand, per the dual-usability doctrine — is assumed
to write idiomatic code in the project's language once they know the
exact interface and the exact test. What they cannot know is what was
decided: which files, which names and signatures, which values from
the spec, which tests prove each task. Document those.

This codifies the estate's lane-brief practice into one pick-up-able
format. It binds to standing law rather than replacing any of it:
Tiger Style bounds (safety > performance > developer experience,
explicit contracts, bounded work, no hidden behaviour), the verifier
clause, the canon pin where generation or editing is involved, the
bloch clause, and the D-1304 push boundary. Estate skills are
playbooks under law, not law themselves — nothing in this skill
creates an authorisation the task did not already carry.

## Where the plan lives

The plan lives with the lane or workdir of record — the brief, record,
or plan file that lane already keeps — never in
`docs/superpowers/plans/` or any other foreign default path. If the
work has no workdir yet, creating one under the estate's normal homes
(named lane workdirs, primo local mirrors under `~/.GH/<org>/<repo>`
for GitHub work) is part of the first task, not a side effect of
writing the plan.

## Scope check

If the spec covers multiple independent subsystems, say so before
planning and split it: one plan per subsystem, each producing working,
testable software on its own. A plan that silently spans independent
subsystems produces tasks no reviewer can gate independently.

## File structure first

Before defining tasks, map which files will be created or modified
and what each one is responsible for. This is where decomposition
decisions get locked in.

- Design units with clear boundaries and well-defined interfaces.
  Each file has one clear responsibility.
- You reason best about code you can hold in context at once, and
  edits are more reliable when files are focused. Prefer smaller,
  focused files over large ones that do too much.
- Files that change together live together. Split by responsibility,
  not by technical layer.
- In existing codebases, follow established patterns. Do not
  unilaterally restructure a codebase that uses large files — but if
  a file the plan modifies has grown unwieldy, including a split in
  the plan is reasonable.

This structure informs the task decomposition. Each task produces
self-contained changes that make sense independently.

## Task right-sizing

A task is the smallest unit that carries its own test cycle and is
worth a fresh reviewer's gate. When drawing task boundaries: fold
setup, configuration, scaffolding, and documentation steps into the
task whose deliverable needs them; split only where a reviewer could
meaningfully reject one task while approving its neighbour. Each task
ends with an independently testable deliverable.

## Step granularity

Each step is one action with a checkable result:

- "Write the failing test" — step
- "Run it to make sure it fails" — step
- "Implement the minimal code to make the test pass" — step
- "Run the tests and make sure they pass" — step
- "Record the gate outcome" — step

## Plan document header

Every plan starts with this header. The upstream fields are kept;
the estate clauses are added — a plan without them is not an estate
brief, however good its tasks are.

```markdown
# [Feature Name] Implementation Plan

**Goal:** [One sentence describing what this builds]

**Architecture:** [2–3 sentences about approach]

**Tech Stack:** [Key technologies / libraries]

**Spec:** [path to the spec / design doc this plan implements — the
plan argues from the spec, so the spec travels with it; executors
read both]

**Origin / content label (bloch):** origin_lane: [lane of origin] ·
content_label: [sfw | nsfw | unclassified — unclassified NTRanch-origin
defaults to nsfw; NSFW-pure material never crosses to qompassai]

**Verifier:** [named verifier for this lane — the theodolite session,
a CPU reference + route suite, corpus ground truth, the other build's
outputs, the read-back tool, the Owner's eye/ear where that is the
gate. A plan that cannot name its verifier has an UNVERIFIED gate by
construction and says so here.]

**Canon pin:** [hash of the canon sources this plan works from —
required where generation or editing is involved; omit only by
stating that no generation/editing is involved. A ruling made after
the pin does not silently supersede in-flight work; it becomes a
named re-run decision in the record.]

**Push boundary (D-1304):** No push or merge without per-push Owner
confirmation naming the exact files and content. This plan authorises
work in the working tree only, except where a standing exception or a
consumed one-time authorisation is named here with its exact scope.

**Global Constraints:**

[The spec's project-wide requirements — version floors, dependency
limits, naming and copy rules, platform requirements — one line each,
with exact values copied verbatim from the spec. Every task's
requirements implicitly include this section. Tiger Style bounds
(safety > performance > developer experience, explicit contracts,
bounded work) belong here when the spec does not already state them.]

## Review Focus

[The five input classes or failure modes the spec implies but no
task's tests exercise that are most likely to bite a person using
this software — one line each, naming the input or condition and the
behaviour a reasonable person would expect, most likely first. The
spec is a vision document: it says what the software must do, not
everything it will meet, and its silence on an input is not
permission for that input to break the program. Write the list here,
once, with the spec in front of you. Then, for each line, add the
test that pins it to the task that owns the code, in that task's own
step style.]

---
```

### Review Focus and the 50/50 split

Review Focus is the planning-time twin of the estate's 50/50
validation / adversarial test split. Validation tests prove the spec's
promised behaviour; the Review Focus list is where the adversarial
half is planned — the inputs, conditions, and failure modes the spec
implies but does not promise, which a hostile or merely careless
world will supply anyway. A plan whose tests are all validation has
planned only half its test cycle, and the self-review below treats
that as a gap, not a style choice.

## Task structure

````markdown
### Task N: [Component Name]

**Files:**
- Create: `exact/path/to/file.py`
- Modify: `exact/path/to/existing.py:123-145`
- Test: `tests/exact/path/to/test.py`

**Interfaces:**
- Consumes: [what this task uses from earlier tasks — exact signatures]
- Produces: [what later tasks rely on — exact function names, parameter
  and return types. A task's implementer sees only their own task; this
  block is how they learn the names and types neighbouring tasks use.]

- [ ] **Step 1: Write the failing test**

```python
def test_specific_behavior():
    result = function(input)
    assert result == expected
```

- [ ] **Step 2: Run test to verify it fails**

Run: `pytest tests/path/test.py::test_name -v`
Expected: FAIL with "function not defined"

- [ ] **Step 3: Implement `function(input: InputType) -> ResultType` in `exact/path/to/file.py`**

One line on the approach when the signature and the test leave a choice
(which library call, which data structure); a code block only for an
algorithm they do not determine.

- [ ] **Step 4: Run test to verify it passes**

Run: `pytest tests/path/test.py::test_name -v`
Expected: PASS

- [ ] **Step 5: Record the gate**

Record the gate and its positive control as TRIPPED, HELD-UNTESTED,
or NOT RUN, with evidence, per the verifier clause. A commit step
belongs here only where the task's commission includes one, with the
exact pathspec named; a commit never implies a push (D-1304 above).
````

## What a step contains

A step is done when the implementer can write exactly one reasonable
thing from it. That is the whole requirement: unambiguous, not
complete. Each kind of step carries what makes it unambiguous and
nothing more:

- **A test step:** the test's name and its assertions, as code, with
  the spec's exact values in them.
- **A code step:** the exact signature (name, parameters, return
  type), the file it lives in, and the specific values the spec pins.
  The implementer writes the body. A body appears only for an
  algorithm the signature and tests do not determine, or for exact
  copy the spec fixes.
- **A verification step:** the command to run and the output that
  means it passed.
- **A reference to another task:** that task's Interfaces block says
  what to use; the plan does not repeat that task's code.

A plan is the set of decisions the implementer cannot make alone. A
plan longer than the code it describes has written the code instead.
Lines that decide nothing ("TBD", "handle edge cases", "add
appropriate validation", "write tests for the above", a type or
function no task defines) are the opposite failure, and the
self-review catches both.

## Verifier clause, per task

Every gate a task claims ships a positive control the verifier must
catch — a planted error, a known-bad input, or a marker proving the
claimed path ran. A clean result without its control in the same
session is UNVERIFIED, not PASS. Anything countable is counted
mechanically (parser, hash, diff, server counter) against ground
truth, never by the implementer's own tally or summary. The
implementer proposes; the named verifier (header) accepts — run
output is evidence, not a verdict. Every gate and guard is recorded
as TRIPPED, HELD-UNTESTED, or NOT RUN with its evidence; an
environmental shortfall is recorded as environmental, never waived,
and a claim the measurement contradicts is corrected in the record
that carried it.

Where a surface has no test-first route at all — Blender and art
lanes gated by visual / verdict-pack doctrine, audio by the Owner's
ear — the task says so and names that gate instead of inventing a
unit test. The verifier clause still applies: positive control,
mechanical counting where counting is possible, honest NOT RUN
where it is not.

## Self-review

After writing the complete plan, look at the spec with fresh eyes and
check the plan against it. This is a checklist you run yourself — not
a subagent dispatch.

1. **Spec coverage:** Skim each section / requirement in the spec.
   Can you point to a task that implements it? List any gaps.
2. **Step scan:** Every step must let the implementer write exactly
   one reasonable thing, and no step may carry more than that: a line
   that decides nothing is a gap, a function body the signature and
   tests already determine is a transcript. Fix both.
3. **Type consistency:** Do the types, method signatures, and
   property names used in later tasks match what earlier tasks
   defined? A function called `clearLayers()` in Task 3 but
   `clearFullLayers()` in Task 7 is a bug.
4. **Review Focus coverage:** For each input class or failure mode
   the spec implies, is there a task whose tests exercise it? The
   five uncovered ones most likely to bite a person go in the Review
   Focus section, and each line there gets its test added to the
   owning task. An empty section means you checked and found none,
   not that you skipped the check.
5. **Proportion:** Compare the plan's length to the spec's. A plan
   several times longer than the spec it implements is a transcript
   of the program, not a plan. If code blocks are most of the
   document, replace bodies with signatures, test names and
   assertions, and check that each step is still unambiguous.
6. **Estate clauses:** Header complete — bloch origin_lane and
   content_label present, verifier named (or UNVERIFIED stated),
   canon pin present where generation/editing is involved, push
   boundary stated, Global Constraints copied verbatim from the spec
   rather than paraphrased.

If you find issues, fix them inline. No need to re-review — just fix
and move on. If you find a spec requirement with no task, add the
task.

## Handoff

After saving and self-reviewing the plan, link it for Pax / the Owner
to read and ask for review of the plan itself: does it capture what
was commissioned?

There is no mandatory execution-method menu and no compulsory
sub-skill chain. How the plan is executed — inline by Pax, fanned out
to lanes under D-1074, worked by hand by the Owner — is Pax's / the
Owner's call per standing doctrine, made per plan from its shape
(how much the tasks depend on each other's interfaces, how many there
are, what a shipped mistake would cost), not a choice this skill
imposes or a chain (brainstorming → writing-plans → execution) that
firing this skill triggers. If an execution method was already
supplied with the commission, preserve it and say so; do not re-ask.

## Boundaries

- **The plan authorises nothing by itself.** Scope, pushes, merges,
  purchases, and external submissions stay governed by the
  commission and standing boundaries named in the header.
- **No foreign homes.** Plans, specs, and records live in the
  workdir of record. Committing any of them is a D-1304 act, not a
  default step of planning.
- **Dual usability.** The finished plan must be executable two ways:
  to surgical precision through code (exact, deterministic,
  inspectable — the Interfaces blocks and exact commands are that
  surface) and by a human by hand (the same steps, readable without
  tooling). A plan only an agent can drive, or only a human can
  drive, is incomplete.

## Common failure modes

| Failure | Correction |
|---|---|
| Tasks defined before the file structure | Map files and responsibilities first |
| One giant task, or fragments with no test cycle | Right-size: smallest unit with its own test cycle and a reviewer's gate |
| Steps like "handle edge cases" or "write tests" | One action, exact values, a checkable result |
| Neighbouring tasks inventing each other's names | Interfaces blocks with exact consumes / produces signatures |
| All-validation test plan | Review Focus plans the adversarial half of the 50/50 split |
| Global Constraints paraphrased from memory | Copy the spec's values verbatim into the header |
| Plan longer than the code it describes | Proportion check: signatures and assertions, not bodies |
| Gate claimed on a clean run alone | Positive control in the same session, or the gate is UNVERIFIED |
| Plan saved to a default foreign path | Save it with the lane / workdir of record |
| Execution method imposed by the skill | Pax / Owner choose per plan, under standing doctrine |

## Attribution

Adapted for this estate from `writing-plans` in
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
`~/workspace/skill-library-audit-20261201/SUPERPOWERS.md` §14: the
plan's home is the lane/workdir of record, never
`docs/superpowers/plans/`; the header carries estate clauses in
addition to upstream's — bloch origin_lane + content_label, a
verifier named per lane under the verifier clause (positive controls,
TRIPPED / HELD-UNTESTED / NOT RUN), a canon pin where generation or
editing is involved, the D-1304 push boundary, and Tiger Style
bounds; Review Focus is bound explicitly to the estate's 50/50
validation/adversarial test split, and the self-review gains an
estate-clauses check beside upstream's five; the mandatory sub-skill
handoff chain and the imposed execution-method menu are dropped —
execution method is Pax's / the Owner's call per standing doctrine,
and estate skills are playbooks under law, not law. Upstream's
announce-at-start line, worktree context note, and per-task commit
step as a default are also dropped (a commit step appears only where
the commission includes one). No supporting files existed in the
upstream skill folder at the pinned commit — `SKILL.md` was its only
file — so no `references/` material is carried.
