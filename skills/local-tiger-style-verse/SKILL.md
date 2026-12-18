---
name: local-tiger-style-verse
description: "Write or review Verse code in the Owner's Tiger Style: safety-first Verse standard with explicit contracts, honest effect specifiers, transactional failure discipline, bounded work, and structured concurrency. Use when writing, regenerating, refactoring, or reviewing Verse — especially UEFN creative devices and UE6 gameplay code. See references/TIGER_STYLE_VERSE.md for the full guide."
metadata:
  content_label: sfw
---

# Tiger Style Verse

## Purpose

Apply the Owner's Tiger Style standard to Verse code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_VERSE.md](references/TIGER_STYLE_VERSE.md); this
file is the operational core. When the two disagree, the full guide wins.

Verse targets are dual by Owner ruling (2026-11-23): UEFN, the shipped
target, and UE6, the announced target (Early Access targeted end of
2027). Verse has no language semver — the target is a Fortnite build
plus its API digest version.

## Workflow

1. Pin the target: record the Fortnite build and the digest versions
   (`Verse`, `UnrealEngine`, `Fortnite`) the code is verified against.
   After any Fortnite update, rebuild and re-run the in-island suite
   before trusting old results.
2. Lay the file out top-to-bottom: header, `using` block (alphabetical),
   `@editable` fields, named bound constants, `var` state, lifecycle,
   handlers, operations, helpers. One device class per `snake_case` file.
3. Declare the narrowest honest effect set on every function; validate
   `@editable` input in `OnBegin`; keep failure contexts small with the
   validator last and one obvious commit point.
4. Bound everything with named `*_MAX` constants: loops, comprehensions,
   retries, timeouts, spawned tasks, persistence payloads. The tick is
   the budget unit.
5. Review against the checklist below before calling the code done.
   There is no headless compiler, formatter, or linter for Verse —
   review and the manual UEFN build carry the gates (full guide §15).

## Operating Rules

- **Contracts first.** Every substantial operation answers: accepted and
  rejected inputs, effect set, max work per tick, state writes and their
  owner, the commit point, failure and cancellation behavior.
- **Effects are the contract.** Declare the least effect set that is
  true; widening one is an API change. A missing specifier defaults to
  roughly `<transacts>`-class effects — treat it as a smell, not a
  neutral choice. `<decides>` also carries `<transacts>` (or
  `<computes>`); `<suspends>` and `<decides>` never combine — resolve
  failure locally or convert to `?type` before any await.
- **Failure is transactional.** Inside a failure context every `set` is
  provisional: mutate-then-validate, validating failable expression
  last, nothing failable after it. `Print`, plain-`var` writes, and
  `spawn` are barred from speculative code; externally visible effects
  happen after the context succeeds, at one commit point. `defer`
  scheduled in a failing context never runs — never entrust it with
  cleanup. No silent failure: a cared-about failure leaves a trace.
- **Failure-context budget.** At most three failable expressions per
  line; group dependent failures in one context; over budget, use the
  spaced form or extract a named `<decides>` function. The `for` domain
  is a filter — never re-check its conditions with an inner `if`.
- **`decides` vs `?type`.** Fallible getters: `<transacts><decides>`
  returning a non-option type (Epic style guide §4.2). A function that
  must unconditionally write a `var` returns `logic`/`?type` instead.
  `?type` is for values stored or carried (fields, persistence, across
  `<suspends>`). Never compare an optional to a bare value; inside
  `option{…}`, comma builds a tuple, semicolon sequences.
- **Bound everything.** Named constants with units for loop and
  comprehension sizes over world collections, array/map growth, retry
  counts, `Sleep`/timeout durations, spawned task counts, persistence
  sizes. A loop whose bound cannot be named does not ship.
- **State and persistence.** One owner per piece of state; mutation at
  few obvious points. Map writes use the failable shape
  (`if (set M[K] = V) {}`). Persistable types are append-only from
  first publication — lead with a `Version` field, prefer structs,
  update by whole-value replacement, range-check before persisting
  (ints persist as 64-bit), default on missing data.
- **Concurrency by lifetime.** `sync` when all results are needed in
  source order; `race` for first-wins with a named timeout arm (losers
  cancelled, unstarted arms never run); `rush` when losers' work is
  still wanted (never directly in a loop body); `branch` for losable
  fire-and-forget; `spawn` only when work must complete regardless —
  with a written reason, an owner, and a termination argument. Spawned
  work cannot be `<decides>` (wrap it); spawned player loops re-check
  the player each iteration.
- **Determinism.** Never depend on choice order the semantics does not
  guarantee; collect with `for` when all values are needed. Bindings
  are unordered — `:=` is not assignment; one binding, one meaning.
- **Names and format.** Types are `lower_snake_case`; interfaces are
  adjectives; everything else PascalCase; `IsX`/`OnX`/`Event` postfix
  per Epic; no decoration (no `thing_type`, no `_t`, no `Async`).
  Specifiers in digest order (guide §11.2). Four spaces, never tabs;
  loose colon spacing (`Name: type`); attributes on their own line;
  `using` sorted alphabetically; no dot-space notation.
- **Digests are read-only truth.** Never edit, commit, or copy
  declarations out of digest files; their signatures are the API
  contract. Folders are modules and paths are unversioned — moving a
  folder is an API break.
- **Head-only features are not shipped features.** The Book of Verse
  tracks dev-head: live variables and `task.Cancel()` are documented
  but unreleased. Do not design shipped code on them.

## Output Contract

Verse you produce for the Owner must: name its Fortnite/digest target, carry
the narrowest honest effect set on every function, keep failure contexts
within budget with a single commit point, bound all loops/tasks/payloads
with named constants, validate `@editable` input at `OnBegin`, follow
the naming and specifier-order pins, keep persistable shapes
append-only-safe, and pass the review checklist. It must also state
plainly that no headless gate compiled it — Build Verse Code in UEFN
plus the in-island suite are the verification, and both are manual.

## Review Checklist

- [ ] Fortnite build + digest versions recorded; nothing relies on head-only features.
- [ ] Effect sets narrowest and honest; no missing specifiers; no `<suspends>`+`<decides>`.
- [ ] Failure contexts within budget, validators last, one commit point, no barred actions inside.
- [ ] `decides` vs `?type` follows the §5 decision procedure of the full guide.
- [ ] All loops, retries, tasks, and payloads bounded by named constants.
- [ ] Persistable shapes append-only-safe, `Version`-led, whole-value updated.
- [ ] Concurrency chosen by lifetime; every `race` has a timeout; every `spawn` justified.
- [ ] `@editable` input validated; types `lower_snake_case`; specifier order is digest order.
- [ ] Tests split half validation / half adversarial, evidence (build/digest/date) recorded.
