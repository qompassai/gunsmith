---
name: local-poem
description: >-
  Work on Poem 3.1.12 web services in the estate shape: every Poem
  surface follows the core/surface split — a framework-free core crate
  (domain model, validated in-memory store, typed errors, serde DTOs)
  and a surface crate that alone depends on Poem, pins poem at
  =3.1.12, assembles one Route table, shares state through
  Data + EndpointExt::data, maps core errors to HTTP statuses at the
  handler boundary, and exercises its routes headlessly through
  poem::test::TestClient (feature "test"). Covers the handler /
  extractor / routing model, the error model, the documented test
  route, and the checked procedures for creating a web service from
  the ardor scaffold / wannier cell, adding a surface unit, and
  upgrading the pinned version. Use when writing or reviewing a Poem
  service, a #[handler] function, a Route table, or a Rust web-service
  backend. Trigger keywords: poem, #[handler], Route, TestClient,
  extractor, web-service, poem-web-service.
metadata:
  origin_lane: rust-framework-templates-w1-poem-20261212
  content_label: sfw
---

# Poem — web services in the core/surface shape

One job: every Poem service in this estate keeps the same shape —
domain logic in a framework-free core crate that never names Poem,
and all Poem contact (handlers, extractors, the Route table, state
sharing, status mapping, the server entry point) in one surface crate
pinned to the census version — so the domain can be tested without
HTTP, the HTTP face can be tested without a port, and a Poem upgrade
is one pinned-version event, never a treasure hunt.

Authored 2026-12-12 by the Rust framework templates programme, wave
W1 (the Poem lane; record:
`~/workspace/rust-framework-templates-20261212/W1-Poem-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 5 — Poem, version of record **3.1.12**
(`"max_stable_version": "3.1.12"`, crates.io API), licence
`"MIT OR Apache-2.0"`; census WATCH of record: the 3.1.12 stable is
dated 2025-07-28, and the project repo (github.com/poem-web/poem,
read 2026-12-12) is active and preparing a Poem 4 family — a watch,
not a skip (digest §0). Docs digested from official sources only
(https://docs.rs/poem/ + the project repo) into
`references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/poem/web-service` (wannier repo), boudoir
link-record id `fw-poem` (`catalogue/templates/poem.json`), ardor
scaffold `ardor/scaffolds/poem-web-service/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (3.1.12) digest of
  the official Poem docs: core types/traits and entry points, the
  idiomatic bootstrap, the routing/handler model, extractors and
  shared state, the error model, the feature table, the documented
  headless test route (TestClient), the core/surface split notes, the
  companion pins, and digest-level pitfalls — every claim cited to
  its official page (URL + section).

## The shape of record

- **Pins:** `poem = "=3.1.12"` in the surface crate only, with
  `features = ["test"]` so the documented test client is always
  available to the surface's own tests. Companions, surface crate:
  `tokio = "=1.54.2"` (features `macros`, `rt-multi-thread`),
  `serde = "=1.0.230"` (feature `derive`), `serde_json = "=1.0.157"`
  (each cited to its crates.io record in digest §2/§10). Edition
  2024 in every crate; `license = "Apache-2.0"` in every estate
  package; toolchain pin `rust-toolchain.toml` = estate pin
  nightly-2026-09-25.
- **Workspace shape:** `poem-web-service/` — a Cargo workspace with
  `crates/<name>-core` (framework-free: validated item store with
  bounded capacity, typed error enum, serde DTOs, unit + adversarial
  tests; its `Cargo.toml` [dependencies] section contains no Poem
  crate — a mechanical grep gate) and `crates/<name>-surface`
  (Poem-owned: `lib.rs` with the handlers + the one `build_app`
  Route assembly, `main.rs` with the Tokio entry point and
  `Server`/`TcpListener`, route tests through `TestClient`).
- **Handler discipline:** handlers are thin — extract (`Path`,
  `Json`, `Data`), call one core operation, map the result. Shared
  state is `Arc<Mutex<Core>>` attached once by `.data(...)` on the
  route and read as `Data<&Arc<Mutex<Core>>>`; the mutex is never
  held across an `.await`. Core errors map to statuses at the handler
  boundary (validation → 400, missing → 404, capacity → 409 in the
  scaffold's store); response bodies are the core's serde DTOs via
  `web::Json`.
- **Testing discipline:** routes are exercised headlessly only —
  `#[tokio::test]` + `TestClient::new(build_app(...))`, asserting
  status and JSON body. No test binds a listener or a port.

## Checked procedures

### Create a web service from the scaffold

1. Copy `ardor/scaffolds/poem-web-service/` (or render the wannier
   cell `cells/rust/templates/poem/web-service` with
   `wannier copy --defaults`) to the new project's home; rename the
   crates if the service needs its own names, keeping the `-core` /
   `-surface` suffix split.
2. State the domain in the core crate first (model, validation,
   store bounds, error enum) with its tests; the core must build and
   test with no Poem present: `cargo test --locked -p <name>-core`.
3. Add handlers in the surface `lib.rs`: one `#[handler]` per
   operation, extractors in, core call, status mapping out; register
   every route in the single `build_app` Route table.
4. Keep `main.rs` to: build the core, `build_app`, bind
   `TcpListener`, `Server::new(...).run(app).await`.
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a surface unit (a new endpoint)

1. If the operation is domain logic, add it to the core first, with
   a test (a shown value is a core getter; an intent is a core
   operation returning the typed error enum).
2. Add the `#[handler]` in the surface `lib.rs`: extractors for the
   inputs, `Data` for the shared core, one core call, the status
   mapping for every error variant the operation can return.
3. Register the route in `build_app` — one path, one place (a
   duplicate path panics at Route assembly).
4. Add a `TestClient` test in the same act: the happy path status +
   body, and the mapped error status for the operation's main
   failure.
5. Rebuild `--locked` and re-run the full gate.

### Upgrade the framework version

1. Re-run the census method for `poem` (crates.io API
   `max_stable_version` + the matching version object's `license`);
   file the delta against CENSUS.md row 5 — never bump silently. (A
   Poem 4 landing is a major-version event: read the project's
   migration guide first, per digest §0.)
2. Change the pin to the new `=<version>`; move companion pins only
   when the new Poem requires it, each re-cited to its crates.io
   record; regenerate `Cargo.lock` (`cargo update -p poem`) and
   commit the lockfile with the pin change.
3. Re-run the full build+test gate and the theodolite validation of
   the template Rust; record the upgrade in the scaffold README's
   census citation and in this skill's shape section in the same act.

## Pitfalls / failure catalogue

- **Poem leaks into the core crate** — a `poem::` type (or an HTTP
  status) in core state makes the domain untestable without the
  framework and un-reusable. Catch: the grep gate on the core crate's
  `Cargo.toml` [dependencies] section (no `poem` dependency) plus
  `cargo test -p <name>-core` standalone.
- **`poem::test` not found** — `TestClient` sits behind the `test`
  feature, off by default. Catch: the surface pin carries
  `features = ["test"]` (shape of record); a missing feature is a
  compile error in the route tests, not a runtime surprise.
- **`Data` extractor fails at runtime** — a handler taking
  `Data<&T>` for a `T` never attached with `.data(...)` is a
  `GetDataError` per request, not a compile error. Catch: the
  `TestClient` tests boot the real `build_app` table, so a missing
  `.data(...)` fails the gate.
- **Duplicate route path** — `Route` panics when the routing table
  carries a path twice. Catch: all registrations live in the single
  `build_app` function; a new endpoint is added there, never in a
  second assembly site.
- **Mutex held across `.await`** — the shared store's lock is a
  `std::sync::Mutex` guarding synchronous core calls only; holding
  it across an await point stalls every route. Catch: handlers lock,
  call, drop the guard, then build the response.
- **Extractor 400 conflated with domain errors** — extractor
  failures default to 400 before the handler runs; domain failures
  (missing → 404, capacity → 409) are the core error mapping's job.
  Catch: tests assert the mapped status per failure class, not just
  "an error".
- **`Route::data(...)` does not return `Route`** — it returns
  `poem::middleware::AddDataEndpoint<Route, D>` (E0308 if
  `build_app` declares `-> Route`; E0432 if imported from
  `poem::endpoint`). Catch: `build_app` returns the concrete
  `AddDataEndpoint<Route, SharedStore>` type; `Server::run` and
  `TestClient` both take `impl Endpoint`, so call sites are
  unchanged. (Proven by the W1 lane's S7 runs 1–2, 2026-12-12.)
- **`TestResponse::json()` returns `TestJson`, not
  `serde_json::Value`** — in Poem 3.1.12 the method is non-generic
  (E0308 on a `Value` binding). Catch: read a typed body through
  `resp.json().await.value().deserialize::<Value>()`.
  (Proven by the W1 lane's S7 run 3, 2026-12-12.)
- **Version drift in companions** — a Tokio or serde bump that
  Poem 3.1.12 was not built against surfaces as trait/derive noise
  far from the cause. Catch: companions are exact-pinned and move
  only through the upgrade procedure.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output.
- Core purity: grep of the core crate's `Cargo.toml` [dependencies]
  section for `poem` — zero hits.
- Theodolite: zero error diagnostics over every template Rust file
  (scaffold + rendered wannier payload), planted-error control
  caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail control
  TRIPPED.
- Boudoir: enrolment of `fw-poem` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "poem" returns
  `local-poem`.
