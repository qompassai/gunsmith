---
name: local-relm4
description: >-
  Work on Relm4 0.11.0 desktop apps in the estate shape: a
  framework-free core crate holding the domain store, and a surface
  crate that alone pins relm4 at =0.11.0, owns the model, the
  message enum, and a manual SimpleComponent implementation
  presenting the core store's items, exercised headlessly by
  driving the component's message logic directly (GTK widget
  construction is compile-gated only — Relm4 documents no
  in-process test route). Covers the Elm-style component model,
  the RelmApp entry point, the error-as-model-state discipline,
  the feature graph (default features only), and checked
  procedures for creating a desktop app from the ardor scaffold /
  wannier cell, adding a surface unit, and upgrading the pinned
  version. Use when writing or reviewing a Relm4 app, a
  SimpleComponent or Component implementation, a RelmApp bootstrap,
  or a GTK4 desktop surface. Trigger keywords: relm4,
  SimpleComponent, Component, RelmApp, ComponentSender, view!,
  desktop-app, GTK4.
metadata:
  origin_lane: rust-framework-templates-w3-relm4-20261213
  content_label: sfw
---

# Relm4 — the estate desktop-app shape (core/surface, logic-tested headlessly)

One job: every Relm4 surface in this estate keeps the same shape
— domain logic in a framework-free core crate that never names
Relm4 or GTK, and all Relm4 contact (model, messages, the
`SimpleComponent` implementation, widget construction, the
`RelmApp` entry point) in one surface crate pinned to the census
version — so the core tests anywhere, the component's message
logic tests headlessly with no display, and a Relm4 upgrade is
one pinned-version event, never a treasure hunt.

Authored 2026-12-13 by the Rust framework templates programme,
wave W3 (the Relm4 lane; record:
`~/workspace/rust-framework-templates-20261212/W3-Relm4-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 17 — Relm4, version of record **0.11.0**
(`"max_stable_version": "0.11.0"`, crates.io API), licence
`"Apache-2.0 OR MIT"`. Docs digested from official sources only
(https://relm4.org book/stable, https://docs.rs/relm4 at 0.11.0)
into `references/docs-digest.md`. Companion artefacts: wannier
cell `cells/rust/templates/relm4/desktop-app` (wannier repo),
boudoir link-record id `fw-relm4`
(`catalogue/templates/fw-relm4.json`), ardor scaffold
`ardor/scaffolds/relm4-desktop-app/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (0.11.0)
  digest of the official Relm4 docs: core types/traits and entry
  points, the manual and macro component shapes, the Elm update
  loop, the error model (no error channel — errors are model
  state), the documented headless boundary and the estate's
  logic-level test route, the full feature graph the scaffold's
  feature set is chosen against, the core/surface split notes,
  and digest-level pitfalls — every claim cited to its official
  page (URL + section).

## The shape of record

- **Pin:** `relm4 = "=0.11.0"` in the surface crate only, with
  **default features only** (`macros` + `gnome_42`). Edition 2024
  in every crate; `license = "Apache-2.0"` in every estate
  package; toolchain pin `rust-toolchain.toml` = estate pin
  nightly-2026-09-25. System prerequisite: GTK4 (pkg-config
  `gtk4`) for the surface build; the core builds anywhere.
- **Workspace shape:** `relm4-desktop-app/` — a Cargo workspace
  with `crates/<name>-core` (framework-free: a validated, bounded
  in-memory item store with typed errors, unit + adversarial
  tests; its `Cargo.toml` dependency list contains no Relm4 or
  GTK crate — a mechanical grep gate) and
  `crates/<name>-surface` (Relm4-owned: the model + message enum,
  a manual `SimpleComponent` impl, widget construction, `main`).
- **Component discipline:** the surface uses the book's manual
  `SimpleComponent` shape (no macro-generated code in the gate):
  associated types `Init = ItemStore`, `Input = AppMsg`,
  `Output = ()`, `Root = gtk::Window`, `Widgets` holding exactly
  the widgets `update_view` touches. Message handling lives in a
  plain inherent method (`ItemsApp::apply`) that
  `SimpleComponent::update` delegates to — that delegation is
  what makes the logic headlessly testable.
- **Error discipline:** the component trait has no error channel
  (`update` returns `()`), so a rejected core operation is
  recorded in the model (`last_error`) and rendered by
  `update_view` — never `unwrap()`ed in `update`.
- **Headless gate discipline:** tests construct the model from a
  seeded store and drive `apply` with messages (valid add,
  invalid name, duplicate id, unknown remove), asserting on the
  store and the error state. **Boundary:** `init`/`init_root`
  widget construction and the `RelmApp::run` loop are
  compile-gated only; they run on a real display, never in the
  gate. No window is opened by any test.

## Checked procedures

### Create a desktop app from the scaffold

1. Copy `ardor/scaffolds/relm4-desktop-app/` (or render the
   wannier cell `cells/rust/templates/relm4/desktop-app` with
   `wannier copy --defaults`) to the new project's home; rename
   the crates if the project needs its own names, keeping the
   `-core` / `-surface` suffix split.
2. State the domain in the core crate first (types, validation,
   bounded store, typed errors) with its tests; the core must
   build and test with no Relm4 present:
   `cargo test --locked -p <name>-core`.
3. Author the component in the surface: model holding the core
   store, message enum, message logic in `apply`, the
   `SimpleComponent` impl delegating `update` to `apply`, widget
   construction in `init`, `update_view` rendering model state.
4. Wire the entry point: `main` runs
   `RelmApp::new("<app id>").run::<ItemsApp>(seeded_store)`.
5. Run the full gate: `cargo build --locked` +
   `cargo test --locked` for both crates (on primo: under the
   heavy broker, cargo/test class, declared peak 12 GiB).

### Add a surface unit (a new message or shown value)

1. If the unit is domain logic, add it to the core first, with a
   test (a shown value is a core getter; a mutation is a
   validated core operation returning the typed error).
2. Add the message variant and its `apply` arm in the surface;
   extend `update_view` if the new state is shown (store the
   widget it touches in `Widgets` at `init`).
3. Extend the headless test: drive the new message through
   `apply` and assert on the model (and that a rejected core
   input lands in `last_error`, not a panic).
4. Rebuild `--locked` and re-run the full gate.

### Upgrade the framework version

1. Re-run the census method for `relm4` (crates.io API
   `max_stable_version` + the matching version object's
   `license`); file the delta against CENSUS.md row 17 — never
   bump silently.
2. Read the official migration notes for the step (the book's
   migrations section); check whether docs.rs renders the new
   version's API docs (0.11.0's failed to build). Change the pin
   to the new `=<version>`, regenerate `Cargo.lock`, and commit
   the lockfile with the pin change.
3. Re-run the full build+test gate and the theodolite validation
   of the template Rust; record the upgrade in the scaffold
   README's census citation and in this skill's shape section in
   the same act.

## Pitfalls / failure catalogue

- **Relm4 or GTK leaks into the core crate** — a `relm4::` or
  widget type in core state makes the core untestable without
  GTK and un-reusable. Catch: the grep gate on the core crate's
  `Cargo.toml` (no `relm4`/`gtk` dependency) plus
  `cargo test -p <name>-core`.
- **`unwrap()` on a core result inside `update`** — the trait
  has no error channel; a panic in `update` kills the app on
  user input. Catch: every core call in `apply` matches on the
  typed error and records it in the model.
- **Testing through `RelmApp::run` or widget construction** —
  GTK init needs a display; a headless gate that opens a window
  fails or hangs in CI. Catch: tests drive `apply` only; the
  boundary is named in the surface crate doc.
- **Sender clones in signal closures** — widget closures must
  own a cloned `ComponentSender` (`gtk::glib::clone!` with
  `#[strong]`), per the book's first-app shape; a borrowed
  sender does not outlive `init`. Catch: the manual shape in
  the scaffold; a borrow fails to compile, which is the point.
- **Widgets struct missing a widget `update_view` touches** —
  GTK keeps children alive, but only stored widgets can be
  updated. Catch: `Widgets` holds exactly the label the view
  refreshes; new shown state extends `Widgets` in the same
  change.
- **Feature creep** — enabling `libadwaita`/`gnome_*` "just in
  case" changes the available gtk4-rs API surface across the
  whole tree. Catch: the scaffold's feature set is chosen
  against the digest's feature graph; a new feature lands with
  its reason in the README.
- **docs.rs citations for 0.11.0 items** — docs.rs failed to
  build this version's API docs; an item-page citation for
  0.11.0 does not exist. Catch: cite the book (relm4.org) or
  the crate page; the digest records the failure.
- **`#![forbid(unsafe_code)]` in the surface crate** — gtk4-rs
  and Relm4 are safe-API crates, so the template keeps `forbid`
  in both crates; if a future version's generated or macro code
  carries an `#[allow(unsafe_code)]` that a `forbid` rejects
  (the Slint E0453 lesson), the surface drops to `deny` with
  the reason commented and the core keeps `forbid`.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked`
  (both crates) under the primo heavy broker, declared peak
  12 GiB; verdicts from in-log output. The test count includes
  the surface headless tests driving the component's message
  logic through `apply`.
- Core purity: grep of the core crate's `Cargo.toml`
  `[dependencies]` section for `relm4`/`gtk` — zero hits.
- Theodolite: zero error diagnostics over every template Rust
  file (scaffold + rendered wannier payload), planted-error
  control caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail
  control TRIPPED.
- Boudoir: enrolment of `fw-relm4` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "relm4" returns
  `local-relm4`.
