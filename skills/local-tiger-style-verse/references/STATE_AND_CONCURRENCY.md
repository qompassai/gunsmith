# Tiger Style for Verse — State, Persistence, and Concurrency (detail)

Full §§8–9 of `TIGER_STYLE_VERSE.md`. Open when designing persistable types or choosing a concurrency construct beyond the main summary. § references are to the main guide.

## 8. State, mutation, and persistence

- **One owner per piece of state.** A device's `var`s are mutated at
  few obvious points, named in the class layout (§3). State another
  device must read goes through a `<decides>`/query surface (§5), not
  a public `var`.
- **`var`/`set` discipline.** `set` inside a failure context is
  provisional (§5); `set` on a map is itself failable (absent-key
  semantics), so the standing map-write shape is
  `if (set Balance[Player] = 100) {}` — the idiom, not an oddity
  (community-documented, consistent with the Book's failure-context
  list).
- **Persistence is the one irreversible mistake.** Persistable types
  — `<final><persistable>` classes and persistable structs stored
  through module-scoped `weak_map(player, t)` vars — are
  **append-only from first publication**: a persistable struct cannot
  be modified after island publication; a `<closed>` persistable
  enum's value set is frozen forever and can never become `<open>`;
  only `<open>` enums may gain values. Removing or renaming a
  persisted field strands existing player data, and no code release
  fixes that. Therefore:
  - lead persistable types with an explicit `Version` field from day
    one (the Book's own example does), and design for schema
    stability;
  - prefer persistable **structs** over classes when inheritance and
    behaviour aren't needed;
  - restore a removed field, unused and commented, rather than
    deleting it (community rule reference, same append-only rule);
  - updates are **whole-value replacement** — construct a new
    instance and `set` the map entry; every update is atomic. Never
    design a persistable type expecting in-place field mutation;
  - always default on missing data
    (`if (Existing := Stats[Key]) then Existing else player_stats{}`);
  - **range-check before persisting**: `int` serialises as 64-bit,
    and an out-of-range value from arbitrary-precision arithmetic
    fails *at runtime on save* (`IntegerBoundsExceeded`);
  - persistable class fields carry initializers limited to
    literals/constants — no function calls the compiler cannot prove
    terminate; persistable classes have no superclass, no interfaces,
    no `var` fields, no parametric types.
- **Live variables are dev-head** (§2). Do not design shipped code on
  them; when UE6 ships them, this section is revised with evidence,
  not anticipation.

## 9. Structured concurrency

All of `sync`/`race`/`rush`/`branch` require `<suspends>` in the
enclosing function. Concurrency is cooperative over ticks: an async
expression suspends at tick boundaries and resumes in a later update.

| Construct | Use when | Lifetime / cancellation |
| --- | --- | --- |
| `sync:` | All results needed, in source order (parallel loads, subsystem init). The compiler requires ≥2 arms that can suspend — a one-async-arm `sync` is rejected; write it sequentially. | Waits for every arm; deterministic tuple in written order. |
| `race:` | First result wins — timeouts, fastest responder, fallback. Tag arms with marker values when the winner's identity matters. | Losers **cancelled** at their next suspension point; arms not yet started when it resolves **never run** — their side effects do not happen. |
| `rush:` | First result wins but losers' work is still wanted (preload the current level, keep caching others). | Losers **keep running** until they finish or the async context ends. **Barred directly inside `loop`/`for` bodies** (resource accumulation) — wrap in an async function. |
| `branch:` | Fire-and-forget side effects **acceptable to lose**: particles, music fade-in, speculative preload. | Cancelled when the enclosing scope exits, on *any* exit path (completion, failure, cancellation). Wrong for anything that must complete. Also barred directly in loop bodies. |
| `spawn{…}` | Work **must complete** regardless of its creator: session-long services, must-finish cleanup, triggering async work from immediate (non-`<suspends>`) code — the only construct usable anywhere. | Unstructured: outlives its scope; returns a `task(t)` handle. No automatic cleanup — you own the lifecycle. |

- **Choose by lifetime, not convenience.** `spawn` is the last resort
  after `branch` (losable) and `sync`/`race` (joined) are ruled out —
  treat it as the Rust guide treats `unsafe`: every `spawn` site
  carries a written reason, a named owner, and a termination
  argument.
- **Every `race` names its timeout arm.** An unbounded wait against
  the world is a bound violation (§7) in a concurrency costume.
- **Consume results in the order the semantics guarantees** — `sync`'s
  source order — never completion order.
- **Spawned work cannot be `<decides>`**; there is no parent to handle
  its failure. Wrap failable work in a `<suspends>` function that
  handles failure internally (`if (FailableWork[]): … else: …`) and
  spawn the wrapper.
- **Keep the `task(t)` handle** whenever the task might need
  cancelling or awaiting; discarding it is a deliberate, commented
  choice. (`task.Cancel()` is documented but unreleased, §2 — do not
  fence designs on it.)
- **Spawned loops over player-keyed state re-check the player each
  iteration** and `break` when they have left. The documented failure
  shape is a per-player autosave loop ticking against an invalid key
  after disconnect (community rule reference; the `IsConnected`
  guard is the standing pattern).
- **`return` discipline:** `return` inside a `sync`/`race`/`rush` arm
  returns from the *enclosing function*; inside
  `spawn`/`branch`/`defer` bodies it is a compile error — end
  detached bodies with loop `break` or restructure with a failable
  expression.
- **Never rely on unstarted-arm side effects, in either direction.**
  Earlier builds started later `race` arms to their first suspension
  point; current builds never start them (§2). Code correct under
  only one behaviour is a latent break.
