# Tiger Style for Verse — Failure, Transactions, and Choice (detail)

Full §§5–6 of `TIGER_STYLE_VERSE.md`. Open when shaping failure contexts, choosing `decides` vs `?type`, or reasoning about choice/determinism beyond the main summary. § references are to the main guide.

## 5. Failure and transactions

Failure is Verse's control flow, not an exception channel. An
expression denotes zero or more values; **failure is the empty
choice**. Failable expressions — `<decides>` calls written with `[…]`,
array/map indexing, casts, option unwraps with `?` — may appear
**only inside failure contexts**: `if` conditions, `for` domain
clauses, `<decides>` function bodies, `set … []` operations. If
anything inside a failure context fails, everything that context did
is rolled back — across method calls — as if it never ran: software
transactional memory as a language semantic.

- **Mutate-then-validate.** Inside a context every `set` is
  provisional, so the idiom inverts check-first style: mutate, then
  put the *validating* failable expression **last**
  (`set PlayerGold = PlayerGold - Cost; PlayerGold >= 0`). Anything
  failable after the validator extends the rollback window; nothing
  goes after it.
- **One obvious commit point.** Non-transactional actions are
  effect-barred from failure contexts because they cannot roll back:
  `Print`, `set` on a plain (non-transactional) `var`, `spawn`.
  Externally visible effects happen **after** the context succeeds,
  at a single commit point a reviewer can point at — validate →
  prepare → commit, with the compiler enforcing the middle step.
- **No silent failure.** A failure the design cares about leaves a
  deliberate trace — state, a counter, a log line *after* the commit
  point. Debugging-by-`Print` inside speculative code is the near-miss
  to fence: the print is barred, and the instinct to add it signals
  the commit point is in the wrong place.
- **`defer` is not cleanup for failed work.** Deferred blocks
  scheduled inside a context that later fails **do not execute** —
  rollback undoes the scheduling too. Must-run cleanup belongs
  outside the failable region or in the success path.
- **Writes that must survive failure leave the context.** Such an
  operation returns `logic`/`?type` (Epic style guide §4.2 exception)
  and writes unconditionally outside any failure context.

**Shape and budget of failure contexts** (Epic style guide §5,
hardened): at most **three** failable expressions on one line (two if
each is long), roughly a nine-word budget per single-line context.
Over budget, use the spaced multiline `if:`/`for:` form or extract
the chain into a named `<decides>` function — extraction is preferred
when the chain has a name (Epic's worked example turns a
five-condition `if:` into a named getter plus a one-line call site).
Use the parenthesised `if (…)` form below three conditions. **Group
dependent failures in one context**; split only when each group is
handled separately, with distinct `else` arms naming the failure
differently ("player is invulnerable" vs "can't find player — this is
a setup error"). The **`for` domain is a filter**, not a loop with a
guard: each iteration attempts the domain's failable expressions and
silently skips failures; an inner `if` re-checking them misreads the
model. **`first` is `for`'s failable sibling** — it fails when no
iteration succeeds, so it sits in a failure context or is converted
with `option{…}`. Handling only the failure case via `logic{…}`:
**convert before the `if`, not inside it** — inlining puts the
conversion back inside the failing context, where its effects roll
back after all. The two forms look equivalent and are not.

**`decides` vs `?type`** — Epic has a ruling (style guide §4.2); this
guide adopts it:

1. Getters and similar that may fail to produce a valid value:
   `<transacts><decides>` (pinned order, §11.2) returning a
   **non-option** type. The caller handles failure; failure *is* the
   signal.
2. Exception: a function that must unconditionally write to a `var`
   returns `logic`/`?type` — failure would roll the write back.
3. `?type` is for values **stored or carried**: fields, persistable
   data, values crossing a `<suspends>` boundary. `option{…}` reifies
   failure; `?` re-enters it, inside a failure context.

Supporting idioms: comparisons inside a decides context return their
left-hand side (`X > Threshold` yields `X`), which makes one-line
validators idiomatic; `not not Exp` succeeds iff `Exp` succeeds while
discarding its effects — the "would this succeed?" probe.

## 6. Choice and determinism

Choice-valued expressions are Verse's core: `e1 | e2` yields each
alternative, `fail` is the empty choice, and the calculus's rewrite
semantics is **confluent** — the formal basis for "same program, same
result" despite choice. In surface Verse, failure contexts play the
`one{…}` role (pick one value, fail if none) and `for` the `all{…}`
role (collect every value).

- **Never depend on choice order the semantics does not guarantee.**
  Choice is branching, not Prolog-style search with observable
  backtracking order. If order matters, impose it explicitly (sort,
  index) after collecting.
- **Collect with `for` when all values are needed**; a failure context
  when exactly one is. Mixing the two readings of one expression in
  one function is a review finding.
- **Evaluation is lenient** — only as far as demanded — but arguments
  may be evaluated before a call completes. Say what forces
  evaluation in hot code (§13). Never depend on an unused binding
  *not* being evaluated, nor on bindings executing in written order:
  `:=` is not assignment; bindings are unordered and mutually
  recursive. One binding, one meaning; to update state use
  `var`/`set` (§8).
