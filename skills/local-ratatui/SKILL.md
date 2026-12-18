---
name: local-ratatui
description: >-
  Work on ratatui 0.30.2 terminal user interfaces in the estate
  shape: a framework-free core crate holding the domain store, and
  a surface crate that alone pins ratatui at =0.30.2, owns the app
  struct and its widget tree (list + status bar) over a terminal
  backend, and is exercised headlessly through ratatui's
  documented TestBackend route (draw into a TestBackend terminal,
  assert on the buffer contents) in tests. Covers the
  immediate-rendering app model, the run()/init()/restore() entry
  points, the feature graph (defaults = crossterm 0.29 backend,
  all-widgets, macros, layout-cache), and checked procedures for
  creating a TUI app from the ardor scaffold / wannier cell,
  adding a surface unit, and upgrading the pinned version. Use
  when writing or reviewing a ratatui app, a Terminal draw loop,
  a Frame render function, or a widget tree. Trigger keywords:
  ratatui, crossterm, TestBackend, Terminal, Frame, TUI, tui-app.
metadata:
  origin_lane: rust-framework-templates-w4-ratatui-20261213
  content_label: sfw
---

# ratatui — the estate tui-app shape (core/surface, headless-tested)

One job: every ratatui surface in this estate keeps the same
shape — domain logic in a framework-free core crate that never
names ratatui, and all ratatui contact (the app struct, the
widget tree, the draw/event loop, backend choice) in one surface
crate pinned to the census version — so the core tests anywhere,
the whole UI renders headlessly through `TestBackend` in plain
`cargo test`, and a ratatui upgrade is one pinned-version event,
never a treasure hunt.

Authored 2026-12-13 by the Rust framework templates programme,
wave W4 (the ratatui lane; record:
`~/workspace/rust-framework-templates-20261212/W4-Ratatui-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 20 — ratatui, version of record **0.30.2**
(`"max_stable_version": "0.30.2"`, crates.io API), licence
`"MIT"`. Docs digested from official sources only
(https://docs.rs/ratatui at 0.30.2, https://ratatui.rs) into
`references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/ratatui/tui-app` (wannier repo), boudoir
link-record id `fw-ratatui` (`catalogue/templates/fw-ratatui.json`),
ardor scaffold `ardor/scaffolds/ratatui-tui-app/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (0.30.2)
  digest of the official ratatui docs: core types and entry
  points, the immediate-rendering app model, layout/text/style,
  the error model, the documented TestBackend headless test
  route, the full feature graph the scaffold's feature set is
  chosen against, the core/surface split notes, and digest-level
  pitfalls — every claim cited to its official page (URL +
  section).

## The shape of record

- **Pin:** `ratatui = "=0.30.2"` in the surface crate only, with
  the census citation in the crate doc and README; default
  features kept (docs.rs: 21 flags, 7 on by default — the default
  set selects the crossterm backend at crossterm_0_29, plus
  `std`, `all-widgets`, `widget-calendar`, `macros`,
  `layout-cache`, `underline-color`). Companion of record:
  crossterm 0.29.0 (MIT), reached through ratatui's re-export —
  no direct crossterm dependency is declared. No optional or
  unstable feature is selected. Edition 2024 in every crate;
  `license = "Apache-2.0"` in every estate package; toolchain
  pin `rust-toolchain.toml` = estate pin nightly-2026-09-25.
- **Workspace shape:** `ratatui-tui-app/` — a Cargo workspace
  with `crates/<name>-core` (framework-free: a validated, bounded
  in-memory item store with typed errors, unit + adversarial
  tests; its `Cargo.toml` dependency list contains no ratatui
  crate — a mechanical grep gate) and `crates/<name>-surface`
  (ratatui-owned: the `TuiApp` struct, its `render(frame)`
  widget tree, and a `main.rs` event loop on `ratatui::run`).
- **App discipline:** the widget tree is an inherent method
  `render(&self, frame: &mut Frame)` — a vertical `Layout`
  (list area `Min(0)`, status bar `Length(1)`), a bordered `List`
  of the core items, and a status `Paragraph`. The validated add
  interaction is a factored inherent method (`add_draft`) that
  the event loop and the tests both call — one validation path,
  no test-only duplicate. View-local state (draft text, last
  error) lives on the app struct; domain state lives only in the
  core store (immediate rendering keeps no state for you).
- **Headless gate discipline:** tests construct
  `Terminal::new(TestBackend::new(40, 8))`, draw the app with
  `terminal.draw(|frame| app.render(frame))`, and assert on the
  backend buffer's cell symbols (the seeded items, the count in
  the status bar, the recorded error after a rejected add). No
  real terminal, no display, no event source is ever opened.

## Checked procedures

### Create a TUI app from the scaffold

1. Copy `ardor/scaffolds/ratatui-tui-app/` (or render the wannier
   cell `cells/rust/templates/ratatui/tui-app` with
   `wannier copy --defaults`) to the new project's home; rename
   the crates if the project needs its own names, keeping the
   `-core` / `-surface` suffix split.
2. State the domain in the core crate first (types, validation,
   bounded store, typed errors) with its tests; the core must
   build and test with no ratatui present:
   `cargo test --locked -p <name>-core`.
3. Author the widget tree in the surface: `render` laying out the
   core state's widgets; mutations go through factored inherent
   methods on the app struct.
4. Wire the entry point: `main.rs` calls `ratatui::run` with the
   draw/event loop (draw, read one crossterm event via
   `ratatui::crossterm::event`, quit key breaks with `Ok(())`);
   propagate the `std::io::Result`.
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a surface unit (a new shown value or interaction)

1. If the value or mutation is domain logic, add it to the core
   first, with a test (a shown value is a core getter; a mutation
   is a validated core operation returning the typed error).
2. Add the rendering/interaction in the surface: a widget in
   `render` reading the core value; a mutation goes through a
   factored inherent method the event loop calls (never
   validation logic inline in the draw closure).
3. Extend the headless test: draw through the TestBackend
   terminal, drive the factored method, draw again, assert the
   new buffer contents are what the terminal would show (and
   that a rejected input leaves the store unchanged and the
   status bar showing the error).
4. Rebuild `--locked` and re-run the full gate.

### Upgrade the framework version

1. Re-run the census method for `ratatui` (crates.io API
   `max_stable_version` + the matching version object's
   `license`); file the delta against CENSUS.md row 20 — never
   bump silently. Check which crossterm line the new version's
   default backend selects (0.28 vs 0.29 was a feature-level
   split in 0.30.2) and re-derive the companion pin from the new
   version's dependency record.
2. Read the new version's docs for the entry-point and backend
   surface first (the 0.30 `run()` addition and the workspace
   reorganization into ratatui-core/widgets/backend crates are
   the shape of change to expect); change the pin to the new
   `=<version>`, regenerate `Cargo.lock`, and commit the lockfile
   with the pin change.
3. Re-run the full build+test gate and the theodolite validation
   of the template Rust; record the upgrade in the scaffold
   README's census citation and in this skill's shape section in
   the same act.

## Pitfalls / failure catalogue

- **ratatui leaks into the core crate** — a `ratatui::` type in
  core state makes the core untestable without the framework and
  un-reusable. Catch: the grep gate on the core crate's
  `Cargo.toml` (no `ratatui` dependency) plus
  `cargo test -p <name>-core`.
- **Terminal never restored** — an early `return` between a
  manual `init()` and `restore()` leaves the user's terminal in
  raw mode / alternate screen. Catch: use `ratatui::run` (it
  restores on exit, panic hooks included) unless setup must
  surround code outside the closure.
- **Continuing after a draw error** — after `try_draw` errors,
  the terminal, cursor, and buffers are not promised in sync.
  Catch: propagate the `io::Result` and exit through the
  restoring path (digest §6).
- **Assuming resize redraws** — ratatui does not redraw on
  resize; the loop must draw again, and layout comes from the
  backend's size at render time. Catch: the loop always draws
  before reading the next event.
- **Two backends enabled** — the docs warn an app generally uses
  one backend; enabling termion/termina/termwiz alongside the
  default crossterm drags in unused backends. Catch: the feature
  set is chosen against the digest's feature graph; a backend
  switch is a pin-change event with its reason in the README.
- **Unstable features for ordinary needs** — `unstable-*` APIs
  "may change in the future" by their own description. Catch:
  none are selected in the template; adding one needs a named
  need.
- **State kept in the render closure** — immediate rendering
  rebuilds the whole tree each frame; a value that must persist
  belongs on the app struct or in the core store, never in a
  closure local. Catch: `render` takes `&self`; persistence
  changes go through the factored mutation methods.
- **TestBackend used for single-widget unit tests** — the docs
  prefer direct `Buffer` tests for individual widgets;
  TestBackend is for whole-UI integration tests. Catch: surface
  tests assert whole-frame buffer contents; a future custom
  widget gets a Buffer test of its own.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output. The test count includes the
  surface headless tests drawing the app through `TestBackend`.
- Core purity: grep of the core crate's `Cargo.toml`
  `[dependencies]` section for `ratatui` — zero hits.
- Theodolite: zero error diagnostics over every template Rust
  file (scaffold + rendered wannier payload), planted-error
  control caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail
  control TRIPPED.
- Boudoir: enrolment of `fw-ratatui` validates under boudoir's
  own catalogue law; wrong-hash refusal control on a scratch
  copy.
- Discoverability: `muse.skill_search` for "ratatui" returns
  `local-ratatui`.
