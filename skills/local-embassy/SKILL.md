---
name: local-embassy
description: >-
  Work on Embassy embedded-task apps, estate shape: framework-free
  core crate (domain store) + surface crate alone pinning
  embassy-executor =0.10.0 (host route: platform-std +
  executor-thread), owning Executor bootstrap and #[task]
  producer/consumer pair over embassy-sync statics (Mutex + Signal,
  pin =0.9.0) with embassy-time pacing (pin =0.5.2, std driver),
  exercised headlessly by running real executor on a std thread,
  asserting on consumer's report over mpsc bridge. Covers
  executor/platform model (exactly one platform; no arch-std feature
  in 0.10.0), task/Spawner model, feature graph, checked procedures
  for creating an embedded-task app from ardor scaffold / wannier
  cell, adding a task, upgrading pinned crate set. Use:
  writing/reviewing an Embassy app, embassy-executor Executor, #[task]
  function, or embassy-sync / embassy-time surface. Trigger keywords:
  embassy, embassy-executor, embassy-sync, embassy-time, Executor,
  Spawner, task macro, platform-std, embedded, embedded-task.
metadata:
  origin_lane: rust-framework-templates-w4-embassy-20261213
  content_label: sfw
---

# Embassy — the estate embedded-task shape (core/surface, host-tested)

One job: every Embassy surface in this estate keeps the same shape —
domain logic in a framework-free core crate that never names Embassy,
and all Embassy contact (the `Executor` bootstrap, the `#[task]`
functions, the `embassy-sync` statics, the `embassy-time` pacing) in
one surface crate pinned to the census crate set — so the core tests
anywhere, the tasks run headlessly on the host through the real
executor's std platform in plain `cargo test`, and an Embassy upgrade
is one pinned-set event, never a treasure hunt.

Authored 2026-12-13 by the Rust framework templates programme, wave
W4 (the Embassy lane; record:
`~/workspace/rust-framework-templates-20261212/W4-Embassy-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 24 — Embassy, crate of record `embassy-executor`, version of
record **0.10.0** (`"max_stable_version": "0.10.0"`, crates.io API),
licence `"MIT OR Apache-2.0"`. Docs digested from official sources
only (https://docs.embassy.dev/embassy-executor,
https://docs.rs/embassy-executor at 0.10.0, https://docs.rs/embassy-sync
at 0.9.0, https://docs.rs/embassy-time at 0.5.2) into
`references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/embassy/embedded-task` (wannier repo), boudoir
link-record id `fw-embassy` (`catalogue/templates/fw-embassy.json`),
ardor scaffold `ardor/scaffolds/embassy-embedded-task/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (executor 0.10.0,
  sync 0.9.0, time 0.5.2) digest of the official Embassy docs: core
  types and entry points (Executor, Spawner, #[task], #[main]), the
  platform model, the idiomatic bootstrap, the error model, the
  documented headless (host) test route, the full feature graphs the
  scaffold's feature sets are chosen against (incl. the absence of
  any `arch-std` flag in 0.10.0), the core/surface split notes, and
  digest-level pitfalls — every claim cited to its official page
  (URL + section).

## The shape of record

- **Pins (surface crate only):** `embassy-executor = "=0.10.0"` with
  features `["platform-std", "executor-thread"]` (the documented
  host platform + thread executor; an embedded deployment swaps the
  platform feature only), companion pins `embassy-sync = "=0.9.0"`
  and `embassy-time = "=0.5.2"` with feature `std` (the std time
  driver) — each cited to its crates.io record in the crate doc and
  README. Edition 2024 in every crate; `license = "Apache-2.0"` in
  every estate package; toolchain pin `rust-toolchain.toml` = estate
  pin nightly-2026-09-25.
- **Workspace shape:** `embassy-embedded-task/` — a Cargo workspace
  with `crates/<name>-core` (framework-free: a validated, bounded
  in-memory item store with typed errors, unit + adversarial tests;
  its `Cargo.toml` dependency list contains no Embassy crate — a
  mechanical grep gate) and `crates/<name>-surface` (Embassy-owned:
  the shared statics, the producer/consumer `#[task]` pair, the
  executor bootstrap helper, and a `main.rs` running the app on the
  host platform).
- **Task discipline:** shared state lives in `static`s from
  embassy-sync — a `Mutex<CriticalSectionRawMutex, CoreStore>` and a
  readiness `Signal<CriticalSectionRawMutex, ()>`. The producer task
  adds validated items (paced by `Timer::after_millis`) and signals
  readiness; the consumer task waits on the signal, reads the store,
  and delivers a `Report` out of the executor through an
  `std::sync::mpsc` sender passed as a task argument (task arguments
  are `'static`). Domain state lives only in the core store;
  validation happens in the core, never inline in a task.
- **Headless gate discipline:** exactly one host test per process
  runs the executor: leak a boxed `Executor` on a spawned std
  thread, spawn both tasks from the `run` init closure, and assert
  on the consumer's `Report` received with `recv_timeout`. No
  embedded target, no simulated hardware, no second executor test
  (a `#[task]`'s default pool_size is 1 — a respawn in the same
  process returns `SpawnError`).

## Checked procedures

### Create an embedded-task app from the scaffold

1. Copy `ardor/scaffolds/embassy-embedded-task/` (or render the
   wannier cell `cells/rust/templates/embassy/embedded-task` with
   `wannier copy --defaults`) to the new project's home; rename the
   crates if the project needs its own names, keeping the `-core` /
   `-surface` suffix split.
2. State the domain in the core crate first (types, validation,
   bounded store, typed errors) with its tests; the core must build
   and test with no Embassy present:
   `cargo test --locked -p <name>-core`.
3. Author the tasks in the surface: the shared statics, the
   producer/consumer pair, and the bootstrap helper that spawns
   both from an `Executor::run` init closure.
4. Wire the entry point: `main.rs` leaks a boxed `Executor`, spawns
   a reporting thread that prints the consumer's `Report`, and
   calls `executor.run(..)`; a target deployment replaces the
   `platform-std` feature with its HAL platform and keeps the tasks.
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a task (a new surface unit)

1. If the task's work is domain logic, add it to the core first,
   with a test (a shown value is a core getter; a mutation is a
   validated core operation returning the typed error).
2. Add the `#[task]` function in the surface: it takes `'static`
   arguments only, awaits the sync primitives it needs, calls the
   core while holding the store mutex, and drops the guard before
   unrelated awaits.
3. Spawn it from the bootstrap helper's init closure (and record
   the spawn in `main.rs`'s path if the binary must run it).
4. Extend the host test's expected `Report` if the task feeds it —
   in the SAME single executor test, never a second one.
5. Rebuild `--locked` and re-run the full gate.

### Upgrade the framework version

1. Re-run the census method for `embassy-executor` AND each
   companion (`embassy-sync`, `embassy-time`) — crates.io API
   `max_stable_version` + the matching version object's `license`
   for each; file the delta against CENSUS.md row 24 — never bump
   silently. Embassy crates release as a set; budget a feature-graph
   re-read (the 0.10 platform rename, §Pitfalls, is the shape of
   break to expect).
2. Read the new version's docs for the executor/platform surface
   first; change the pins to the new `=<version>` set together,
   regenerate `Cargo.lock`, and commit the lockfile with the pin
   change.
3. Re-run the full build+test gate and the theodolite validation
   of the template Rust; record the upgrade in the scaffold
   README's census citation and in this skill's shape section in
   the same act.

## Pitfalls / failure catalogue

- **Embassy leaks into the core crate** — an `embassy_*` type in
  core state makes the core unbuildable without the framework and
  un-reusable on a target. Catch: the grep gate on the core crate's
  `Cargo.toml` (no `embassy-*` dependency) plus
  `cargo test -p <name>-core`.
- **`arch-std` written from older examples** — no `arch-*` feature
  exists in embassy-executor 0.10.0 (19 flags, listed in the
  digest §5); feature resolution fails the build. Catch: the host
  route is `platform-std` + `executor-thread`; check any copied
  snippet against the pinned feature graph first.
- **Platform without executor (or two platforms)** — `platform-std`
  alone does not enable the `Executor` type, and the docs require
  exactly one platform implementation. Catch: the surface selects
  `platform-std` + `executor-thread` together, and no HAL platform
  feature alongside.
- **A second executor test in one process** — `#[task]` statics
  have pool_size 1 by default; the second spawn returns
  `SpawnError` and the test hangs or fails spuriously. Catch: one
  host test owns the executor; other surface tests stay
  task-free (pure helpers only).
- **`#[embassy_executor::main]` on the host** — the macro is the
  Cortex-M entry point. Catch: host code constructs `Executor`
  itself and calls `run` (digest §2).
- **Mutex guard held across awaits** — the store guard is the
  shared-state critical section; holding it across a `Timer` or a
  `Signal::wait` stalls every other task. Catch: copy values out,
  drop the guard, then await (the template's tasks do this).
- **Unbounded domain growth inside a task** — an embedded task
  that adds without a bound has no heap to catch it. Catch: the
  core store is bounded (`MAX_ITEMS`) and its typed error is the
  task's stop condition.
- **`#![forbid(unsafe_code)]` kept in both crates** — the surface
  itself writes no unsafe (the leaked `Box` is safe code); if a
  future platform's generated code carries an
  `#[allow(unsafe_code)]` that a crate `forbid` rejects (the Slint
  E0453 lesson), the surface drops to `deny` with the reason
  commented and the core keeps `forbid`.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output. The test count includes the surface
  host test running the real executor via `platform-std`.
- Core purity: grep of the core crate's `Cargo.toml`
  `[dependencies]` section for `embassy` — zero hits.
- Theodolite: zero error diagnostics over every template Rust file
  (scaffold + rendered wannier payload), planted-error control
  caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail control
  TRIPPED.
- Boudoir: enrolment of `fw-embassy` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "embassy" returns
  `local-embassy`.
