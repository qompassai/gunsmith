---
name: local-salvo
description: >-
  Work on Salvo 1.3.0 web services in the estate shape: every Salvo
  service follows the core/surface split — a framework-free core crate
  holding the domain state, validation, and bounds, and a surface
  crate that alone depends on Salvo, pins salvo at =1.3.0, owns the
  Router tree and the handlers, maps core outcomes to StatusErrors,
  and is exercised headlessly through salvo::test::TestClient. Covers
  the handler model (#[handler] functions and stateful Handler
  structs), routing with {param} and {id:num} wisps, the StatusError
  error model, the Tokio bootstrap, and checked procedures for
  creating a web service from the ardor scaffold / wannier cell,
  adding a surface unit, and upgrading the pinned version. Use when
  writing or reviewing a Salvo service, a Router, a #[handler]
  endpoint, or a web-service template. Trigger keywords: salvo,
  Router, #[handler], StatusError, TestClient, web service, hoop,
  Depot.
metadata:
  origin_lane: rust-framework-templates-w1-salvo-20261212
  content_label: sfw
---

# Salvo — web services in the core/surface shape

One job: every Salvo service in this estate keeps the same shape —
domain logic in a framework-free core crate that never names Salvo,
and all Salvo contact (the Router tree, handlers, StatusError
mapping, the Tokio bootstrap, the listener) in one surface crate
pinned to the census version — so a service's rules can be tested
synchronously with no runtime, the HTTP surface can be tested
headlessly with no socket, and a Salvo upgrade is one pinned-version
event, never a treasure hunt.

Authored 2026-12-12 by the Rust framework templates programme, wave
W1 (the Salvo lane; record:
`~/workspace/rust-framework-templates-20261212/W1-Salvo-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 6 — Salvo, version of record **1.3.0**
(`"max_stable_version": "1.3.0"`, crates.io API), licence
`"Apache-2.0"`. Docs digested from official sources only
(https://salvo.rs, https://docs.rs/salvo) into
`references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/salvo/web-service` (wannier repo), boudoir
link-record id `fw-salvo` (`catalogue/templates/salvo.json`), ardor
scaffold `ardor/scaffolds/salvo-web-service/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (1.3.0) digest of
  the official Salvo docs: core types and entry points, the
  idiomatic Tokio bootstrap, the routing/handler model, the
  StatusError error model, the documented headless test route
  (`salvo::test::TestClient`), the core/surface split notes, and
  digest-level pitfalls — every claim cited to its official page
  (URL + section).

## The shape of record

- **Pins:** `salvo = "=1.3.0"` in the surface crate only
  (exact-requirement fleet-pin discipline, following ardor's
  `rmcp = "=3.8.0"` precedent). Companion runtime: `tokio = "=1.54.2"`
  with features `["macros", "rt-multi-thread"]` (crates.io API,
  2026-12-12; MIT) — Salvo's Quick Start pairs the framework with an
  application-owned Tokio runtime. Edition 2024 in every crate;
  `license = "Apache-2.0"` in every estate package; toolchain pin
  `rust-toolchain.toml` = estate pin nightly-2026-09-25.
- **Workspace shape:** `salvo-web-service/` — a Cargo workspace with
  `crates/<name>-core` (framework-free: a validated, bounded
  in-memory item store / domain service, unit + adversarial tests;
  its `Cargo.toml` dependency list contains no Salvo crate — a
  mechanical grep gate) and `crates/<name>-surface` (Salvo-owned:
  `src/lib.rs` with the Router tree and handlers, `src/main.rs` with
  the Tokio bootstrap and listener, surface tests driving the routes
  through `salvo::test::TestClient`).
- **Handler discipline:** stateless endpoints are `#[handler]`
  functions; stateful endpoints are structs owning
  `Arc<Mutex<Core>>` that implement `Handler` directly
  (`#[async_trait]`), so state ownership is explicit in the type —
  never a global. Handlers translate: path params in
  (`req.param::<T>`), core call, outcome out — success rendered as
  text, each core error mapped to exactly one `StatusError`
  constructor (validation → 400, duplicate → 409, missing → 404,
  capacity → 507). No domain rule lives in a handler.
- **Testing discipline:** the surface is exercised headlessly via
  Salvo's documented test route — `Service::new(router)`,
  `TestClient::get/post/put(...).send(&service)`,
  `ResponseExt::take_string()` — feature `test` is on by default.
  No test binds a port; no server is left running.

## Checked procedures

### Create a web service from the scaffold

1. Copy `ardor/scaffolds/salvo-web-service/` (or render the wannier
   cell `cells/rust/templates/salvo/web-service` with
   `wannier copy --defaults`) to the new project's home; rename the
   crates if the service needs its own names, keeping the `-core` /
   `-surface` suffix split.
2. State the service's domain in the core crate first (types,
   validation, bounds, typed errors) with its tests; the core must
   build and test with no Salvo present:
   `cargo test --locked -p <name>-core`.
3. Shape the routes in the surface `lib.rs`: one `Router::with_path`
   subtree per resource, method helpers per verb, `{id:num}` wisps
   for numeric ids.
4. Write one handler per endpoint: `#[handler]` function when
   stateless, a state-owning `Handler` struct when it touches the
   core store; map every core error to its `StatusError`.
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB) — the surface tests must drive every
   route through `TestClient`.

### Add a surface unit (a new endpoint)

1. If the endpoint expresses a domain rule, add it to the core
   first, with a test (a shown value is a core getter; an action is
   a core method returning the typed error set).
2. Add the route to the resource's `Router` subtree with the right
   method helper and wisp-constrained params.
3. Add the handler: extract params with `req.param::<T>` and
   validate at the boundary (a missing/unparseable param is a 400,
   never an `unwrap`); call the core; render or map the error.
4. Add a `TestClient` test for the endpoint's success path and its
   governing error path; rebuild `--locked`.

### Upgrade the framework version

1. Re-run the census method for `salvo` (crates.io API
   `max_stable_version` + the matching version object's `license`);
   file the delta against CENSUS.md row 6 — never bump silently.
2. Change the pin to the new `=<version>`; regenerate `Cargo.lock`
   (`cargo update -p salvo`) and commit the lockfile with the pin
   change. Move the `tokio` companion pin only on its own census
   evidence.
3. Re-run the full build+test gate and the theodolite validation of
   the template Rust; record the upgrade in the scaffold README's
   census citation and in this skill's shape section in the same
   act.

## Pitfalls / failure catalogue

- **Salvo leaks into the core crate** — a `salvo::` type in core
  state makes the core untestable without a runtime and un-reusable.
  Catch: the grep gate on the core crate's `Cargo.toml`
  `[dependencies]` section (no `salvo` dependency) plus
  `cargo test -p <name>-core`.
- **`unwrap()` on `req.param`** — the docs' examples unwrap route
  params, but a param can be absent when the route shape changes;
  in estate code a missing param is a 400 `StatusError`, never a
  panic. Catch: handlers match on the `Option` from `req.param`.
- **Route that never matches** — a router whose filters do not
  consume the whole path silently 404s. Catch: every route carries
  a `TestClient` test; a 404 in the success-path test is the tell.
- **405 is not 404** — a path that matches a route shape with the
  wrong method answers 405 Method Not Allowed, not 404 (proven at
  this template's first build gate, 2026-12-12: `GET /items/abc`
  matches the POST-only `items/{name}` shape). Catch: tests assert
  the exact status, and a surprising 405 means the path matched a
  sibling route — check the Router tree before blaming the wisp.
- **Domain rules in handlers** — validation duplicated across
  handlers drifts. Catch: handlers only translate (param → core
  call → render/StatusError); a rule stated in a handler is moved
  to the core with its test.
- **Holding the store lock across an await** — the surface's
  `Mutex` guard must drop before any `.await` (Tiger Style
  concurrency rule). Catch: handlers clone out of the lock or
  complete the core call synchronously before rendering.
- **Feature drift** — Salvo's defaults carry `server`, `http2`,
  the catcher formats and `test`; feature unification from other
  dependencies can add more (e.g. `h2`). Catch: the committed
  `Cargo.lock` is the surface of record; a lockfile diff is
  reviewed like a manifest diff.
- **A test that binds a port** — binding a real listener in tests
  makes the gate flaky and leaves a server behind. Catch: surface
  tests use `TestClient` against a `Service` only; `Server` appears
  only in `main.rs`.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output.
- Core purity: grep of the core crate's `Cargo.toml`
  `[dependencies]` section for `salvo` — zero hits.
- Theodolite: zero error diagnostics over every template Rust file
  (scaffold + rendered wannier payload), planted-error control
  caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail control
  TRIPPED.
- Boudoir: enrolment of `fw-salvo` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "salvo" returns
  `local-salvo`.
