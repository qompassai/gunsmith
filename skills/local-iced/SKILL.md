---
name: local-iced
description: >-
  Work on Iced 0.14.0 desktop applications in the estate shape: a
  framework-free core crate holding the domain store, and a surface
  crate that alone pins iced at =0.14.0, owns the Elm-style
  new/update/view triplet wired through the documented
  iced::application builder, and is exercised headlessly by driving
  update directly and through the documented iced_test Simulator.
  Covers the core types and entry points, the Task/Subscription
  model, the iced::Error startup-error model, the full feature
  graph (default features only), and checked procedures for
  creating a desktop app from the ardor scaffold / wannier cell,
  adding a surface unit, and upgrading the pinned version. Use when
  writing or reviewing an Iced app, a Message enum, an update/view
  pair, or a headless GUI test. Trigger keywords: iced, Element,
  Message, Task, Subscription, iced_test, Simulator, desktop-app,
  Elm architecture.
metadata:
  origin_lane: rust-framework-templates-w3-iced-20261213
  content_label: sfw
---

# Iced — the estate desktop-app shape (core/surface, headless-tested)

One job: every Iced surface in this estate keeps the same shape
— domain logic in a framework-free core crate that never names
Iced, and all Iced contact (the state struct, the `Message` enum,
`update`/`view`, the `iced::application` builder) in one surface
crate pinned to the census version — so the core tests anywhere,
the app logic is exercised headlessly by driving `update` and the
`iced_test` `Simulator` in plain `cargo test`, and an Iced upgrade
is one pinned-version event, never a treasure hunt.

Authored 2026-12-13 by the Rust framework templates programme, wave
W3 (the Iced lane; record:
`~/workspace/rust-framework-templates-20261212/W3-Iced-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 15 — Iced, version of record **0.14.0**
(`"max_stable_version": "0.14.0"`, crates.io API), licence `"MIT"`.
Docs digested from official sources only (https://iced.rs,
https://docs.rs/iced at 0.14.0, https://docs.iced.rs/iced_test)
into `references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/iced/desktop-app` (wannier repo), boudoir
link-record id `fw-iced` (`catalogue/templates/fw-iced.json`),
ardor scaffold `ardor/scaffolds/iced-desktop-app/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (0.14.0) digest
  of the official Iced docs: core types and entry points, the
  Pocket Guide bootstrap/app shape, the render model, the
  `iced::Error` model, the documented headless test route
  (`update` driving + `iced_test`), the full feature graph the
  scaffold's feature set is chosen against, the core/surface split
  notes, and digest-level pitfalls — every claim cited to its
  official page (URL + section).

## The shape of record

- **Pin:** `iced = "=0.14.0"` in the surface crate only, with
  **default features only** (the default set is `crisp`,
  `linux-theme-detection`, `thread-pool`, `tiny-skia`, `wayland`,
  `web-colors`, `wgpu`, `x11` via `wgpu-bare`; no optional feature
  gates any API this shape uses). The headless test companion is
  pinned as a dev-dependency: `iced_test = "=0.14.0"` (MIT,
  crates.io record quoted in the digest). Edition 2024 in every
  crate; `license = "Apache-2.0"` in every estate package;
  toolchain pin `rust-toolchain.toml` = estate pin
  nightly-2026-09-25.
- **Workspace shape:** `iced-desktop-app/` — a Cargo workspace with
  `crates/<name>-core` (framework-free: a validated, bounded
  in-memory item store with typed errors, unit + adversarial
  tests; its `Cargo.toml` dependency list contains no Iced crate —
  a mechanical grep gate) and `crates/<name>-surface` (Iced-owned:
  the app state wrapping the core store, the `Message` enum,
  `new`/`update`/`view`, a `main.rs` running the
  `iced::application` builder, and headless tests).
- **App discipline:** the Elm triplet is the whole model — state
  is one struct, every interaction is a `Message`
  (`#[derive(Debug, Clone)]`), `update(&mut state, message)`
  mutates, `view(&state) -> Element<'_, Message>` rebuilds the
  widget tree every call and stores no `Element` in state. `update`
  returns `()` until the first async surface unit, then it returns
  `Task<Message>` everywhere — never a mix. A core rejection is
  app state (a `last_error` shown by `view`), never a panic.
- **Headless gate discipline:** tests never open a window. They
  drive `update` directly with messages and assert on state, and
  they run the documented `iced_test` route: `simulator(view)`,
  `click`/`find` by text selector, `into_messages()` fed back
  through `update`. No display server, no runtime process in the
  gate.

## Checked procedures

### Create a desktop app from the scaffold

1. Copy `ardor/scaffolds/iced-desktop-app/` (or render the wannier
   cell `cells/rust/templates/iced/desktop-app` with
   `wannier copy --defaults`) to the new project's home; rename the
   crates if the project needs its own names, keeping the `-core` /
   `-surface` suffix split.
2. State the domain in the core crate first (types, validation,
   bounded store, typed errors) with its tests; the core must build
   and test with no Iced present:
   `cargo test --locked -p <name>-core`.
3. Author the app in the surface: the state struct wrapping the
   core store, the `Message` enum, `new`/`update`/`view` in the
   documented builder shape.
4. Wire the entry point: `main.rs` calls
   `iced::application(App::new, App::update, App::view).run()`.
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a surface unit (a new shown value or action)

1. If the value or action is domain logic, add it to the core
   first, with a test (a shown value is a core getter; a mutation
   is a validated core operation returning the typed error).
2. Add the message: a new `Message` variant, its `update` arm
   (core call; a rejection recorded as app state), and its `view`
   rendering (a widget producing the message, or a `text` showing
   the value).
3. Extend the headless tests: drive the new message through
   `update` and assert the state change; where the unit is a
   clickable widget, click it in the `Simulator` and assert the
   produced message and the rebuilt view (`find`).
4. Rebuild `--locked` and re-run the full gate.

### Upgrade the framework version

1. Re-run the census method for `iced` (crates.io API
   `max_stable_version` + the matching version object's `license`);
   file the delta against CENSUS.md row 15 — never bump silently.
2. Read the official release notes / migration material for the
   step; change the pin to the new `=<version>` (and the
   `iced_test` dev-pin in the same act — the companion versions
   move together), regenerate `Cargo.lock`, and commit the
   lockfile with the pin change.
3. Re-run the full build+test gate and the theodolite validation
   of the template Rust; record the upgrade in the scaffold
   README's census citation and in this skill's shape section in
   the same act.

## Pitfalls / failure catalogue

- **Iced leaks into the core crate** — an `iced::` type in core
  state makes the core untestable without the GUI stack and
  un-reusable. Catch: the grep gate on the core crate's
  `Cargo.toml` (no `iced` dependency) plus
  `cargo test -p <name>-core`.
- **`iced::Error` treated as a domain error channel** — its three
  variants (`ExecutorCreationFailed`, `WindowCreationFailed`,
  `GraphicsCreationFailed`) are shell startup failures only.
  Catch: domain failures are the core's typed errors, surfaced as
  app state; `iced::Result` appears only on `main`.
- **Feature-gated widget assumed present** — `canvas`, `markdown`,
  `qr_code`, `svg`, and the image widget are NOT in the default
  feature set. Catch: check the digest's feature graph before
  using a widget; a new feature lands with its reason in the
  README.
- **`tester` confused with `iced_test`** — the `tester` feature
  enables the in-app record/replay overlay (`iced_tester`); the
  documented headless test route is the separate `iced_test`
  crate's `Simulator`. Catch: the scaffold pins `iced_test` as a
  dev-dependency and never enables `tester` for tests.
- **An `Element` stored in state** — `view` returns
  `Element<'_, Message>` borrowed from `&State`; caching it fights
  the borrow checker and the model. Catch: rebuild the tree in
  every `view` call; state holds data only.
- **`Message` missing `Debug`/`Clone`** — the runtime requires
  both (the Pocket Guide's enum derives them). Catch: derive both
  on every message enum, including nested screen messages.
- **Testing through the window** — a test that opens a window or
  needs a display has left the documented surface and will flake
  headless. Catch: `update` driving + `Simulator` only.
- **`Simulator::find` with a substring** — the `&str` selector
  matches a widget by its exact text content, not a substring:
  `find("anvil")` fails against a row rendering `"#1 anvil"`
  (proven in this lane's build run 1, TEST_RC=101, 4/5 surface
  tests passing). Catch: select by the widget's full rendered
  text, or keep the value in its own `text` widget.
- **`#![forbid(unsafe_code)]` kept in both crates** — Iced's
  generated macro code is the framework's own; if a future
  version's generated code carries an `#[allow(unsafe_code)]` that
  a crate `forbid` rejects (the Slint E0453 lesson), the surface
  drops to `deny` with the reason commented and the core keeps
  `forbid`.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output. The test count includes the surface
  headless tests (direct `update` driving + `iced_test`
  `Simulator` assertions).
- Core purity: grep of the core crate's `Cargo.toml`
  `[dependencies]` section for `iced` — zero hits.
- Theodolite: zero error diagnostics over every template Rust
  file (scaffold + rendered wannier payload), planted-error
  control caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail control
  TRIPPED.
- Boudoir: enrolment of `fw-iced` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "iced" returns
  `local-iced`.
