---
name: local-egui
description: >-
  Work on egui 0.38.0 native/desktop apps in the estate shape: a
  framework-free core crate holding the domain store, and a surface
  crate that alone pins egui at =0.38.0 (arriving through
  eframe =0.38.0), owns the eframe::App implementation and the
  CentralPanel content, and is exercised headlessly through egui's
  documented Context::run_ui route (RawInput::default(), no
  viewport, no GPU) in tests. Covers the immediate-mode frame
  model, the eframe App shape (required method ui, not update),
  the feature graph (egui defaults off; eframe enables
  default_fonts), and checked procedures for creating a desktop
  app from the ardor scaffold / wannier cell, adding a surface
  unit, and upgrading the pinned version. Use when writing or
  reviewing an egui app, an eframe App, a Context frame, or a
  Ui widget tree. Trigger keywords: egui, eframe, Context,
  run_ui, run_pass, CentralPanel, immediate mode, desktop-app.
metadata:
  origin_lane: rust-framework-templates-w3-egui-20261213
  content_label: sfw
---

# egui — the estate desktop-app shape (core/surface, headless-tested)

One job: every egui surface in this estate keeps the same shape —
domain logic in a framework-free core crate that never names egui,
and all egui contact (the `eframe::App` impl, panels, widgets,
widget-local state) in one surface crate pinned to the census
version — so the core tests anywhere, the panel renders headlessly
through `Context::run_ui` in plain `cargo test`, and an egui
upgrade is one pinned-version event, never a treasure hunt.

Authored 2026-12-13 by the Rust framework templates programme, wave
W3 (the egui lane; record:
`~/workspace/rust-framework-templates-20261212/W3-egui-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 14 — egui, version of record **0.38.0**
(`"max_stable_version": "0.38.0"`, crates.io API), licence
`"MIT OR Apache-2.0"`. Docs digested from official sources only
(https://docs.rs/egui at 0.38.0, https://docs.rs/eframe at 0.38.0,
https://github.com/emilk/egui) into `references/docs-digest.md`.
Companion artefacts: wannier cell
`cells/rust/templates/egui/desktop-app` (wannier repo), boudoir
link-record id `fw-egui` (`catalogue/templates/fw-egui.json`),
ardor scaffold `ardor/scaffolds/egui-desktop-app/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (0.38.0) digest
  of the official egui + eframe docs: core types and entry points,
  the immediate-mode frame model (`run_ui`/`run_pass`), the eframe
  App shape, the documented headless test route, the error model,
  the full feature graph the scaffold's feature set is chosen
  against, the core/surface split notes, and digest-level
  pitfalls — every claim cited to its official page (URL +
  section).

## The shape of record

- **Pin:** `egui = "=0.38.0"` in the surface crate only, with the
  census citation in the crate doc and README; egui arrives through
  the companion pin `eframe = "=0.38.0"` (crates.io: eframe 0.38.0,
  MIT OR Apache-2.0), whose default features the template keeps —
  eframe enables egui's `default_fonts`, which a text-laying-out
  app needs. No egui feature is selected directly (egui 0.38.0 has
  15 flags, 0 on by default). Edition 2024 in every crate;
  `license = "Apache-2.0"` in every estate package; toolchain pin
  `rust-toolchain.toml` = estate pin nightly-2026-09-25.
- **Workspace shape:** `egui-desktop-app/` — a Cargo workspace with
  `crates/<name>-core` (framework-free: a validated, bounded
  in-memory item store with typed errors, unit + adversarial
  tests; its `Cargo.toml` dependency list contains no egui crate —
  a mechanical grep gate) and `crates/<name>-surface` (egui-owned:
  the `DesktopApp` type implementing `eframe::App`, the
  CentralPanel content, and a `main.rs` calling
  `eframe::run_native`).
- **App discipline:** the panel content is an inherent method
  `show_panel(&mut self, ui: &mut egui::Ui)`; `eframe::App::ui`
  delegates to it. The validated add interaction is an inherent
  method (`add_draft`) that the button click calls and tests call
  — one validation path, no test-only duplicate. Widget-local
  state (draft text, last error) lives on the app struct; domain
  state lives only in the core store (egui stores no state for
  you).
- **Headless gate discipline:** tests construct
  `egui::Context::default()`, run frames with
  `ctx.run_ui(egui::RawInput::default(), |ui| app.show_panel(ui))`,
  and assert on the returned `FullOutput` (shapes non-empty) plus
  the app/core state after `add_draft`. No window, no GPU, no
  display, no simulated clicks (interaction is computed from the
  previous frame's rects, so click simulation needs two frames and
  pixel coordinates — the factored-method route is the stable one).

## Checked procedures

### Create a desktop app from the scaffold

1. Copy `ardor/scaffolds/egui-desktop-app/` (or render the wannier
   cell `cells/rust/templates/egui/desktop-app` with
   `wannier copy --defaults`) to the new project's home; rename the
   crates if the project needs its own names, keeping the `-core` /
   `-surface` suffix split.
2. State the domain in the core crate first (types, validation,
   bounded store, typed errors) with its tests; the core must build
   and test with no egui present:
   `cargo test --locked -p <name>-core`.
3. Author the panel in the surface: `show_panel` content (heading,
   rows for the core items, the draft editor, the add button, the
   error label), with `eframe::App::ui` delegating to it.
4. Wire the entry point: `main.rs` builds `NativeOptions::default()`
   and calls `eframe::run_native` with a `CreationContext` closure
   returning the app; propagate the `eframe::Result`.
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a surface unit (a new shown value or interaction)

1. If the value or mutation is domain logic, add it to the core
   first, with a test (a shown value is a core getter; a mutation
   is a validated core operation returning the typed error).
2. Add the rendering/interaction in the surface: a widget in
   `show_panel` reading the core value; a mutation goes through a
   factored inherent method the widget calls (never validation
   logic inline in the widget closure).
3. Extend the headless test: run a frame via `run_ui`, drive the
   factored method, run another frame, assert the new state is
   what the panel would show (and that a rejected input leaves
   the store unchanged and records the error).
4. Rebuild `--locked` and re-run the full gate.

### Upgrade the framework version

1. Re-run the census method for `egui` AND `eframe` (crates.io API
   `max_stable_version` + the matching version object's `license`
   for each); file the delta against CENSUS.md row 14 — never bump
   silently. egui has breaking changes every release by its own
   docs, so budget a migration read.
2. Read the new version's docs for the frame/App surface first
   (the 0.38 renames — `Context::run` → `run_ui`, `App::update` →
   `App::ui` — are the shape of break to expect); change both pins
   to the new `=<version>` together, regenerate `Cargo.lock`, and
   commit the lockfile with the pin change.
3. Re-run the full build+test gate and the theodolite validation
   of the template Rust; record the upgrade in the scaffold
   README's census citation and in this skill's shape section in
   the same act.

## Pitfalls / failure catalogue

- **egui leaks into the core crate** — an `egui::` type in core
  state makes the core untestable without the framework and
  un-reusable. Catch: the grep gate on the core crate's
  `Cargo.toml` (no `egui`/`eframe` dependency) plus
  `cargo test -p <name>-core`.
- **`Context::run` / `App::update` written from older examples** —
  neither exists in 0.38.0 (E0599 / trait-impl mismatch). Catch:
  the digest §3/§4 names the current signatures; check any copied
  snippet against the pinned docs first.
- **No fonts in a bare-egui test** — egui's `default_fonts` is off
  by default; without fonts (or a `FontProvider`) text does not
  lay out. Catch: the surface takes egui through eframe (which
  enables `default_fonts`); a future direct-egui surface must
  enable the feature explicitly.
- **State kept in the widget tree** — egui stores nothing between
  frames; a value rebuilt inside the panel closure each frame is
  a value that resets each frame. Catch: state lives on the app
  struct or in the core store, never as a closure local that must
  persist.
- **Dropped `FullOutput` panics** — epaint panics when a
  `FullOutput` is dropped with unapplied texture deltas ("Dropped
  TexturesDelta with 1 unapplied deltas"); a headless test paints
  nothing, so it must call `output.textures_delta.clear()` before
  the drop. Proven by this lane's build-gate run 1 (all 3 headless
  tests panicked at the drop, none at an assertion). Catch: the
  frame helper clears the delta as its last act.
- **Simulated-click tests** — interaction is decided from the
  previous frame's rects, so a one-frame click test clicks
  nothing and passes vacuously or flakes. Catch: drive the
  factored interaction method + `run_ui` frames (the gate
  discipline above); if a click test is ever added, it runs two
  frames and asserts the store changed.
- **Feature creep** — enabling `persistence`/`serde`/`experimental`
  "just in case" changes semantics (and `experimental` carries
  breaking risk by its own description). Catch: the feature set is
  chosen against the digest's feature graph; a new feature lands
  with its reason in the README.
- **`#![forbid(unsafe_code)]` kept in both crates** — eframe/wgpu
  generated code is the framework's own; if a future version's
  generated code carries an `#[allow(unsafe_code)]` that a crate
  `forbid` rejects (the Slint E0453 lesson), the surface drops to
  `deny` with the reason commented and the core keeps `forbid`.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output. The test count includes the surface
  headless tests driving the app through `Context::run_ui`.
- Core purity: grep of the core crate's `Cargo.toml`
  `[dependencies]` section for `egui`/`eframe` — zero hits.
- Theodolite: zero error diagnostics over every template Rust file
  (scaffold + rendered wannier payload), planted-error control
  caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail control
  TRIPPED.
- Boudoir: enrolment of `fw-egui` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "egui" returns
  `local-egui`.
