---
name: local-actix
description: >-
  Work on Actix Web 4.23.0 services in the estate shape: every Actix
  service follows the core/surface split — a framework-free core crate
  holding the domain service (validation, storage, invariants), and a
  surface crate that alone depends on actix-web, pins it at =4.23.0,
  owns the App, routing, extractors, shared-state registration, and
  the ResponseError mapping, and is exercised headlessly through
  actix_web::test. Covers the handler/extractor model, the idiomatic
  bootstrap, the error model, the documented headless test route, and
  the checked procedures for creating a web service from the ardor
  scaffold / wannier cell, adding a surface unit, and upgrading the
  pinned version. Use when writing or reviewing an actix-web service,
  an App, a handler, or web extractors. Trigger keywords: actix,
  actix-web, web service, HttpServer, App, handler, extractor,
  Responder, ResponseError, init_service.
metadata:
  origin_lane: rust-framework-templates-w1-actix-20261212
  content_label: sfw
---

# Actix — the estate web-service shape (core/surface)

One job: every Actix service in this estate keeps the same shape —
domain logic in a framework-free core crate that never names actix,
and all actix contact (the `App`, handlers, extractors, `web::Data`
state, `ResponseError` mapping, the `HttpServer` bootstrap) in one
surface crate pinned to the census version — so the domain can be
tested without a framework, a surface can be re-cut against another
framework, and an actix-web upgrade is one pinned-version event,
never a treasure hunt.

Authored 2026-12-12 by the Rust framework templates programme, wave
W1 (the Actix lane; record:
`~/workspace/rust-framework-templates-20261212/W1-Actix-RECORD.md`).
Census of record:
`~/workspace/rust-framework-templates-20261212/CENSUS.md` row 3 —
Actix, crate of record **actix-web**, version of record **4.23.0**
(`"max_stable_version": "4.23.0"`, crates.io API), licence
`"MIT OR Apache-2.0"`. Crate-name divergence of record: the skill is
`local-actix` and the framework is Actix, but the web framework's
crate is `actix-web` — the `actix` crate is the separate actor
framework, a different line; never pin `actix` when you mean the web
framework. Docs digested from official sources only (https://actix.rs
+ https://docs.rs/actix-web/4.23.0/actix_web/) into
`references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/actix/web-service` (wannier repo), boudoir
link-record id `fw-actix` (`catalogue/templates/actix.json`), ardor
scaffold `ardor/scaffolds/actix-web-service/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (4.23.0) digest of
  the official Actix docs: core types/traits and entry points, the
  idiomatic bootstrap, the routing/handler model, extractors, the
  error model, the documented headless test route
  (`actix_web::test`), companion-crate pins, the core/surface split
  notes, and digest-level pitfalls — every claim cited to its
  official page (URL + section).

## The shape of record

- **Pins:** `actix-web = "=4.23.0"` in the surface crate only
  (exact-requirement fleet-pin discipline, following ardor's
  `rmcp = "=3.8.0"` precedent). Surface companions, also pinned
  exact: `serde = "=1.0.230"` (feature `derive`) and
  `serde_json = "=1.0.157"` (crates.io `max_stable_version` at lane
  date, cited in the digest §8). No separate async-runtime crate:
  `#[actix_web::main]` / `#[actix_web::test]` run on the runtime
  actix-web brings. Edition 2024 in every crate;
  `license = "Apache-2.0"` in every estate package; toolchain pin
  `rust-toolchain.toml` = estate pin nightly-2026-09-25.
- **Workspace shape:** `actix-web-service/` — a Cargo workspace with
  `crates/<name>-core` (framework-free: a validated in-memory item
  store / domain service with unit + adversarial tests; its
  `Cargo.toml` dependency list contains no actix crate — a
  mechanical grep gate) and `crates/<name>-surface` (actix-owned:
  `lib.rs` with the `App` factory + handlers, `main.rs` with the
  `HttpServer` bootstrap).
- **Handler discipline:** handlers are thin adapters — extract
  (`web::Path`, `web::Json`, `web::Data`), call the core, map the
  result. Shared domain state is `web::Data<Mutex<Core>>` created
  *outside* the `HttpServer::new` factory closure and cloned in
  (per-worker state silently de-synchronizes). Core errors map to
  HTTP statuses in exactly one place: the `ResponseError`
  implementation on the surface-owned `ApiError` newtype wrapping
  the core error (the orphan rule forbids the impl on the core type
  itself; validation ⇒ 400, missing ⇒ 404, capacity ⇒ 409);
  internal detail never leaks into a response body.
- **Headless discipline:** the surface is proven without a socket —
  tests build the app with `test::init_service`, drive it with
  `TestRequest` + `call_service`, and read bodies with `read_body`.
  No test binds a port; no server is left running.

## Checked procedures

### Create a web service from the scaffold

1. Copy `ardor/scaffolds/actix-web-service/` (or render the wannier
   cell `cells/rust/templates/actix/web-service` with
   `wannier copy --defaults`) to the new project's home; rename the
   crates if the service needs its own names, keeping the `-core` /
   `-surface` suffix split.
2. State the domain in the core crate first (types, validation,
   bounded store, typed errors) with its tests; the core must build
   and test with no actix present:
   `cargo test --locked -p <name>-core`.
3. Add the surface: one handler per route in the surface `lib.rs`,
   registered on the `App` factory (`web::resource` + method
   routes); shared state as `web::Data<Mutex<Core>>`.
4. Map every core error variant to its status in the single
   `ResponseError` impl; add a headless test per route
   (`test::init_service` + `TestRequest`).
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a surface unit (a new route)

1. If the route needs new domain behaviour, add it to the core
   first, with a test (a route is an adapter; behaviour is core).
2. Add the handler + registration in the surface `lib.rs`; choose
   extractors deliberately — at most one body-consuming extractor
   (`Json` *or* `Bytes` *or* `String`), path/query/data extractors
   freely.
3. Extend the `ResponseError` mapping if the core gained an error
   variant — the mapping is exhaustive; a new variant without a
   status is a compile error by design.
4. Add the headless test for the route (happy path + the error
   status the mapping promises).
5. Rebuild `--locked` and re-run the full test gate.

### Upgrade the framework version

1. Re-run the census method for `actix-web` (crates.io API
   `max_stable_version` + the matching version object's `license`);
   file the delta against CENSUS.md row 3 — never bump silently.
2. Change the pin to the new `=<version>`; move the serde /
   serde_json companion pins only if the new actix-web requires it,
   each re-cited to its crates.io record; regenerate `Cargo.lock`
   and commit the lockfile with the pin change.
3. Re-run the full build+test gate and the theodolite validation of
   the template Rust; record the upgrade in the scaffold README's
   census citation and in this skill's shape section in the same
   act.

## Pitfalls / failure catalogue

- **actix leaks into the core crate** — an `actix_web::` type in the
  domain makes the core untestable without the framework and
  un-reusable. Catch: the grep gate on the core crate's `Cargo.toml`
  [dependencies] section (no actix crate) plus `cargo test
  -p <name>-core` standing alone.
- **Pinning the wrong crate** — `actix` is the actor framework, not
  the web framework. Catch: the surface pin names `actix-web`
  exactly, at the census version; the divergence is recorded in this
  skill's provenance.
- **Per-worker state** — state built inside the `HttpServer::new`
  closure is constructed per worker thread and de-synchronizes.
  Catch: shared state is created before the server factory and the
  `web::Data` is cloned in (docs: application page, "Key
  takeaways").
- **Two `Arc`s for one state** — `web::Data::new` inside the closure
  per worker wraps a fresh `Arc`. Catch: create the `Data` once,
  outside; register the same handle everywhere.
- **Expecting the handler to see bad JSON** — a failed `Json`
  extraction answers 400/413 itself and the handler never runs.
  Catch: validate at the core boundary for domain rules; use
  `JsonConfig` limits + error handler, or a `Result<Json<T>>`
  extractor, when the handler must own the failure.
- **Blocking lock across an await** — a `std::sync::Mutex` guard held
  across `.await` stalls the worker. Catch: lock, copy/mutate,
  drop the guard, then await (the scaffold's handlers never hold
  the guard across an await point).
- **Orphan rule on the error mapping** — `impl ResponseError for
  CoreError` inside the surface crate does not compile (E0117: both
  the trait and the error type are foreign to the surface). Proven
  at this template's first build gate, 2026-12-12. Catch: the
  surface owns a newtype (`ApiError`) wrapping the core error, the
  `ResponseError` impl lives on the newtype, and handlers convert
  with `?` via `From<CoreError>`.
- **Internal error text in responses** — core error `Display` can
  carry internals. Catch: the `ResponseError` impl writes only the
  curated per-variant body; the docs' recommended user-facing /
  internal split is the law here.
- **Testing through a real socket** — binding a port in tests is
  flaky and leaves servers behind. Catch: tests use only
  `actix_web::test` (`init_service` / `TestRequest` /
  `call_service`); a test that binds is rejected at review.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output.
- Core purity: grep of the core crate's `Cargo.toml` [dependencies]
  section for `actix` — zero hits.
- Theodolite: zero error diagnostics over every template Rust file
  (scaffold + rendered wannier payload), planted-error control
  caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail control
  TRIPPED.
- Boudoir: enrolment of `fw-actix` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "actix" returns
  `local-actix`.
