---
name: local-yew
description: >-
  Work on Yew 0.23.0 web frontends in the estate shape: a framework-free
  core crate owning a validated in-memory item store and its typed error,
  and a surface crate that alone pins yew at =0.23.0 with the ssr feature,
  renders the store through #[component] function components and the
  html! macro, and is tested headlessly via the documented ServerRenderer
  SSR route. Covers the component/render model, the feature graph
  (csr/ssr/hydration), the idiomatic bootstrap, and checked procedures
  for creating a web app from the ardor scaffold / wannier cell, adding
  a surface unit, and upgrading the pinned version. Use when writing or
  reviewing a Yew app, a function component, html! markup, or an SSR
  render. Trigger keywords: yew, function component, html!, ServerRenderer,
  SSR, hydration, wasm frontend.
metadata:
  origin_lane: rust-framework-templates-w2-yew-20261212
  content_label: sfw
---

# Yew — the estate web-app contract

One job: Yew work in this estate follows one shape — a framework-free
core crate holding the domain state, and a thin Yew surface crate that
renders it — and the procedures that keep that shape true are written
down here, so a scaffold instantiation, a component add, or a Yew
upgrade is a checked drill instead of rediscovered knowledge.

Authored 2026-12-12 by the Rust framework templates programme, W2 Yew
lane. Census of record: CENSUS.md row 11
(`~/workspace/rust-framework-templates-20261212/CENSUS.md`) — crate
`yew`, version 0.23.0, licence MIT OR Apache-2.0 (crates.io API,
quoted). Docs sources digested: https://yew.rs (getting-started and
server-side-rendering guides) and https://docs.rs/yew/0.23.0 (crate
root, `functional` module, `LocalServerRenderer`). Companion artefacts:
wannier cell `cells/rust/templates/yew/web-app`, boudoir link-record
id `fw-yew`, ardor scaffold `ardor/scaffolds/yew-web-app/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (0.23.0) API
  surface digest: core types/traits and entry points, the idiomatic
  bootstrap, the component/render model, the error model, the
  documented headless SSR test route, the full feature graph the
  scaffold's feature set is chosen against, and the core/surface
  split notes. Every claim cites its official docs page (URL +
  section).

## The shape of record

- Pinned versions: `yew = "=0.23.0"` (surface only, features
  `["ssr"]`); companion tokio `=1.54.2` as a dev-dependency of the
  surface (test runtime for the async SSR call; crates.io record
  re-derived 2026-12-12). Estate toolchain pin
  nightly-2026-09-25; edition 2024; `license = "Apache-2.0"` in
  every estate package.
- Project shape: a two-crate workspace. `yew-web-app-core` is
  framework-free: a bounded, validated in-memory item store with a
  typed `StoreError`. `yew-web-app-surface` is Yew-owned: the
  `#[component]` function component `App`, its `html!` view of the
  core store's items, and an async `render_app()` entry that renders
  through `ServerRenderer`.
- Feature discipline: the default feature set of `yew` is empty —
  there is no renderer until a feature enables one. `csr` gates
  `Renderer`, `ssr` gates `ServerRenderer`/`LocalServerRenderer`,
  `hydration` pulls `csr`. The scaffold enables `ssr` only; a
  browser entry point is the instantiating project's act (it adds
  `csr`, or `hydration` when it serves SSR HTML to hydrate).
- Core/surface split: domain state, validation, and errors live in
  the core; components, props, `html!`, and any `web_sys` use live
  in the surface. SSR-rendered code paths never touch Web APIs
  (they are unavailable during server rendering).

## Checked procedures

### Create a web app from the scaffold

1. Render the wannier cell:
   `wannier copy "<wannier-repo>//cells/rust/templates/yew/web-app" <dst> --defaults --json`
   (or copy `ardor/scaffolds/yew-web-app/` directly).
2. Rename the workspace members and the root package references to
   the project's names; keep the core/surface split.
3. Verify: `cargo build --locked` and `cargo test --locked` pass,
   including the surface SSR test asserting on the rendered HTML.

### Add a surface unit (component)

1. Add the `#[component]` function in the surface crate; it takes
   props by reference (a struct deriving `Properties` + `PartialEq`)
   or no props, and returns `Html` built with one `html!` root.
2. Feed it core data only: read items from the core store and map
   them into markup; put any new validation in the core, with tests.
3. Extend the SSR test's assertions to cover the new markup, then
   run the full gate list below.

### Upgrade the pinned Yew version

1. Re-run the census method for crate `yew` (crates.io API
   `max_stable_version` + matching version-object `license` and
   `features`); file the delta — never bump silently.
2. Re-digest the docs at the new version (crate root feature list,
   `functional` module, SSR guide) and update
   `references/docs-digest.md`, including the feature graph.
3. Bump the surface pin to `=<new version>`, refresh `Cargo.lock`,
   and re-run the full gate list; record the outcome via
   skill-trust.

## Pitfalls / failure catalogue

- **No renderer with default features.** `yew`'s default feature set
  is empty; `Renderer` needs `csr`, `ServerRenderer` needs `ssr`.
  Check: the surface manifest names its features explicitly.
- **`#[function_component]` is the old name.** In 0.23 the attribute
  is `#[component]` (docs.rs `functional` module). Check: grep the
  surface for `function_component` — zero hits.
- **Web APIs during SSR.** `web_sys` is unavailable while a component
  renders on the server; keep browser calls in effects/handlers,
  never in the render path. Check: SSR test renders the full app
  natively.
- **`use_effect` does not run during SSR.** All other hooks function
  until the first successful render; effects are client-only. Check:
  nothing the SSR output needs is produced by an effect.
- **`LocalServerRenderer` needs a runtime context** (wasm-bindgen
  backend, a Yew `Runtime`, or a tokio `LocalSet`). The scaffold
  uses plain `ServerRenderer` in tests instead. Check: tests use
  `render_app()` / `ServerRenderer`, never `LocalServerRenderer`.
- **Hydration mismatch.** Hydration only succeeds when the client's
  initial VDOM exactly matches the SSR HTML. Check: one component
  tree serves both routes; no browser-only branches in first render.
- **Framework leak into the core.** The core manifest's
  `[dependencies]` section must stay empty of `yew` (and of any
  framework crate). Check: the mechanical grep gate in the gate list.

## Gate list

- `cargo build --locked` + `cargo test --locked` (both crates),
  under the primo heavy broker, declared peak 12 GiB — including the
  surface SSR test asserting on the `ServerRenderer` output.
- Core framework-free grep gate: extract the core `Cargo.toml`'s
  `[dependencies]` section only and grep for `yew` — zero hits.
- Theodolite over every Rust file (scaffold + rendered wannier
  payload): zero error diagnostics, planted-error control caught at
  the exact line, producer-presence evidence, caveat recorded
  verbatim.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify` on a fresh render, freeze
  must-fail control TRIPPED.
- Boudoir: catalogue validation PASS, wrong-hash refusal control
  TRIPPED.
