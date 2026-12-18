# Tiger Style for Verse — Types, Security, and Performance (detail)

Full §§10, 12, and 13 of `TIGER_STYLE_VERSE.md`. Open for type-shape traps, the multi-author trust boundary, or tick-budget performance work beyond the main summary. § references are to the main guide.

## 10. Types and data shapes

- **Types are first-class values**; parametric types are named `t` or
  a meaningful word (`payload`), multiple parameters get real names,
  and a `_t` suffix is never used (Epic style guide §2).
- **`?type` instead of null or sentinels.** Absence is explicit in the
  type. Two fenced traps from the Book of Verse: inside `option{…}`, a
  comma builds a *tuple* while a semicolon sequences and keeps only
  the last value (`option{1, 2}? = (1, 2)` but `option{1; 2}? = 2`);
  and comparing an optional directly to a non-optional value
  *compiles but never succeeds* — unwrap with `?` first
  (`FilledOption? = 1`, not `FilledOption = 1`).
- **A bare `logic` is not a condition.** An `if` condition must be
  able to *fail*: write the comparison (`if (Hidden = true):`) or a
  failable call (community-documented; restates the Book's failure
  rule).
- **Narrow data shapes at device boundaries.** Devices exchange
  agents, events, and editable references; validate shape and range
  where data enters, not where it is used.
- **`@editable` fields are untrusted external input** — level
  designers and players set them in the editor and in play. Validate
  in `OnBegin` (ranges, counts, non-nil device references) as at any
  trust boundary, and give an out-of-range editable a defined
  behaviour (clamp + log, or refuse to arm the device), never silent
  trust.
- **Prefer interfaces to classes where reasonable** (Epic style guide
  §6). A class implements an interface by listing it as a superclass
  and marking each method `<override>` — there is no `implements`
  keyword. Members are **private by default**, scoped as restrictively
  as the design allows (`<internal>`/`<private>` before `<public>`);
  `<public>` is a decision, not a default. Folders are modules (§3):
  directory placement is part of the access decision.
- **`<native>` is Epic's, never yours.** Digest declarations carry
  `<native>` and `= external {}`; user code cannot define natives.
  `<native>` in user code is a review error.

## 12. Security and the multi-author boundary

Verse's premise is many mutually distrusting authors composing code
into one persistent shared world. Write every device as if a
stranger's device — and a hostile player — shares the island:

- **Other devices, player input, and `@editable` fields are
  untrusted** (§10). Validate at your boundary; never let another
  device's state talk you out of your own bounds (§7).
- **Never let a failure context silently swallow a security-relevant
  check.** A check that fails must fail the operation, visibly — the
  swallowed-failure anti-pattern (§17) is a correctness bug elsewhere
  and a security bug here.
- **Persisted data is player-controlled on load** — older,
  hand-edited in shape if not in fact, or from a version whose
  invariants you no longer hold. Default on missing data (§8),
  range-check on load, and never trust a persisted count to bound a
  loop without re-validating it against your own `*_MAX`.
- **Digest workarounds are contained.** Digest specifiers are
  load-bearing and occasionally wrong (documented case: `GetTags()`
  shipped missing `<transacts>`, making tag queries unusable inside
  decides contexts). When a digest forbids a composition, the
  workaround goes in **one** wrapper function, not at every call site.

## 13. Performance

- **Tick-first.** The unit is work per tick (§7). Batch world queries
  instead of per-actor calls inside loops; a hot loop allocating per
  iteration spends every player's frame budget, not just its
  device's.
- **Lenient evaluation makes cost demand-driven** (§6). In hot paths,
  name what forces evaluation — a comparison, a `for` collection, a
  `set` — and do not compute speculatively "because it's already
  written": in a failure context it may also roll back (§5).
- **Measure in ticks and per-tick work,** in a live island with a
  realistic device count. Microbenchmarks of isolated expressions
  measure the wrong machine; contention inside the shared simulation
  is the cost that matters.
- Determinism is a performance feature: `sync` source order (§9) and
  confluent choice (§6) need no defensive re-checking passes. Don't
  pay for ordering the semantics already guarantees.
