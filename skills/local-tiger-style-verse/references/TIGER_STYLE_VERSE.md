# Tiger Style for Verse

**Safety > performance > developer experience.**

A safety-first standard for Verse (Epic's UEFN language today, UE6's
announced gameplay model), independently adapted from
[TigerBeetle's Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md);
not an official TigerBeetle or Epic document. Full reference for the
tiger-style-verse skill — `SKILL.md` is the operational core, this
wins on disagreement. Researched 2026-11-23 (Epic style guide, Book
of Verse, Epic-staff statements, API digests; sources in
`TOOLCHAIN_AND_DIVER.md`); community claims are marked, and Epic
disagreements are pinned with reasons (§11.2).

| Policy | Baseline |
| --- | --- |
| Targets | UEFN (shipped) and UE6 (announced; Early Access targeted end of 2027) — dual-target, Owner ruling 2026-11-23 |
| Version pin | Fortnite build + API digest version per project (§2); no language semver |
| Formatting | Epic's style guide, hardened — open choices pinned (§11); specifiers in digest order (§11.2) |
| Function size | Review ordinary functions above ~70 physical lines |
| Tests | Half validation / half adversarial, in-island (§14) |

## 1. Engineering contract

Correctness before speed, speed before convenience when the tradeoff
is real; measure it — priority never justifies speculative complexity.
Every substantial operation (lifecycle method, `<decides>` query,
`<suspends>` task) identifies: accepted/rejected inputs and trust
boundary (`@editable`, other devices outside it); max
work/memory/output/time in **tick budget** (§7); owner of each state
and spawned task; the **commit point** (§5); failure/cancellation/
cleanup; evidence (build/digest §2, tests §14). Effects (§4) make
part of this compiler-checked — write it narrowly, don't skip it.

**Dual target (Q1).** UE6 material (Scene Graph, Verse
transactionalizing C++, automatic state synchronization) rests on
State of Unreal 2026; Early Access targets end of 2027, already
slipped once (GA by 2025 missed). UE6-only rules say so; announced
features never justify designs today's compiler cannot check.

## 2. Target and version discipline

Verse has no independent version; it ships inside Fortnite/UEFN.

- **Pin in the project header** (root module or README): Fortnite
  build, each digest version (`Verse`, `UnrealEngine`, `Fortnite`),
  date last verified by a successful Build Verse Code.
- **A Fortnite update is a toolchain change** (31.00 began creating
  scopes inside `race`/`sync`/`rush`/`spawn`, breaking compiling
  code; unstarted `race`-arm semantics changed across builds, §9).
  After any update: rebuild, re-run the in-island suite, update the
  pin. "It compiled last season" is not evidence.
- **The Book of Verse tracks dev head.** Live variables,
  `task.Cancel()` (documented, flagged unreleased), and persistable
  JSON serialisation are head-only; rules here rest on the shipped
  language.
- **Digests are the API contract of record**, more complete than prose
  for some types and what the compiler checks, effect specifiers
  included. Generated: never edit, commit as source, or copy a
  declaration out of one (§3).

## 3. Project and file layout

- `.uefnproject` is the root (JSON: `projectId`, `projectVersePath`,
  `modules` name→GUID); tooling keys on it, don't rename/move it —
  path problems are diagnosed by editing these fields.
- **Folders are modules** (Epic staff), paths unversioned, one
  version resolves: placement is an access/API decision, renaming is
  an API break, never vendor two versions side by side.
- Namespaces `/Verse.org/…`, `/Fortnite.com/…`,
  `/UnrealEngine.com/…`, project's own; `using { … }` alphabetical
  (Epic style guide §10).
- **One device class per file**, `snake_case` file matching its
  `lower_snake_case` class (`hello_verse_device`; Epic has no
  file-naming rules, Q4 gap).
- Class order: header (purpose; pin if not project-level) → `using` → `@editable` (own line) → bound
  constants → `var` → lifecycle → handlers (`OnX`) → public ops →
  private helpers; commit points findable by scanning.
- Digests are reference, never structure ("similar to a combined set
  of C++ header files", Epic staff): declaration layout is formatting
  evidence (§11.2), giant-file organisation is not a model.

## 4. Effects are the contract

Effects are part of the type, compiler-checked, compose upward, and
cannot be laundered through intermediaries.

```
<converges> ⊂ <computes> ⊂ <varies> ⊂ <transacts>     default: <no_rollback>
```

The ladder is exclusive (at most one). Additive: `<decides>`,
`<suspends>`, `<reads>`, `<writes>`, `<allocates>` — but
**`<suspends>` and `<decides>` never combine**, and duplicates are
errors.

- **Narrowest honest set.** Over-declaring destroys the information:
  spurious `<transacts>` kills `<computes>` memoisation and
  non-`<writes>` parallel-safety knowledge. Widening is an API change.
- **Missing specifier is a smell**: unannotated defaults to roughly
  `<transacts>`-class (dictates + reads + writes + allocates +
  succeeds) — a full-effect claim.
- User `<decides>` also carries `<transacts>` (or `<computes>`):
  defaults are `no_rollback` and failure contexts must roll back
  (Epic style guide §4.2).
- `<suspends>` propagates to every caller; no hiding an await. A
  `<suspends>` function calls `<decides>` only inside a failure
  context (`[]`); carry a possibly-failed value across suspension as
  `?type` (§5).
- Specifier order is pinned: digest order (§11.2).

## 5. Failure and transactions

Failure is control flow, not exceptions: **failure is the empty
choice**. Failable expressions (`[…]` calls, indexing, casts, `?`)
appear only in failure contexts (`if` conditions, `for` domains,
`<decides>` bodies, `set … []`); anything failing rolls back the
whole context, across calls. Detail: `FAILURE_AND_CHOICE.md`.

- **Mutate-then-validate**, validator last, nothing failable after it:
  `set PlayerGold = PlayerGold - Cost; PlayerGold >= 0`.
- **One commit point.** `Print`, plain-`var` `set`, and `spawn` are
  barred from speculative code; visible effects happen after the
  context succeeds.
- **No silent failure**: a cared-about failure leaves a trace after
  the commit point. Wanting `Print` inside speculative code means the
  commit point is misplaced.
- `defer` scheduled in a failing context **does not execute**;
  must-run cleanup lives outside the failable region or on the
  success path. Writes that must survive failure return
  `logic`/`?type` and happen unconditionally outside any context.
- Budget: ≤3 failable expressions/line (2 if long), ~9 words per
  single-line context; over budget, spaced `if:`/`for:` or extract a
  named `<decides>` (preferred when the chain has a name). Group
  dependent failures; split only for separately handled groups with
  distinct `else` arms. `for` domains filter/skip — no inner
  re-check; `first` is failable. Convert via `logic{…}` **before**
  the `if`, not inside, or its effects roll back.
- **`decides` vs `?type`** (Epic §4.2, adopted): fallible getters are
  `<transacts><decides>` returning non-option — failure is the
  signal. Unconditional `var` writers return `logic`/`?type`.
  `?type` is for stored/carried values (fields, persistence, across
  `<suspends>`); `option{…}` reifies failure, `?` re-enters it.
  Comparisons in a decides context return their left side
  (`X > Threshold` yields `X`); `not not Exp` probes success while
  discarding effects.

## 6. Choice and determinism

`e1 | e2` yields each alternative, `fail` is the empty choice, and
rewrite semantics is confluent — same program, same result. Failure
contexts play `one{…}`, `for` plays `all{…}`. Never depend on
unguaranteed choice order (not Prolog backtracking); impose order
explicitly after collecting. Collect with `for` for all values, a
failure context for exactly one; mixing readings in one function is a
review finding. Evaluation is lenient (demand-driven) but arguments
may evaluate before a call completes: never depend on an unused
binding staying unevaluated or on written order — `:=` is not
assignment, bindings are unordered and mutually recursive. One
binding, one meaning; update state with `var`/`set`.

## 7. Bound everything

No stack/heap contract exists; the binding resource is the **tick** —
overrunning stalls the simulation for every author. Named `*_MAX`
constants (units in name) bound: loop/`for` sizes over player/world
collections (`GetPlayers()` names the island-cap constant); array/map
growth and caches; retries and `Sleep`/timeouts; spawned tasks;
persistence payloads (loaded per joining player). An unnameable bound
does not ship — redesign as incremental per-tick processing with
progress state. Validate at the trust boundary, not by overflow.

## 8. State, mutation, and persistence

One owner per piece of state, mutated at few obvious points; other
devices read through a `<decides>`/query surface, not a public `var`.
`set` in a failure context is provisional; map `set` is failable, so
`if (set Balance[Player] = 100) {}` is the standing shape
(community-documented, consistent with the Book). Detail:
`STATE_AND_CONCURRENCY.md`.

**Persistence is the one irreversible mistake.** Persistable types
(`<final><persistable>` classes; structs in module-scoped
`weak_map(player, t)`) are **append-only from first publication**: a
struct cannot change after publication, a `<closed>` enum is frozen
forever (only `<open>` gains values), removing/renaming a field
strands player data. So: `Version` field from day one; prefer
structs; restore removed fields unused/commented (community rule);
whole-value replacement only; default on missing data
(`if (Existing := Stats[Key]) then Existing else player_stats{}`);
range-check before persisting (`int` is 64-bit; overflow fails on
save, `IntegerBoundsExceeded`); class initializers literals/constants
only, no superclass/interfaces/`var`/parametric types. Live variables
are dev-head (§2).

## 9. Structured concurrency

`sync`/`race`/`rush`/`branch` require `<suspends>`; async work
suspends at tick boundaries and resumes in a later update. Choose by
lifetime (full table: `STATE_AND_CONCURRENCY.md`):

- `sync:` — all results, source order; compiler requires ≥2
  suspending arms, else write it sequentially.
- `race:` — first wins; losers cancelled at their next suspension,
  unstarted arms never run. Tag arms when winner identity matters.
  **Every `race` names a timeout arm.**
- `rush:` — first wins, losers keep running (wanted work: preload,
  caching). Barred directly in `loop`/`for` bodies; wrap in an async
  function.
- `branch:` — losable fire-and-forget (particles, fades); cancelled
  on any scope exit. Also barred directly in loop bodies.
- `spawn{…}` — must complete regardless of creator, and the only way
  to trigger async work from immediate code. Last resort, treated as
  Rust treats `unsafe`: written reason, named owner, termination
  argument at every site. It outlives its scope, returns `task(t)`,
  and has no automatic cleanup.

Spawned work cannot be `<decides>` — wrap it in `<suspends>` handling
failure internally. Keep `task(t)` if cancelling/awaiting is possible
(discarding is commented; `task.Cancel()` unreleased, §2). Spawned
player loops re-check each iteration, `break` on departure
(`IsConnected`; community autosave shape). `return` in
`sync`/`race`/`rush` arms exits the enclosing function; in
`spawn`/`branch`/`defer` it is a compile error. Never rely on
unstarted-arm side effects either way (§2). Consume `sync` in source
order, never completion order.

## 10. Types and data shapes

Types are first-class; parameters are `t` or a meaningful word, never
`_t`. `?type` replaces null/sentinels; in `option{…}` comma builds a
tuple, semicolon sequences (`option{1, 2}? = (1, 2)`,
`option{1; 2}? = 2`); optional-vs-bare comparison compiles but never
succeeds — unwrap `?` first. Bare `logic` is not an `if` condition
(it must be able to fail: `if (Hidden = true):`). Validate where data
enters, not where used. **`@editable` is untrusted**: validate in
`OnBegin` (ranges, counts, non-nil) with defined out-of-range
behaviour (clamp + log, or refuse to arm). Prefer interfaces (Epic
§6), implemented via superclass listing + `<override>` (no
`implements`); private by default, `<public>` is a decision;
`<native>` in user code is a review error. Detail:
`TYPES_SECURITY_PERFORMANCE.md`.

## 11. Naming and formatting

Epic's guide is advisory, offers rival spacing dialects, and lacks
file/testing/layout rules; this guide adopts and hardens it (Q4).
Until Epic's printer ships, review enforces it (no formatter, §15).
Full rules: `NAMING_AND_FORMATTING.md`.

- **Types `lower_snake_case`** (all of them; the most-violated Epic
  rule, first thing review checks); interfaces are adjectives or take
  `_interface`. Everything else PascalCase.
- `MakeC`/`CreateC`/`DestroyC` are exact and not synonyms; `IsX`,
  `OnX`, `SubscribeX`, events postfixed `Event`; a lone instance of
  class `c` may be `C`.
- No decoration (`thing`, not `thing_type`; `enum{Red, Green}`, not
  `COLOR_Red`; no `_t`, no `Async` — `Await` only for waiting).
  Names carry units/bounds (`TimeoutSeconds`, `PulsesUsed`); no
  `tmp2` or unit-less durations.
- Four spaces, never tabs; indented blocks, not braced (except
  one-line `option{a}`); loose colons (`MyVariable: int = 5`), spaces
  around `=`/`:=`, none inside bracket edges, comma + space between
  bracketed expressions; `class:` with no empty parentheses; **no
  dot-space notation**; long expressions spaced-multiline; attributes
  on their own line; `using` alphabetical; implicit return, but any
  explicit return makes all returns explicit; extension methods over
  single-parameter free functions.

### 11.2 The specifier-order pin

Not compiler-enforced, and Epic disagrees with itself: style guide
`<decides><transacts>`, Book and digests `<transacts><decides>`.
**Pin: digest order everywhere** — pre-call `<native>` (Epic only),
access, structural (`<override>`); post-call the ladder specifier,
then `<decides>`, `<suspends>`, `<reads>`, `<writes>`, `<allocates>`;
class specifiers after the keyword (`class<final><persistable>`).
The digests come from Epic's internal canonical printer, so the
machine's order survives the released formatter; revisit the pin
when it ships.

## 12. Security and the multi-author boundary

Many distrusting authors share one persistent world; assume a
stranger's device and a hostile player share the island. Other
devices, player input, `@editable`: untrusted — validate at your
boundary, never let another device talk you out of your bounds. A
failure context never silently swallows a security check; it fails
visibly. Persisted data is player-controlled on load: default on
missing, range-check, re-validate counts against `*_MAX` before
bounding loops. Digest specifiers are occasionally wrong (`GetTags()`
missing `<transacts>`); contain workarounds in **one** wrapper.

## 13. Performance

Tick-first: batch world queries instead of per-actor loop calls; a
hot loop allocating per iteration spends every player's frame budget.
Lenient evaluation makes cost demand-driven — in hot paths name what
forces evaluation (comparison, `for` collection, `set`) and never
compute speculatively; in a failure context it may roll back anyway.
Measure ticks/per-tick work in a live island at realistic device
count; isolated microbenchmarks measure the wrong machine, contention
is the cost. Determinism (§6, §9) is a performance feature — don't pay
for ordering the semantics already guarantees.

## 14. Testing

No runner, assertion library, mocking, or coverage ships for Verse.
The only surface is in-island: the community `test_suite`/`test_case`
pattern (UEFN Central) — tests return `?failure` (empty = pass),
suites are tagged `creative_device`s discovered via
`GetCreativeObjectsWithTag(…)`, run in a live UEFN session.
`.versetest` is a registered filetype with no execution path found —
**UNVERIFIED** any runner exists; it gets no gate. Standardise on
`?failure`; fence tests to queries plus setup devices; tag-gate so
suites are excludable from published builds. Split half validation
(bounds 0/1/MAX/MAX+1, effect honesty, rollback unchanged, `@editable`
range, persistence round-trip) and half adversarial (mid-transaction
failure must not commit, `race` timeout cancels, stale async dropped,
hostile editables, older-version payloads, departed-player loops).
Record build, digest, date, result — last season's run is history,
not a gate. Detail: `TESTING.md`.

## 15. Toolchain and Diver

No headless gate exists (full table/LSP/Diver/sources:
`TOOLCHAIN_AND_DIVER.md`). As of 2026-11-23: compiler only in UEFN
(manual Build Verse Code, Blueprints VM; Epic's 2022–23 open-source
promise unshipped). Epic's `verse-lsp` is closed/VS Code-only,
reference never dependency — Q2: the estate builds its own Rust LSP
over the digests, inert in Diver until its binary exists, no
extracted Epic binary in Diver. `taku25/tree-sitter-verse` is wired,
the one fully honest wiring. Printer unreleased (§11 by review); no
linter (§17), DAP (`Print()` + logs), test runner (§14), or package
manager (vendor, record provenance). Diver registers
`.verse`/`.versetest`/`.vson` (Q3) and generated coverage recording
empty slots truthfully.

## 16. Reference device

`REFERENCE_DEVICE.md`: `pulse_gate_device` — narrow effects, validated
editables, bounded counter, one commit point, `race` with timeout —
plus in-island `?failure` tests. No available gate can compile it;
until it is pasted into UEFN at a pinned digest, built, and its suite
run in-island, it is a reviewed draft, not gate-verified code.

## 17. Review checklist and anti-patterns

- [ ] Build + digest versions pinned (§2); nothing head-only.
- [ ] Operations state inputs, effects, tick budget, writes, failure
      behaviour (§1); effect sets narrowest/honest, none missing, no
      `<suspends>`+`<decides>` (§4); digest specifier order (§11.2).
- [ ] Failure contexts in budget, dependent failures grouped,
      validators last, one commit point, no barred actions inside
      (§5); `decides` vs `?type` per §5.
- [ ] Loops, comprehensions, retries, tasks, payloads bounded by
      named constants (§7).
- [ ] Persistable shapes append-only, `Version`-led, whole-value,
      range-checked (§8).
- [ ] Concurrency by lifetime; `race` timeouts named; every `spawn`
      justified with owner and termination (§9).
- [ ] `@editable` validated in `OnBegin`; types `lower_snake_case`;
      no decoration (§10, §11).
- [ ] Tests half/half with build/digest/date evidence (§14).

Anti-patterns: `spawn` by default; silently swallowed failure;
unbounded `for` over world collections; `<transacts>` widened "to
make it compile"; designing on head-only features; editing/committing/
copying from digests; check-first mutation with the validator
mid-sequence; optional-vs-bare comparison and `option{…}`
comma/semicolon confusion; removing/renaming persisted fields;
dot-space, tight colons, `<decides>` before `<transacts>`.

## Detail Files

Beside this file in `references/`; open with `muse.read` as needed:

- `references/FAILURE_AND_CHOICE.md` — full §§5–6.
- `references/STATE_AND_CONCURRENCY.md` — full §§8–9, construct table.
- `references/TYPES_SECURITY_PERFORMANCE.md` — full §§10, 12, 13.
- `references/NAMING_AND_FORMATTING.md` — full §11, rejected
  conventions, pin rationale.
- `references/TESTING.md` — full §14, both test halves.
- `references/TOOLCHAIN_AND_DIVER.md` — full §15: toolchain table
  (2026-11-23), estate LSP (Q2), Diver placement (Q3), sources.
- `references/REFERENCE_DEVICE.md` — full §16: device, tests, caveat.
