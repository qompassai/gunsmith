# Tiger Style for Verse — Testing (detail)

Full §14 of `TIGER_STYLE_VERSE.md`. Open when writing or recording in-island tests beyond the main summary. § references are to the main guide.

## 14. Testing

**What exists — stated plainly.** No test runner, assertion library,
mocking framework, or coverage tool ships for Verse. The only
executable surface is **in-island**: the community
`test_suite`/`test_case` pattern (UEFN Central's canonical example) —
a test returns `?failure` (`failure{Msg: string}`; empty = pass),
suites are `creative_device`s implementing a `test_suite` interface,
tagged in the world, discovered by a runner device via
`GetCreativeObjectsWithTag(…)`, executed in a live UEFN session.
Epic's extension registers a `.versetest` file type, but no execution
path for it was found — **UNVERIFIED** that `.versetest` has any
runner today; Diver registers the filetype (§15) and this guide
assigns it no gate.

The split is specified anyway, so the manual gate has a shape:

- **Validation half** — contract cases per device: bounds at
  0 / 1 / MAX / MAX+1 (§7); effect-set honesty (a `<computes>`
  function does not mutate); rollback leaves state unchanged after an
  injected failure; `@editable` validation accepts the documented
  range and rejects outside it (§10); persistence round-trips a
  current payload.
- **Adversarial half** — failure injected mid-transaction (the commit
  point must not fire, §5); `race` timeout arms actually cancel the
  loser; stale async results after cancellation are dropped;
  oversized and hostile `@editable` input; persistence payloads from
  **older published versions** loading against current code (§8);
  spawned loops surviving their player's departure (§9).
- **Standardise on the `?failure` convention** — the de-facto
  assertion protocol; do not invent a second one. Fence test code to
  queries plus explicit setup devices (tests run against live island
  state) and keep suites tag-gated so they are excludable from
  published builds (no tag, no run).
- **Every test record names its evidence:** Fortnite build, digest
  version (§2), date, result. A test against last season's digest is
  a historical document, not a gate.
