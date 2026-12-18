# Embassy docs digest — embassy-executor 0.10.0 (+ embassy-time 0.5.2, embassy-sync 0.9.0)

Version-pinned digest of the official Embassy docs, fetched as text on
2026-12-13. Every claim cites its official page (URL + section).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 24 — `embassy-executor` 0.10.0, `"license": "MIT OR Apache-2.0"`
(crates.io API). Embassy is a multi-crate framework; the crate set is
pinned per crate from its own crates.io record (census row 24 note).

## 1. What the executor is

- "An async/await executor designed for embedded usage" — no `alloc`,
  no heap; tasks are statically allocated, each in its own `static`
  sized at compile time (`pool_size` for multiple instances); no
  fixed-capacity data structures; integrated timer queue ("sleeping
  is easy, just do `Timer::after_secs(1).await`"); no busy-loop
  polling; a wake polls only the woken task; a task cannot monopolise
  the CPU. Multiple executor instances give priority levels.
  (https://docs.rs/embassy-executor/0.10.0/embassy_executor/ — crate
  root, "embassy-executor".)
- The executor requires exactly one **platform**: a main loop
  (poll, then sleep) plus a `__pender` callback that wakes the
  executor's thread/core when a task is woken. Platforms ship in this
  crate (feature-gated, §5), in HAL crates (embassy-rp, embassy-stm32,
  …), or as a custom implementation over `raw::Executor`.
  (Same page, "Platforms" + "Implementing a custom platform".)

## 2. Core types and entry points

- `Executor` — "Thread mode executor, using WFE/SEV" (on std, the
  platform's own sleep primitive). `Executor::new()`;
  `Executor::run(&'static mut self, init: impl FnOnce(Spawner)) -> !`
  — the init closure receives a `Spawner`, spawns the initial tasks,
  and the function never returns; the executor must live forever
  (a `StaticCell`, a `static mut`, or a leaked/transmuted local).
  (https://docs.rs/embassy-executor/0.10.0/embassy_executor/struct.Executor.html
  — "Run the executor".)
- `Spawner` — `Copy` handle to spawn tasks into an executor;
  `SendSpawner` — the `Send` variant for spawning from any thread;
  `SpawnToken` — the token a `#[task]` function call produces;
  `SpawnError` — the error returned when spawning fails (e.g. the
  task's pool is exhausted). Measured against the 0.10.0 compiler
  (this lane's build gate run 1): the task call itself returns
  `Result<SpawnToken, SpawnError>` and `Spawner::spawn(token)`
  returns `()` — the `?` belongs on the task call, not on `spawn`.
  (https://docs.rs/embassy-executor/0.10.0/embassy_executor/ — item
  list: Spawner, SendSpawner, SpawnToken, SpawnError.)
- `#[embassy_executor::task]` — "Declares an async task that can be
  run by `embassy-executor`. The optional `pool_size` parameter can
  be used to specify how many concurrent tasks can be spawned
  (default is 1)."
  (Same page, attribute macro `task`.)
- `#[embassy_executor::main]` — "Creates a new `executor` instance
  and declares an application entry point for Cortex-M spawning the
  corresponding function body as an async task" — i.e. the `main`
  macro targets the Cortex-M entry point; a host (std) program
  constructs `Executor` itself and calls `run`.
  (Same page, attribute macro `main`.)
- `InterruptExecutor` — interrupt-mode executor (Cortex-M /
  AArch32 only, feature-gated). `raw` — the raw executor module for
  custom platforms. (Same page, item list.)

## 3. Idiomatic app shape (bootstrap)

1. Choose exactly one platform feature (§5) — for host runs and
   tests: `platform-std` + `executor-thread`.
2. Declare tasks with `#[embassy_executor::task]`; task arguments
   must be `'static` (tasks are statically allocated, §1).
3. Create the `Executor` in a forever-lived place, call
   `executor.run(|spawner| { spawner.spawn(task_a()).unwrap(); … })`.
   On std the usual forever-lived place in a binary or test is a
   leaked `Box` (`Box::leak`) or a `StaticCell`; `run` never returns,
   so a host program that must observe results bridges out of the
   tasks (e.g. an `std::sync::mpsc` sender passed as a task argument)
   or runs the executor on its own thread.
   (Executor page, "Run the executor"; crate root, "Platforms".)
4. Share state between tasks through `embassy-sync` primitives in
   `static`s (§6) — tasks cannot borrow stack state.

## 4. Error model

- Embassy is `no_std`-first and panic-light: fallible operations
  return typed errors — spawning returns `Result<_, SpawnError>`
  (crate root, item list). There is no framework-wide error trait;
  application/domain errors are the application's own typed errors
  (the estate core crate's, in the template shape). Time APIs that
  can overflow offer panic-free `try_` variants next to the panicking
  convenience forms (`Timer::try_after` beside `Timer::after`, whose
  page states "Panics if the computed instant overflows").
  (https://docs.rs/embassy-time/0.5.2/embassy_time/struct.Timer.html —
  `after` / `try_after`.)

## 5. Feature graph (A2.5) — embassy-executor 0.10.0

19 feature flags, **0 enabled by default**
(https://docs.rs/crate/embassy-executor/0.10.0/features — header +
flag list; semantics from the crate root's "Feature flags" section):

- Platform (exactly one platform implementation must be provided):
  `platform-std` ("STD platform. Enables running the executor on
  top of `std` threading primitives"), `platform-cortex-m`,
  `platform-cortex-ar` (docs.rs-built docs name it
  `platform-aarch32` on the git docs — the 0.10.0 docs.rs crate page
  is of record here), `platform-riscv32`, `platform-wasm`,
  `platform-avr`, `platform-spin` (spin-loop, "not recommended").
- Executor: `executor-thread` ("Enable the thread-mode executor"),
  `executor-interrupt` (Cortex-M only in 0.10.0).
- Metadata/logging: `metadata-name`, `defmt`, `log`, `nightly`.
- Scheduling/tracing: `trace`, `rtos-trace`, `scheduler-deadline`,
  `scheduler-priority`, `turbowakers`, `embassy-time-driver`
  ("Enable the embassy_time_driver dependency. This can unlock extra
  APIs, for example for the `scheduler-deadline`").
- **There is no `arch-std` feature in 0.10.0.** The host route is
  `platform-std` + `executor-thread`. (Features page: the complete
  19-flag list contains no `arch-*` flag. Earlier Embassy lines used
  `arch-*` naming; a brief or example naming `arch-std` is stale
  against 0.10.0.)

**Scaffold's chosen set:** `embassy-executor = "=0.10.0"` with
features `["platform-std", "executor-thread"]` — the documented
host platform + thread executor, so the gate runs the real executor
on the host with no embedded target. An embedded deployment swaps
exactly the platform feature (e.g. `platform-cortex-m` +
`executor-interrupt` via its HAL) and keeps the tasks.

## 6. embassy-sync 0.9.0 — the signalling primitives

- `Signal<M, T>` where `M: RawMutex` — "Single-slot signaling
  primitive for a *single* consumer… similar to a `Channel` with a
  buffer size of 1, except 'sending'… will overwrite the previous
  value"; "Signals are generally declared as `static`s"; methods
  `signal`, `wait` (a cancel-safe future), `reset`, `signaled`,
  `try_take`. The docs' own example declares
  `static SOME_SIGNAL: Signal<CriticalSectionRawMutex, SomeCommand> = Signal::new();`
  (https://docs.rs/embassy-sync/0.9.0/embassy_sync/signal/struct.Signal.html)
- `embassy_sync::mutex::Mutex<M, T>` — the async mutex over a raw
  mutex kind; with `blocking_mutex::raw::CriticalSectionRawMutex`
  it is the portable static-shared-state route (the template's
  shared store). `Channel`, `Watch`, `PubSubChannel` cover the
  multi-message / multi-consumer cases (crate item list, same site).
- Companion pin of record: `embassy-sync = "=0.9.0"` (crates.io API:
  max_stable 0.9.0, MIT OR Apache-2.0, released 2026-12-07 — this
  lane's re-check).

## 7. embassy-time 0.5.2 — Timer and the std driver

- `Timer` — "A future that completes at a specified `Instant`";
  constructors `after(Duration)`, `after_secs`, `after_millis`,
  `after_micros`, `after_nanos`, `after_ticks`, each with a
  panic-free `try_` twin.
  (https://docs.rs/embassy-time/0.5.2/embassy_time/struct.Timer.html)
- Feature graph: 185 flags, 0 by default — the bulk are `tick-hz-*`
  rate selections; the functional flags include `std` (the std time
  driver), `mock-driver` (a mock driver for tests), `generic-queue-*`
  timer-queue sizes, `defmt`/`log`, `wasm`.
  (https://docs.rs/crate/embassy-time/0.5.2/features)
- **Scaffold's chosen set:** `embassy-time = "=0.5.2"` with feature
  `std` — the std driver supplies the time source on the host, so
  `Timer::after_millis(..).await` in a task is real elapsed time.
  Companion pin of record: crates.io API max_stable 0.5.2,
  MIT OR Apache-2.0, released 2026-12-07 (this lane's re-check).

## 8. Documented headless test route

Embassy's docs name no test framework; the documented host route is
the platform itself: with `platform-std` + `executor-thread`, the
real `Executor` runs on std threads (§2, §5). The template's gate
therefore: leak a boxed `Executor` on a spawned std thread, spawn
the producer/consumer tasks from the `run` init closure, have the
consumer deliver its `Report` through an `std::sync::mpsc` channel
passed as a task argument, and let the test assert on
`recv_timeout` — bounded, deterministic, no embedded target, no
simulated hardware. The executor thread is left parked (the test
process reaps it at exit); exactly one such test runs per process
because `#[task]` pools are per-function statics (§1: default
pool_size 1 — a second spawn of the same task in one process fails
with `SpawnError`).

## 9. Core/surface split notes

- Core (framework-free): the domain store — validated, bounded,
  typed errors — with no Embassy dependency at all; it is plain
  synchronous Rust the tasks call while holding the sync mutex.
- Surface (Embassy-owned): the `Executor` bootstrap, the `#[task]`
  producer/consumer pair, the `embassy-sync` statics (`Mutex` over
  the core store, the readiness `Signal`), the `embassy-time`
  pacing, and the host bridge out of the executor. Swapping the
  target platform changes only this crate's feature selection and
  bootstrap, never the core.

## 10. Digest-level pitfalls

- Naming `arch-std` (or any `arch-*` flag) against 0.10.0 — the
  flag does not exist; the build fails at feature resolution. Use
  `platform-std` (§5).
- Forgetting `executor-thread`: `platform-std` alone provides the
  platform, not the `Executor` type (§5).
- Two platforms at once (e.g. a HAL's platform plus `platform-std`)
  — the docs require exactly one platform implementation (§1).
- Respawning a `#[task]` in one process — default pool_size is 1;
  the second spawn returns `SpawnError` (§2, §8).
- `spawner.spawn(task())?` written from pre-0.10 examples — in
  0.10.0 the task call returns the `Result`, and `spawn` returns
  `()` (E0277/E0308; this lane's build gate run 1, cured in run 2).
- `#[embassy_executor::main]` on the host — the macro is the
  Cortex-M entry point; host code constructs `Executor` itself (§2).
- Holding an `embassy-sync` mutex guard across unrelated awaits —
  the guard is the shared-state critical section; take the values
  out, drop the guard, then await.
