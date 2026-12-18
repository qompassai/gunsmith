---
name: local-axum
description: >-
  Work on Axum 0.8.9 web services in the estate shape: every Axum
  service follows the core/surface split — a framework-free core crate
  owning the domain logic and its typed errors, and a surface crate
  that alone depends on Axum, pins axum at =0.8.9 and tokio at
  =1.54.2, builds the Router, maps core errors to responses through
  IntoResponse, shares state through the State extractor as
  Arc<Mutex<Core>>, and is tested headlessly through the documented
  tower oneshot route. Covers the Router/handler/extractor model, the
  Infallible error model, the idiomatic bootstrap, and checked
  procedures for creating a web service from the ardor scaffold /
  wannier cell, adding a route, and upgrading the pinned version. Use
  when writing or reviewing an Axum service, a Router, handlers or
  extractors, or a Rust web-service backend. Trigger keywords: axum,
  Router, handler, extractor, IntoResponse, web service, oneshot,
  tokio serve.
metadata:
  origin_lane: rust-framework-templates-w1-axum-20261212
  content_label: sfw
---

# Axum — backend web services (core/surface web-service)

One job: every Axum service in this estate keeps the same shape —
domain logic in a framework-free core crate that never names Axum,
Tokio, or serde, and all Axum contact (the `Router`, extractors,
DTOs, the error-to-response mapping, the `#[tokio::main]` bootstrap)
in one surface crate pinned to the census version — so the domain can
be tested without HTTP, the HTTP surface can be tested headlessly
without a port, and an Axum upgrade is one pinned-version event,
never a treasure hunt.

Authored 2026-12-12 by the Rust framework templates programme, wave
W1 (the Axum lane; record:
`~/workspace/rust-framework-templates-20261212/W1-Axum-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 2 — Axum, crate `axum`, version of record **0.8.9**
(`"max_stable_version": "0.8.9"`, crates.io API), licence
`"license": "MIT"`. Docs digested from official sources only
(https://docs.rs/axum at 0.8.9 — the crate root guide and the
`error_handling` module) into `references/docs-digest.md`. Companion
artefacts: wannier cell `cells/rust/templates/axum/web-service`
(wannier repo), boudoir link-record id `fw-axum`
(`catalogue/templates/axum.json`), ardor scaffold
`ardor/scaffolds/axum-web-service/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (0.8.9) digest of
  the official Axum docs: core types/traits and entry points, the
  idiomatic bootstrap, the routing/handler model, the `Infallible`
  error model, the documented headless (oneshot) test route, feature
  flags, the core/surface split notes, companion versions of record,
  and digest-level pitfalls — every claim cited to its official page
  (URL + section).

## The shape of record

- **Pins:** `axum = "=0.8.9"` in the surface crate only (exact-
  requirement fleet-pin discipline, following ardor's
  `rmcp = "=3.8.0"` precedent); companions pinned at their current
  stable versions, cited in the digest §9: `tokio = "=1.54.2"`
  (features `macros`, `rt-multi-thread`, `net` — never `full` in the
  template), `serde = "=1.0.230"` with `derive`. Edition 2024 in
  every crate; `license = "Apache-2.0"` in every estate package;
  toolchain pin `rust-toolchain.toml` = estate pin
  nightly-2026-09-25.
- **Workspace shape:** `axum-web-service/` — a Cargo workspace with
  `crates/<name>-core` (framework-free: the validated domain service
  and its typed errors, unit + adversarial tests; its `Cargo.toml`
  dependency list contains no framework crate — a mechanical grep
  gate on the `[dependencies]` section) and
  `crates/<name>-surface` (Axum-owned: a library exposing
  `router(state) -> Router` plus a thin `main.rs` that binds a
  listener and calls `axum::serve`).
- **Routing discipline:** one `Router`, routes declared with
  `routing::get` / `post` method routers; path captures use the 0.8
  brace syntax (`/items/{id}`); shared state travels through the
  `State` extractor as `Arc<Mutex<Core>>` (the docs' preferred,
  type-safe route), never through `Extension` (runtime-checked,
  answers 500 when missing). The mutex is never held across an
  `.await`: each handler does its core work in one synchronous lock
  scope.
- **Error discipline:** core errors are a typed enum in the core
  crate; the surface maps them in exactly one place — an
  `IntoResponse` implementation (or a `Result<T, ApiError>` handler
  return) that assigns each variant its status code and a bounded
  JSON error body. Handlers use `?` against that mapping; no handler
  formats its own ad-hoc error response. This is axum's documented
  model: services are `Infallible`, and `Err` values that implement
  `IntoResponse` are responses, not transport errors.
- **Testing discipline:** surface tests drive the real `Router`
  headlessly with `tower::ServiceExt::oneshot` (dev-dependency
  `tower = "=0.5.3"` with the `util` feature) — no listener, no port,
  no running server. Bodies are read with `axum::body::to_bytes`
  under an explicit byte bound.

## Checked procedures

### Create a web service from the scaffold

1. Copy `ardor/scaffolds/axum-web-service/` (or render the wannier
   cell `cells/rust/templates/axum/web-service` with
   `wannier copy "<repo>//cells/rust/templates/axum/web-service" <dst>
   --defaults`) to the new project's home; rename the crates if the
   service needs its own names, keeping the `-core` / `-surface`
   suffix split.
2. State the domain in the core crate first (types, validation
   bounds, the typed error enum) with its tests; the core must build
   and test with no Axum present: `cargo test --locked -p <name>-core`.
3. Add the routes in the surface library: one handler per route,
   extractors typed against the core's inputs, DTOs at the surface
   boundary only.
4. Wire `main.rs`: construct core state, build the router via the
   library's `router(...)`, bind `tokio::net::TcpListener`, call
   `axum::serve`.
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a surface unit (a new route)

1. If the route needs new domain behaviour, add it to the core
   first, with a test (a route is a transport binding over a core
   operation, never the operation itself).
2. Add the handler in the surface library: extractors in signature
   order with the body-consuming extractor (`Json`, `Form`) last;
   map core errors through the one `IntoResponse` mapping.
3. Register the route on the `Router` with its method router.
4. Add a oneshot test for the route: the success status/body and at
   least one rejection (unknown id, invalid body) are both asserted.
5. Rebuild `--locked` and re-run the full test gate.

### Upgrade the framework version

1. Re-run the census method for `axum` (crates.io API
   `max_stable_version` + the matching version object's `license`);
   file the delta against CENSUS.md row 2 — never bump silently.
2. Change the pin to the new `=<version>`; re-check companions the
   same way (tokio at minimum); regenerate `Cargo.lock`
   (`cargo update -p axum`) and commit the lockfile with the pin
   change.
3. Re-run the full build+test gate and the theodolite validation of
   the template Rust; record the upgrade in the scaffold README's
   census citation and in this skill's shape section in the same
   act.

## Pitfalls / failure catalogue

- **Axum leaks into the core crate** — an `axum::` type (or a serde
  DTO) in core state couples the domain to HTTP and makes it
  untestable without the framework. Catch: the grep gate on the core
  crate's `Cargo.toml` `[dependencies]` section (no framework crate)
  plus a core test run with no surface build.
- **State via `Extension` instead of `State`** — a missing extension
  is a runtime 500, not a compile error. Catch: the scaffold uses
  `State` + `with_state` only; a review greps the surface for
  `Extension(`.
- **Mutex held across `.await`** — a `std::sync::Mutex` guard alive
  across an await point stalls every other request and can
  deadlock. Catch: handlers lock, copy/act, and drop inside one
  synchronous block; the oneshot tests exercise concurrent-shape
  sequences (create → get → list) through the same router.
- **Body extractor not last** — a `Json` argument before a `Path` /
  `State` argument fails to compile (extractors run in order; the
  body can be consumed once). Catch: compile error names the
  handler; fix the argument order, never work around it with
  manual request parsing.
- **Pre-0.8 path syntax** — `:id` / `*rest` captures panic or fail
  to match under 0.8; captures are `{id}` / `{*rest}`. Catch: the
  oneshot test for the parameterised route asserts a real capture
  round-trips.
- **Fallible service routed raw** — a `tower` service whose error is
  not converted via `HandleError` can terminate the connection
  without a response. Catch: fallible services enter the router
  only behind `HandleError` / `HandleErrorLayer` (digest §5).
- **`tokio = "full"` by habit** — pulls every tokio subsystem into
  every service. Catch: the template names its features
  (`macros`, `rt-multi-thread`, `net`); a feature addition is a
  reviewed pin change.
- **Router missing its state** — serving a `Router<S>` before
  `.with_state(...)` is a type error by design; "fixing" it by
  defaulting state inside handlers hides wiring bugs. Catch: the
  library's `router(state)` takes the state as a required argument.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output.
- Core purity: grep of the core crate's `Cargo.toml` `[dependencies]`
  section for `axum` / `tokio` / `serde` — zero hits.
- Theodolite: zero error diagnostics over every template Rust file
  (scaffold + rendered wannier payload), planted-error control
  caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render (the `//` copy route);
  freeze must-fail control TRIPPED.
- Boudoir: enrolment of `fw-axum` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "axum" returns
  `local-axum`.
