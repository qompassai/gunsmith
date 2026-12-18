---
name: local-sycamore
description: >-
  Work on Sycamore 0.9.4 web frontends in the estate shape: a
  framework-free core crate holding the domain store, and a surface
  crate that alone pins sycamore at =0.9.4, owns the #[component]
  tree and view! markup, and is exercised headlessly through
  Sycamore's documented render_to_string SSR route in native tests
  (the web backend selects SSR on non-wasm targets). Covers the
  Reactivity v3 signal model, the component/render model, the
  feature graph (default features only), and checked procedures for
  creating a web app from the ardor scaffold / wannier cell, adding
  a surface unit, and upgrading the pinned version. Use when writing
  or reviewing a Sycamore app, a view! tree, a signal, or an SSR
  render. Trigger keywords: sycamore, view!, create_signal,
  render_to_string, SSR, web-app, fine-grained reactivity.
metadata:
  origin_lane: rust-framework-templates-w2-sycamore-20261212
  content_label: sfw
---

# Sycamore — the estate web-app shape (core/surface, SSR-tested)

One job: every Sycamore surface in this estate keeps the same shape
— domain logic in a framework-free core crate that never names
Sycamore, and all Sycamore contact (components, `view!`, signals,
render entry points) in one surface crate pinned to the census
version — so the core tests anywhere, the page renders headlessly
through SSR in plain `cargo test`, and a Sycamore upgrade is one
pinned-version event, never a treasure hunt.

Authored 2026-12-12 by the Rust framework templates programme, wave
W2 (the Sycamore lane; record:
`~/workspace/rust-framework-templates-20261212/W2-Sycamore-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 12 — Sycamore, version of record **0.9.4**
(`"max_stable_version": "0.9.4"`, crates.io API), licence `"MIT"`.
Docs digested from official sources only (https://sycamore.dev,
https://docs.rs/sycamore at 0.9.4) into `references/docs-digest.md`.
Companion artefacts: wannier cell
`cells/rust/templates/sycamore/web-app` (wannier repo), boudoir
link-record id `fw-sycamore` (`catalogue/templates/fw-sycamore.json`),
ardor scaffold `ardor/scaffolds/sycamore-web-app/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (0.9.4) digest of
  the official Sycamore docs: core types and entry points, the
  Reactivity v3 signal model, the component/render model, the SSR
  headless test route, the error model, the full feature graph the
  scaffold's feature set is chosen against, the core/surface split
  notes, and digest-level pitfalls — every claim cited to its
  official page (URL + section).

## The shape of record

- **Pin:** `sycamore = "=0.9.4"` in the surface crate only, with
  **default features only** (the default set is `web` +
  `wasm-bindgen-interning`; SSR needs no optional feature — the web
  backend selects SSR by target). Edition 2024 in every crate;
  `license = "Apache-2.0"` in every estate package; toolchain pin
  `rust-toolchain.toml` = estate pin nightly-2026-09-25.
- **Workspace shape:** `sycamore-web-app/` — a Cargo workspace with
  `crates/<name>-core` (framework-free: a validated, bounded
  in-memory item store with typed errors, unit + adversarial tests;
  its `Cargo.toml` dependency list contains no Sycamore crate — a
  mechanical grep gate) and `crates/<name>-surface` (Sycamore-owned:
  the `#[component]` app tree, a `main.rs` that renders the page to
  stdout through `render_to_string`, and SSR tests).
- **Component discipline:** components are `#[component]` functions
  returning `View`, run once; state changes flow through signals
  (`create_signal`, `get`/`set`, `create_memo`, `create_effect`).
  Sub-trees that take data are ordinary functions returning `View`
  (static-list mapping: iterator → `view!` rows → collected view),
  so the template does not depend on the 0.9 props form
  (`#[derive(Props)]` struct or `inline_props`), which changes in
  0.10. Dynamic lists use `Keyed`/`Indexed`, never a closure that
  recreates every row.
- **Headless gate discipline:** the surface is tested on the native
  target, where the web backend is in SSR mode: tests call
  `sycamore::render_to_string` and assert on the HTML string. No
  browser, no server process, no Trunk in the gate.

## Checked procedures

### Create a web app from the scaffold

1. Copy `ardor/scaffolds/sycamore-web-app/` (or render the wannier
   cell `cells/rust/templates/sycamore/web-app` with
   `wannier copy --defaults`) to the new project's home; rename the
   crates if the project needs its own names, keeping the `-core` /
   `-surface` suffix split.
2. State the domain in the core crate first (types, validation,
   bounded store, typed errors) with its tests; the core must build
   and test with no Sycamore present:
   `cargo test --locked -p <name>-core`.
3. Author the component tree in the surface: a root `#[component]`
   app, sub-tree functions returning `View` for repeated data.
4. Wire the entry points: `main.rs` renders the seeded page via
   `render_to_string`; browser bootstraps use `sycamore::render`.
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a surface unit (a new shown value or section)

1. If the value is domain logic, add it to the core first, with a
   test (a shown value is a core getter; a mutation is a validated
   core operation returning the typed error).
2. Add the rendering in the surface: a new sub-tree function or
   component that reads the core value and returns `View`; repeated
   rows go through the static-list mapping (or `Keyed`/`Indexed`
   when the list is dynamic).
3. Extend the SSR test: assert the new value appears in the
   `render_to_string` output (and that a rejected core input does
   not).
4. Rebuild `--locked` and re-run the full gate.

### Upgrade the framework version

1. Re-run the census method for `sycamore` (crates.io API
   `max_stable_version` + the matching version object's `license`);
   file the delta against CENSUS.md row 12 — never bump silently.
2. Read the official migration guide for the step (0.9 → 0.10
   changes the props default and renames the signal traits);
   change the pin to the new `=<version>`, regenerate `Cargo.lock`,
   and commit the lockfile with the pin change.
3. Re-run the full build+test gate and the theodolite validation of
   the template Rust; record the upgrade in the scaffold README's
   census citation and in this skill's shape section in the same act.

## Pitfalls / failure catalogue

- **Sycamore leaks into the core crate** — a `sycamore::` type in
  core state makes the core untestable without the framework and
  un-reusable. Catch: the grep gate on the core crate's `Cargo.toml`
  (no `sycamore` dependency) plus `cargo test -p <name>-core`.
- **`render_to_string` called in DOM mode panics** — it is SSR-only;
  on wasm targets the backend is DOM. Catch: SSR calls live in
  native binaries and tests only; client code uses `render` /
  `hydrate`.
- **Props form assumed across versions** — 0.9 takes a `Props`
  struct or `#[component(inline_props)]`; 0.10 makes inline props
  the default and removes struct props. Catch: this template's
  no-props root + plain `View` functions sidestep the form; any new
  props use is checked against the pinned version's docs first.
- **Whole-list closure for a dynamic list** — every state change
  recreates every row. Catch: `Keyed` (unique key) or `Indexed`
  (by index) for dynamic lists; static mapping only for static data.
- **Signal leak in `Keyed` rows** — a signal created inside the
  keyed view closure lives until the parent scope is disposed.
  Catch: `on_cleanup` disposal beside the creation, per the Book.
- **`Signal::get` on a non-`Copy` value fails to compile** — the
  method copies. Catch: `get_clone` for owned values, or store
  `Copy` data in the signal.
- **Feature creep** — enabling `suspense`/`hydrate` "just in case"
  grows the wasm bundle and changes render semantics. Catch: the
  scaffold's feature set is chosen against the digest's feature
  graph; a new feature lands with its reason in the README.
- **`#![forbid(unsafe_code)]` kept in both crates** — Sycamore's
  generated macro code is the framework's own; if a future version's
  generated code carries an `#[allow(unsafe_code)]` that a crate
  `forbid` rejects (the Slint E0453 lesson), the surface drops to
  `deny` with the reason commented and the core keeps `forbid`.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output. The test count includes the surface
  SSR tests asserting on `render_to_string` output.
- Core purity: grep of the core crate's `Cargo.toml` `[dependencies]`
  section for `sycamore` — zero hits.
- Theodolite: zero error diagnostics over every template Rust file
  (scaffold + rendered wannier payload), planted-error control
  caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail control
  TRIPPED.
- Boudoir: enrolment of `fw-sycamore` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "sycamore" returns
  `local-sycamore`.
