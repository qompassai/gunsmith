# Output template — worked example

The analysis file is named `signal-<expert-slug>.md` and saved in the
user corpus's folder. One item per claim. Every quote is verbatim;
every quote carries its location. The example below is illustrative —
its quotes are real and checkable, which is the standard every run is
held to.

---

```markdown
# 10-11-2026 — Signal from Donald Knuth

Corpus: ~/workspace/night-20261026/DECISIONS.md (D-713 entry),
~/workspace/custom-skills/local-strict-clippy-burndown/SKILL.md.
Sources: `signal-from-expert/donald-knuth/` (5 pieces). Agent analysis,
not the user's words.

## 1. Premature optimization is named as the root failure mode

The user's record adopts provenance-first number checking: every
number in a gate report cites the run artifact it came from.

> "Programmers waste enormous amounts of time thinking about, or
> worrying about, the speed of noncritical parts of our programs, and
> these attempts at efficiency actually have a strong negative impact
> when debugging and maintenance are considered."

Full section: `02-structured-programming-with-go-to-statements.md:412-418`
Source: https://doi.org/10.1145/356635.356640

## 2. Gap: the corpus gates numbers, but has no rule for when a check is worth its cost

The user's corpus disciplines *claims*: "A number that cannot be
verified routes to REVIEW: it is neither passed nor false." Nothing in
the corpus weighs the cost of verification itself — no rule says when
measuring is the waste Knuth names.

> "We should forget about small efficiencies, say about 97% of the
> time: premature optimization is the root of all evil."

Full section: `02-structured-programming-with-go-to-statements.md:419-421`
Source: https://doi.org/10.1145/356635.356640

## Decisions for the user

1. **Gap (item 2) — verification cost rule.** Knuth's position would
   add a proportionality clause to D-713: verify in proportion to the
   cost of being wrong, not uniformly.
   - Adopt: add the clause to the number-checking doctrine as written.
   - Adapt: add it only for low-stakes internal reports, keep uniform
     verification for gate reports and verdicts.
   - Reject: uniform verification is the point; the cost is accepted.
   Recommendation: Adapt — gate reports are exactly where being wrong
   is expensive, and internal notes are where the waste collects.
```

---

## Filling rules

- **Header** always states the corpus files, the source folder and
  piece count, and that the analysis is the agent's words, not the
  user's.
- **Item title** is one short claim. Gap items are prefixed `Gap:`.
- **Order inside an item:** the user's words first (quoted, file
  cited), then the expert's quote in a blockquote, then the saved-file
  line range and the public source link.
- **The connection** is 1–2 lines of plain analysis between or around
  the quotes — never a substitute for them.
- **At least one Gap item is mandatory.** No gap, failed run (SKILL.md
  Rule 3).
- **Decisions section** lists every gap exactly once, with adopt /
  adapt / reject spelled out for each. A recommendation is allowed;
  a decision is not — the user rules.
- Default length is 4 items; add more only when the diff genuinely has
  more distinct claims. Padding an item to reach a count fails the
  run the same way a missing gap does.
