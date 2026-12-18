---
name: local-dioxus
description: >-
  Work on Dioxus 0.7.10 web apps in the estate shape: every Dioxus app
  follows the core/surface split — a framework-free core crate owning
  the domain logic and its typed errors, and a surface crate that
  alone depends on Dioxus, pins dioxus at =0.7.10 and dioxus-ssr at
  =0.7.10, declares the component tree with rsx!, takes core data in
  as component props, and is tested headlessly through the documented
  SSR route (VirtualDom + dioxus_ssr::render). Covers the component /
  render model, the signals state model, the CapturedError error
  model, the feature graph the scaffold's feature set is chosen
  against, the idiomatic bootstrap, and checked procedures for
  creating a web app from the ardor scaffold / wannier cell, adding a
  component, and upgrading the pinned version. Use when writing or
  reviewing a Dioxus app, rsx! components, VirtualDom rendering, or a
  Rust web frontend. Trigger keywords: dioxus, rsx, component,
  VirtualDom, use_signal, dioxus-ssr, SSR, web app, launch.
metadata:
  origin_lane: rust-framework-templates-w2-dioxus-20261212
  content_label: sfw
---

# Dioxus — web frontend apps (core/surface web-app)

One job: every Dioxus app in this estate keeps the same shape —
domain logic in a framework-free core crate that never names Dioxus,
and all Dioxus contact (the `rsx!` component tree, props, hooks, the
VirtualDom lifecycle, the SSR render) in one surface crate pinned to
the census version — so the domain can be tested without a renderer,
the page can be tested headlessly through SSR without a browser or a
port, and a Dioxus upgrade is one pinned-version event, never a
treasure hunt.

Authored 2026-12-12 by the Rust framework templates programme, wave
W2 (the Dioxus lane; record:
`~/workspace/rust-framework-templates-20261212/W2-Dioxus-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 10 — Dioxus, crate `dioxus`, version of record **0.7.10**
(`"max_stable_version": "0.7.10"`, crates.io API), licence
`"license": "MIT OR Apache-2.0"`. Docs digested from official sources
only (https://docs.rs/dioxus at 0.7.10, https://docs.rs/dioxus-ssr at
0.7.10, https://dioxuslabs.com/learn/0.7/) into
`references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/dioxus/web-app` (wannier repo), boudoir
link-record id `fw-dioxus` (`catalogue/templates/fw-dioxus.json`),
ardor scaffold `ardor/scaffolds/dioxus-web-app/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (0.7.10) digest of
  the official Dioxus docs: core types/traits and entry points, the
  idiomatic bootstrap, the component/render model, the error model,
  the documented headless test route (SSR via dioxus-ssr), the
  feature graph (which API surface is feature-gated), the
  core/surface split notes, companion versions of record, and
  digest-level pitfalls — every claim cited to its official page
  (URL + section).

## The shape of record

- **Pins:** `dioxus = "=0.7.10"` in the surface crate only (exact-
  requirement fleet-pin discipline, following ardor's
  `rmcp = "=3.8.0"` precedent), with features `default` +
  `third-party-renderer` and NO platform feature (digest §7 records
  the graph this set is chosen against); companion
  `dioxus-ssr = "=0.7.10"` — the project's own SSR renderer,
  versioned in lockstep. Edition 2024 in every crate;
  `license = "Apache-2.0"` in every estate package; toolchain pin
  `rust-toolchain.toml` = estate pin nightly-2026-09-25.
- **Workspace shape:** `dioxus-web-app/` — a Cargo workspace with
  `crates/<name>-core` (framework-free: the validated domain service
  and its typed errors, unit + adversarial tests; its `Cargo.toml`
  dependency list contains no framework crate — a mechanical grep
  gate on the `[dependencies]` section) and
  `crates/<name>-surface` (Dioxus-owned: a library exposing the root
  component and `render_page(store) -> String`, plus a thin `main.rs`
  that renders the seeded page to stdout).
- **Component discipline:** components are functions returning
  `Element` built with `rsx!`; prop-taking components carry
  `#[component]`; core data enters the tree as owned props (a
  snapshot `Vec<Item>` via `VirtualDom::new_with_props`), never as a
  reference to the store — rendering stays deterministic, which the
  SSR hydration contract requires.
- **State discipline:** interactive state is signals (`use_signal`)
  inside components; domain state is the core store. A component
  never re-implements a domain rule — it renders core outcomes.
- **Error discipline:** core errors are a typed enum in the core
  crate; Dioxus's own fallible APIs use `dioxus::Result` /
  `CapturedError` (digest §5). Rendering is infallible by shape:
  fallible work happens in the core before the render.
- **Testing discipline:** surface tests render the real component
  tree headlessly by the documented SSR route — `VirtualDom` over
  the app component, `rebuild_in_place()`, `dioxus_ssr::render` —
  and assert on the HTML string: no browser, no server, no port.

## Checked procedures

### Create a web app from the scaffold

1. Copy `ardor/scaffolds/dioxus-web-app/` (or render the wannier
   cell `cells/rust/templates/dioxus/web-app` with
   `wannier copy "<repo>//cells/rust/templates/dioxus/web-app" <dst>
   --defaults`) to the new project's home; rename the crates if the
   app needs its own names, keeping the `-core` / `-surface` suffix
   split.
2. State the domain in the core crate first (types, validation
   bounds, the typed error enum) with its tests; the core must build
   and test with no Dioxus present:
   `cargo test --locked -p <name>-core`.
3. Bind the page in the surface library: the root component takes
   the core snapshot as props and renders it; add child components
   under `#[component]` as the tree grows.
4. Wire `main.rs`: construct core state, call the library's render
   entry (SSR shape) — or, for a live platform target, add exactly
   one platform feature and call `dioxus::launch(app)`; that is a
   reviewed shape change (digest §7), never a silent edit.
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a surface unit (a new component)

1. If the component needs new domain behaviour, add it to the core
   first, with a test (a component is a rendering of a core outcome,
   never the operation itself).
2. Add the component in the surface library: `#[component]`, props
   typed against core data, body an `rsx!` tree over the props.
3. Compose it into the root component's tree.
4. Add an SSR test: render the page with data that exercises the new
   component and assert on the rendered HTML (present content and at
   least one boundary — empty state or a rejected input's absence).
5. Rebuild `--locked` and re-run the full test gate.

### Upgrade the framework version

1. Re-run the census method for `dioxus` (crates.io API
   `max_stable_version` + the matching version object's `license`);
   file the delta against CENSUS.md row 10 — never bump silently.
2. Change both pins (`dioxus`, `dioxus-ssr`) to the new
   `=<version>`; re-check the feature graph against the new crate
   root (features are added/renamed between minors); regenerate
   `Cargo.lock` (`cargo update -p dioxus -p dioxus-ssr`) and commit
   the lockfile with the pin change.
3. Re-run the full build+test gate and the theodolite validation of
   the template Rust; record the upgrade in the scaffold README's
   census citation and in this skill's shape section in the same act.

## Pitfalls / failure catalogue

- **Dioxus leaks into the core crate** — an `rsx!` tree, an
  `Element`, or a signal in core code couples the domain to the
  renderer and makes it untestable without the framework. Catch: the
  grep gate on the core crate's `Cargo.toml` `[dependencies]`
  section (no framework crate) plus a core test run with no surface
  build.
- **VirtualDom held across threads or awaits** — the VirtualDom is
  not `Send`; it must stay on its starting thread. Catch: render to
  a `String` synchronously on the owning thread (the scaffold's
  `render_page` shape); never store a VirtualDom in shared state.
- **Non-deterministic rendering** — SSR and client must generate the
  exact same VirtualDom or hydration breaks. Catch: render from an
  owned snapshot taken at one instant; the SSR tests assert exact
  item content in order.
- **Platform feature by habit** — enabling `web`/`desktop`/
  `fullstack` pulls a renderer stack and changes what `launch()`
  does in a template that only needs SSR. Catch: the surface's
  feature set is `default` + `third-party-renderer` only; a feature
  addition is a reviewed pin change against digest §7.
- **Domain rules inside components** — validation written in a
  component body is invisible to core tests. Catch: components call
  core operations and render outcomes; the adversarial core tests
  cover every rejection path.
- **`launch()` in the template binary** — the scaffold's `main.rs`
  renders via SSR to stdout so the template builds and runs
  headlessly anywhere; swapping in `launch()` without a platform
  feature is a compile-time dead end, not a runtime one. Catch: keep
  `main` on the render route; platform launches are new projects'
  reviewed shape change (procedure step 4).

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output.
- Core purity: grep of the core crate's `Cargo.toml` `[dependencies]`
  section for `dioxus` / `dioxus-ssr` — zero hits.
- Theodolite: zero error diagnostics over every template Rust file
  (scaffold + rendered wannier payload), planted-error control
  caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render (the `//` copy route);
  freeze must-fail control TRIPPED.
- Boudoir: enrolment of `fw-dioxus` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "dioxus" returns
  `local-dioxus`.
