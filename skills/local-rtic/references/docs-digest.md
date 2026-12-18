# RTIC 2.4.0 — docs digest (version-pinned)

Digested 2026-12-13 from official sources only: the RTIC book
(https://rtic.rs/2/book/en/ — cited below as "Book" with the print
page https://rtic.rs/2/book/en/print.html) and the docs.rs API
reference for `rtic` 2.4.0 (https://docs.rs/rtic/2.4.0/rtic/).
Every claim cites its page + section. Census of record:
`~/workspace/rust-framework-templates-20261212/CENSUS.md` row 25 —
`rtic` 2.4.0, `"license": "MIT OR Apache-2.0"` (crates.io API).

## What RTIC is

- RTIC is a hardware-accelerated RTOS / concurrency framework for
  building real-time systems: it uses the hardware interrupt
  controller (the NVIC on Cortex-M, CLIC on RISC-V) to perform
  scheduling instead of a classical software kernel. (Book,
  "RTIC — The hardware accelerated Rust RTOS" / Background.)
- Concurrency is Stack Resource Policy (SRP) based: each task has a
  static priority, tasks execute on a single core, tasks run to
  completion, and resources are claimed/locked in LIFO order; SRP
  gives preemptive deadlock- and race-free scheduling with bounded
  priority inversion by a single named critical section. (Book,
  Background, "Stack Resource Policy".)
- An RTIC `app` is a declarative, executable system model for
  single-core applications: a set of (`local` and `shared`) resources
  operated on by `init`, `idle`, hardware and software tasks; at
  compile time the task/resource model is analysed under SRP and
  code is generated with guaranteed race-free resource access and
  deadlock-free execution on a single shared stack. (Book,
  "RTIC — the model" / "The `app` attribute".)

## Core types, traits and entry points

- `#[rtic::app]` — the attribute that declares an RTIC application;
  it applies only to a `mod` item, takes a mandatory `device`
  argument (a full path to a peripheral access crate generated with
  svd2rust v0.14.x or newer), an optional `peripherals` argument,
  and a `dispatchers = [..]` list of free interrupts used to run
  software tasks. The attribute expands into a suitable entry point
  and replaces `cortex_m_rt::entry`. (Book, "The `app` attribute";
  docs.rs `rtic` 2.4.0, re-export `app` — "Attribute used to declare
  a RTIC application".)
- `#[shared]` / `#[local]` — the two resource structs declared
  inside the `#[app]` module; each field is one resource, named by
  field name. `#[init]` returns the initial values of both structs.
  A `#[local]` resource is accessible to exactly one task and needs
  no locks; assigning the same local resource to two tasks is a
  compile-time error. (Book, "Resources" / "Local resources".)
- `Mutex` trait (`rtic::Mutex`, re-exported in the crate root;
  `rtic::mutex::prelude` provides `Mutex` and multi-lock variants) —
  memory-safe access to shared resources; its single method `lock`
  runs the closure argument in a critical section whose ceiling is
  the resource's static priority ceiling. (docs.rs `rtic` 2.4.0,
  `Mutex` — "Memory safe access to shared resources", module
  `mutex::prelude`; Book, "Shared resources" — the `lock` API and
  dynamic-priority critical sections.)
- `rtic::pend(interrupt)` — sets the given interrupt as pending
  (equivalent to `NVIC::pend`). (docs.rs `rtic` 2.4.0, `pend`;
  Book, hardware-task example using `rtic::pend(Interrupt::UART0)`.)
- `Exclusive<T>` — a newtype over `&mut T` that implements `Mutex`.
  `RacyCell<T>` — the internal replacement for `static mut T`.
  (docs.rs `rtic` 2.4.0, struct list.)
- Task kinds: `#[init]` runs before any other task and returns the
  resources; `#[idle]` has the lowest priority and may put the
  system to sleep; a `#[task(binds = InterruptName)]` is a
  *hardware task* (it becomes that interrupt's handler; a
  non-existent interrupt name is a compile error); a `#[task]`
  without `binds` on an `async fn` is a *software task*, started
  with the generated `task_name::spawn()` (which returns a `Result`
  — spawn fails when the task's capacity is reached), and run by a
  generated async executor per priority level. Priorities are
  `priority = N`, higher value = more important, default 0; a
  priority-0 software task cannot co-exist with `idle`. (Book,
  "The `app` attribute", "Hardware tasks", "Software tasks".)

## Idiomatic bootstrap / app shape

The book's examples (all for the `lm3s6965` device, target
`thumbv7m-none-eabi`) share one shape (Book, "Examples" — e.g.
`locals.rs`, `hardware.rs`, `spawn.rs`):

```rust
#![no_main]
#![no_std]
use panic_semihosting as _;

#[rtic::app(device = lm3s6965, dispatchers = [SSI0])]
mod app {
    #[shared]
    struct Shared { /* shared resources */ }
    #[local]
    struct Local { /* task-local resources */ }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local) {
        producer::spawn().unwrap();
        (Shared { /* .. */ }, Local { /* .. */ })
    }

    #[task(priority = 1, shared = [store])]
    async fn producer(mut cx: producer::Context) {
        cx.shared.store.lock(|store| { /* .. */ });
    }

    #[idle]
    fn idle(_: idle::Context) -> ! {
        loop { cortex_m::asm::nop(); }
    }
}
```

File header discipline in the book examples: `#![no_main]`,
`#![no_std]`, `#![deny(warnings)]`, `#![deny(unsafe_code)]`,
`#![deny(missing_docs)]`, and a panic handler imported with
`use panic_semihosting as _;` for the QEMU/semihosting examples.
(Examples throughout the Book, e.g. `locals.rs`, `spawn.rs`.)

## The app model (component/render analogue)

There is no render loop: the model is the task/resource graph
itself. Hardware tasks are interrupt handlers scheduled directly
by the hardware; software tasks are `async` functions scheduled by
auto-generated executors, one per priority level, each executor
bound to one dispatcher interrupt — the `dispatchers` list must
cover every priority level used by software tasks, and a clash
with a hardware-task interrupt is a compile error. While holding a
shared resource a task must not `.await` (that would break SRP's
LIFO rule); the compiler rejects it. (Book, "Software tasks",
Background/async section.)

## Error model

RTIC has no framework error type for application code: failures
surface as (a) compile-time errors — the model analysis rejects
resource double-assignment, missing dispatchers, dispatcher clashes,
unknown interrupt names, and `await`-while-holding-a-resource;
(b) `spawn()` returning `Err` when a software task's capacity is
reached (the book's `spawn_arguments` example asserts
`foo::spawn(1, 4).is_err()` once capacity is reached); and
(c) panics on device, handled by the application's chosen panic
handler (the book's examples use `panic-semihosting`). Domain
failures therefore belong to the application's own typed errors —
in the estate shape, the framework-free core crate's error type.
(Book, "Software tasks" / spawn-capacity example; docs.rs `rtic`
2.4.0 crate root — no error type is listed among its items.)

## Documented headless test route

The book's examples are runnable on QEMU emulating a Cortex-M3
(`lm3s6965`), with no hardware: the RTIC repo runs them via
`cargo xtask qemu [--example <name>]`, which builds for
`thumbv7m-none-eabi` with the `thumbv7-backend` feature and runs
`qemu-system-arm -cpu cortex-m3 -machine lm3s6965evb -nographic
-semihosting-config enable=on,target=native -kernel <elf>`;
programs print through semihosting (`cortex_m_semihosting::hprintln`)
and exit through `cortex_m_semihosting::debug::exit(EXIT_SUCCESS)`.
(Book, "Examples" introduction + the `locals` run transcript.)
The estate scaffold follows exactly this route for its surface
runtime test, and additionally tests the core crate and the
surface's task-logic functions on the host with plain `cargo test`.

## Feature graph (A2.5)

docs.rs records for `rtic` 2.4.0: "This version has **8** feature
flags, **0** of them enabled by **default**" — `default` (enables
nothing), and the backend selectors `thumbv6-backend`,
`thumbv7-backend`, `thumbv8base-backend`, `thumbv8main-backend`,
`riscv-esp32c3-backend`, `riscv-esp32c6-backend`,
`riscv-mecall-backend`, `riscv-clint-backend`.
(https://docs.rs/crate/rtic/2.4.0/features.) Exactly one backend
feature is selected per target: the scaffold targets the book's
Cortex-M3 device class, so it selects `thumbv7-backend` only,
under a target-specific dependency so host builds/tests of the
workspace do not pull the backend. No other RTIC API surface the
scaffold uses (`app`, resources, `Mutex::lock`, `pend`, spawn) is
feature-gated beyond the backend choice.

## Companion crates (crates.io API records, fetched 2026-12-13)

- `lm3s6965` **0.2.0** — `"max_stable_version": "0.2.0"`,
  `"license": "MIT OR Apache-2.0"`; "Interrupt bindings for the
  LM3S6965 microcontroller" — the PAC/device crate of the book's
  examples (the book's QEMU device `lm3s6965`, Cortex-M3).
- `cortex-m` **0.7.10** — `"max_stable_version": "0.7.10"`,
  `"license": "MIT OR Apache-2.0"` (used for `cortex_m::asm::nop`
  in `idle`; the scaffold enables its
  `critical-section-single-core` feature — the crates.io feature
  list for 0.7.10 quoted in the API record — because RTIC's spawn
  path and semihosting link against the `critical-section`
  acquire/release symbols, which no crate provides without that
  feature: proven by this lane's build run 1, which failed to
  link with undefined `_critical_section_1_0_acquire` /
  `_critical_section_1_0_release`).
- `cortex-m-rt` **0.7.7** — `"max_stable_version": "0.7.7"`,
  `"license": "MIT OR Apache-2.0"`; its `device` feature brings in
  the device interrupt table (`device.x`) the PAC provides.
- `cortex-m-semihosting` **0.6.0** —
  `"max_stable_version": "0.6.0"`, `"license": "MIT OR Apache-2.0"`
  (`hprintln`, `debug::exit` for the QEMU route).
- `panic-semihosting` **0.7.0** —
  `"max_stable_version": "0.7.0"`, `"license": "MIT OR Apache-2.0"`
  (the book examples' panic handler).

## Core/surface split notes

- Core (framework-free, `#![no_std]`, no allocation): the domain
  store and its typed errors — bounded, fixed-capacity, testable on
  any host with plain `cargo test`. Nothing in the core names RTIC,
  a PAC, or a target.
- Surface (RTIC-owned, target-only): the `#[rtic::app]` module —
  resource declarations, `init`/`idle`, the producer/consumer
  tasks, the `.lock()` calls on the shared core store, the device
  and backend selection, `memory.x`/`build.rs` linker plumbing.
  The surface's pure task-logic helpers (produce/consume over the
  core store) live in the surface lib so they are host-testable
  without the RTIC backend; only `main.rs`'s app module is
  target-gated.

## Pitfalls (digest level)

- **No backend feature selected** — `rtic` enables no backend by
  default (0 of 8 features on); an app without exactly one backend
  feature does not build. (docs.rs features page, above.)
- **Missing dispatcher for a priority level** — software tasks at
  a priority with no free interrupt in `dispatchers` are a compile
  error; one dispatcher covers one priority level. (Book,
  "Software tasks".)
- **Awaiting while holding a resource** — rejected by the compiler
  (SRP LIFO); lock, finish the critical section, then await.
  (Book, Background/async section.)
- **Priority-0 software task + `idle`** — they cannot co-exist.
  (Book, "Software tasks" notice.)
- **Linker plumbing is the app's job** — a Cortex-M binary needs
  `memory.x` and `-Tlink.x` (via `.cargo/config.toml` +
  `build.rs` copying `memory.x` to `OUT_DIR`); RTIC replaces
  `#[entry]` but not the cortex-m-rt linker contract. (Book,
  "The `app` attribute" — the attribute "will expand into a
  suitable entry point and thus replaces the use of the
  `cortex_m_rt::entry` attribute".)
