---
name: local-rtic
description: >-
  Work on RTIC 2.4.0 embedded applications in the estate shape: a
  framework-free, no_std core crate holding the domain store, and a
  surface crate that alone pins rtic at =2.4.0 (thumbv7-backend),
  owns the #[rtic::app] module for the book's lm3s6965 device class,
  and shares the core store as an RTIC resource between
  producer/consumer tasks using the documented .lock() pattern.
  Covers the core types and entry points (app, shared/local
  resources, Mutex, pend, spawn), the SRP model, the error model,
  the full feature graph (one backend feature, none by default),
  and checked procedures for creating an embedded app from the
  ardor scaffold / wannier cell, adding a task, and upgrading the
  pinned version. Use when writing or reviewing an RTIC app, a
  #[task], a shared resource, or an embedded build gate. Trigger
  keywords: rtic, #[rtic::app], SRP, shared resource, Mutex lock,
  dispatcher, lm3s6965, thumbv7m-none-eabi, embedded-task.
metadata:
  origin_lane: rust-framework-templates-w4-rtic-20261213
  content_label: sfw
---

# RTIC — the estate embedded-task shape (core/surface, target-gated)

One job: every RTIC surface in this estate keeps the same shape
— domain logic in a framework-free, `#![no_std]` core crate that
never names RTIC, and all RTIC contact (the `#[rtic::app]` module,
resource declarations, tasks, `.lock()` calls, device/backend
selection, linker plumbing) in one surface crate pinned to the
census version — so the core tests on any host, the surface's task
logic is host-testable, the app itself is compile-gated for its
embedded target and runtime-tested by the book's documented QEMU
route, and an RTIC upgrade is one pinned-version event, never a
treasure hunt.

Authored 2026-12-13 by the Rust framework templates programme, wave
W4 (the RTIC lane; record:
`~/workspace/rust-framework-templates-20261212/W4-Rtic-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 25 — RTIC, version of record **2.4.0**
(`"max_stable_version": "2.4.0"`, crates.io API), licence
`"MIT OR Apache-2.0"`. Docs digested from official sources only
(https://rtic.rs — the RTIC book, https://docs.rs/rtic at 2.4.0)
into `references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/rtic/embedded-task` (wannier repo), boudoir
link-record id `fw-rtic` (`catalogue/templates/fw-rtic.json`),
ardor scaffold `ardor/scaffolds/rtic-embedded-task/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (2.4.0) digest
  of the official RTIC docs: what RTIC/SRP is, core types and
  entry points, the idiomatic bootstrap/app shape, the task model,
  the error model, the documented headless test route (QEMU on the
  book's lm3s6965 device), the full feature graph the scaffold's
  feature set is chosen against, companion-crate records, the
  core/surface split notes, and digest-level pitfalls — every
  claim cited to its official page (URL + section).

## The shape of record

- **Pin:** `rtic = "=2.4.0"` in the surface crate only, with
  exactly one backend feature — `thumbv7-backend` — under a
  target-specific dependency
  (`[target.'cfg(all(target_arch = "arm", target_os = "none"))'.dependencies]`),
  so host builds/tests never pull the backend. Device of record:
  the book's own example device class, PAC `lm3s6965 = "=0.2.0"`
  (Cortex-M3, target `thumbv7m-none-eabi`); companions pinned from
  their crates.io records: `cortex-m = "=0.7.10"`,
  `cortex-m-rt = "=0.7.7"` (feature `device`),
  `cortex-m-semihosting = "=0.6.0"`,
  `panic-semihosting = "=0.7.0"` (all MIT OR Apache-2.0; records
  quoted in the digest). Edition 2024 in every crate;
  `license = "Apache-2.0"` in every estate package; toolchain pin
  `rust-toolchain.toml` = estate pin nightly-2026-09-25 (the
  embedded target must be added for that toolchain —
  `rustup target add thumbv7m-none-eabi --toolchain nightly-2026-09-25`).
- **Workspace shape:** `rtic-embedded-task/` — a Cargo workspace
  with `crates/<name>-core` (framework-free, `#![no_std]`,
  allocation-free: a validated, bounded, fixed-capacity item store
  with typed errors, unit + adversarial tests; its `Cargo.toml`
  dependency list is empty — a mechanical grep gate) and
  `crates/<name>-surface` (RTIC-owned: a host-testable lib holding
  the produce/consume task logic over the core store, and the
  target-gated `#[rtic::app]` binary in `src/main.rs`, plus
  `memory.x`, `build.rs`, and the workspace `.cargo/config.toml`
  carrying `-Tlink.x` for the embedded target).
- **App discipline:** resources are declared once — the core store
  is the single `#[shared]` resource; tasks name the resources
  they access; every shared access goes through `.lock()` (the
  documented SRP ceiling pattern), never a raw static. Software
  tasks are `async fn`s spawned with `task::spawn()`; hardware
  tasks bind interrupts with `binds =`. `init` returns the
  resources and spawns the first software task. A core rejection
  is a typed value the task handles, never a panic.
- **Gate discipline (two-legged):** the core crate builds and
  tests on the host (`cargo test --locked -p <name>-core`); the
  surface builds for the embedded target
  (`cargo build --locked --target thumbv7m-none-eabi -p <name>-surface`).
  The surface runtime test is the book's documented QEMU route
  (qemu-system-arm, lm3s6965evb, semihosting exit) — claimed only
  when a run actually happened. No window, no display, no server.

## Checked procedures

### Create an embedded app from the scaffold

1. Copy `ardor/scaffolds/rtic-embedded-task/` (or render the
   wannier cell `cells/rust/templates/rtic/embedded-task` with
   `wannier copy --defaults`) to the new project's home; rename
   the crates if needed, keeping the `-core` / `-surface` split.
2. Add the embedded target to the pinned toolchain:
   `rustup target add thumbv7m-none-eabi --toolchain nightly-2026-09-25`.
3. State the domain in the core crate first (types, validation,
   bounded store, typed errors) with its tests; the core must
   build and test with no RTIC present:
   `cargo test --locked -p <name>-core`.
4. Author the app in the surface: task-logic helpers in the lib,
   the `#[rtic::app]` module in `main.rs` (device, dispatchers,
   resources, `init` spawning the first task, producer/consumer
   tasks locking the shared store, `idle`).
5. Run the two-legged gate: host core tests + surface target
   build; then the QEMU run of the built ELF asserting the
   semihosting output lines and the success exit.

### Add a surface unit (a new task)

1. If the task manipulates domain state, add the operation to the
   core first, with a test (a mutation is a validated core
   operation returning the typed error).
2. Add the task-logic helper to the surface lib and host-test it.
3. Add the task: a software task (`#[task(priority = N, shared = [..])]`
   on an `async fn`, spawned from `init` or another task — check
   the `dispatchers` list covers priority N, one dispatcher per
   priority level) or a hardware task (`binds = InterruptName` —
   the name must exist in the PAC). Shared accesses use `.lock()`;
   never `.await` while holding a lock.
4. Rebuild `--locked` for the target and re-run the full gate
   (core tests, surface target build, QEMU run).

### Upgrade the framework version

1. Re-run the census method for `rtic` (crates.io API
   `max_stable_version` + the matching version object's
   `license`); file the delta against CENSUS.md row 25 — never
   bump silently.
2. Read the official book/release material for the step; change
   the pin to the new `=<version>` (and re-check the backend
   feature name and companion pins against their crates.io
   records in the same act), regenerate `Cargo.lock`, and commit
   the lockfile with the pin change.
3. Re-run the two-legged gate + QEMU run and the theodolite
   validation of the template Rust; record the upgrade in the
   scaffold README's census citation and in this skill's shape
   section in the same act.

## Pitfalls / failure catalogue

- **RTIC leaks into the core crate** — an `rtic::` type in core
  state makes the core unbuildable off-target and un-reusable.
  Catch: the grep gate on the core crate's `Cargo.toml` (no
  dependencies at all) plus `cargo test -p <name>-core` on host.
- **No backend feature** — `rtic` 2.4.0 enables 0 of its 8
  features by default; without exactly one backend feature the
  app does not build. Catch: the digest's feature graph; the
  scaffold selects `thumbv7-backend` only, target-gated.
- **Missing dispatcher** — a software-task priority level with no
  free interrupt in `dispatchers` is a compile error. Catch:
  count distinct software-task priorities before building.
- **Awaiting under a lock** — the compiler rejects `.await` while
  a resource is held (SRP LIFO). Catch: keep critical sections
  synchronous and short; spawn/await outside the lock.
- **Priority-0 software task with `idle`** — cannot co-exist.
  Catch: background software work uses priority ≥ 1, or lives in
  `idle` itself.
- **Missing linker plumbing** — no `memory.x` / `-Tlink.x` means
  the target link fails or misplaces sections; RTIC replaces
  `#[entry]`, not the cortex-m-rt linker contract. Catch: the
  scaffold carries `memory.x`, `build.rs`, and
  `.cargo/config.toml`; a clean target build is the gate.
- **Host-building the app binary** — `main.rs`'s app module is
  target-gated (`cfg(all(target_arch = "arm", target_os = "none"))`)
  with a host stub `main`; removing the gate breaks host
  `cargo test` for the workspace. Catch: keep the gate; the lib's
  task logic is the host-tested surface.
- **Fabricated runtime PASS** — a compile gate is not a run.
  Catch: the QEMU route is claimed only with its run log
  (semihosting output + EXIT_SUCCESS); otherwise the runtime leg
  is recorded HELD-UNTESTED with the boundary named.

## Gate list

- Scaffold (two-legged): core `cargo build --locked` +
  `cargo test --locked` on host; surface
  `cargo build --locked --target thumbv7m-none-eabi` — under the
  primo heavy broker, declared peak 12 GiB; verdicts from in-log
  output. Plus the QEMU run of the surface ELF (documented route)
  when qemu-system-arm is present.
- Core purity: grep of the core crate's `Cargo.toml`
  `[dependencies]` section for `rtic` (any dependency) — zero hits.
- Theodolite: zero error diagnostics over every template Rust
  file (scaffold + rendered wannier payload), planted-error
  control caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail control
  TRIPPED.
- Boudoir: enrolment of `fw-rtic` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "rtic" returns
  `local-rtic`.
