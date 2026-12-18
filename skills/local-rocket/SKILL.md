---
name: local-rocket
description: >-
  Work on Rocket 0.5.4 web services in the estate shape: a
  framework-free core crate holding the domain service and its typed
  errors, and a surface crate that alone depends on Rocket, pins
  rocket at =0.5.4, owns the Rocket builder, managed state, route
  handlers, guards, and responder mapping, and is exercised headlessly
  through Rocket's documented local client (rocket::local::blocking).
  Covers core types and entry points, the idiomatic bootstrap, the
  routing/handler and forwarding model, managed State, the
  Responder/Option/Result error model and catchers, and the checked
  procedures for creating a web service from the ardor scaffold /
  wannier cell, adding a surface unit, and upgrading the pinned
  version. Use when writing or reviewing a Rocket service, route
  handlers, request guards, or a Rocket scaffold. Trigger keywords:
  rocket, rocket.rs, routes!, launch, FromRequest, Responder, managed
  state, local client, web service.
metadata:
  origin_lane: rust-framework-templates-w1-rocket-20261212
  content_label: sfw
---

# Rocket — typed web services (core/surface web service)

One job: every Rocket service in this estate keeps the same shape —
domain logic in a framework-free core crate that never names Rocket,
and all Rocket contact (the builder, `.manage(...)`, route attributes,
guards, responders) in one surface crate pinned to the census
version — so the domain can be tested without a server, the surface
can be exercised headlessly through the local client, and a Rocket
upgrade is one pinned-version event, never a treasure hunt.

Authored 2026-12-12 by the Rust framework templates programme, wave
W1 (the Rocket lane; record:
`~/workspace/rust-framework-templates-20261212/W1-Rocket-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 4 — Rocket, crate `rocket`, version of record **0.5.4**
(`"max_stable_version": "0.5.4"`, crates.io API), licence
`"MIT OR Apache-2.0"`. Docs digested from official sources only
(https://rocket.rs/guide/v0.5/, https://docs.rs/rocket/0.5.4/rocket/)
into `references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/rocket/web-service` (wannier repo), boudoir
link-record id `fw-rocket` (`catalogue/templates/rocket.json`), ardor
scaffold `ardor/scaffolds/rocket-web-service/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (0.5.4) digest of
  the official Rocket docs: core types/traits and entry points, the
  idiomatic bootstrap, the routing/handler and forwarding model,
  managed state, the Responder/Option/Result error model, the
  documented headless local-client test route, the core/surface split
  notes, and digest-level pitfalls — every claim cited to its official
  page (URL + section).

## The shape of record

- **Pins:** `rocket = "=0.5.4"` in the surface crate only
  (exact-requirement fleet-pin discipline, following ardor's
  `rmcp = "=3.8.0"` precedent). No companion crates are required by
  the scaffold: Rocket re-exports `tokio`, and the tests use its own
  local client. Optional features (`json`, `secrets`, …) are enabled
  deliberately per service, never by default. Edition 2024 in every
  crate; `license = "Apache-2.0"` in every estate package; toolchain
  pin `rust-toolchain.toml` = estate pin nightly-2026-09-25.
- **Workspace shape:** `rocket-web-service/` — a Cargo workspace with
  `crates/<name>-core` (framework-free: a validated, bounded in-memory
  item store / domain service with typed errors, unit + adversarial
  tests; its `Cargo.toml` dependency list contains no Rocket crate —
  a mechanical grep gate on the `[dependencies]` section only) and
  `crates/<name>-surface` (Rocket-owned: `lib.rs` exposing the
  `Rocket<Build>` builder so tests construct the same instance
  `main.rs` launches, route handlers, managed state).
- **Handler discipline:** handlers are thin — extract guards
  (`&State<T>`, typed path params), call one core operation, map the
  typed core outcome to a responder (`Option` for missing resources,
  `(Status, String)` for validation failures). Core state crosses
  into Rocket managed state exactly once, in the builder, wrapped for
  `Send + Sync` (a `Mutex` around the core store). Instance creation
  is separated from launch so the local client can dispatch against
  the identical instance headlessly.

## Checked procedures

### Create a web service from the scaffold

1. Copy `ardor/scaffolds/rocket-web-service/` (or render the wannier
   cell `cells/rust/templates/rocket/web-service` with
   `wannier copy "<repo>//cells/rust/templates/rocket/web-service" <dst> --defaults`)
   to the new project's home; rename the crates if needed, keeping
   the `-core` / `-surface` suffix split.
2. State the domain in the core crate first (validated types, bounded
   store, typed errors) with its tests; the core must build and test
   with no Rocket present: `cargo test --locked -p <name>-core`.
3. Wire the surface: builder manages the core service, mounts the
   routes, and `main.rs` only launches the builder's instance.
4. Add one headless route test per route through
   `rocket::local::blocking::Client::tracked(...)` asserting status
   and body.
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a surface unit (a new route)

1. If the route needs new behaviour, add it to the core first, with a
   test (a shown value is a core query; an intent is a core command
   returning a typed outcome).
2. Add the handler in the surface `lib.rs`: method attribute, typed
   path/query params, `&State<T>` guard for the service, and a
   responder mapping that names the status for every core error.
3. Mount it in the builder's `routes![...]` list.
4. Add its headless local-client test (happy path + the error status
   that matters); rebuild `--locked`.

### Upgrade the framework version

1. Re-run the census method for `rocket` (crates.io API
   `max_stable_version` + the matching version object's `license`);
   file the delta against CENSUS.md row 4 — never bump silently.
2. Change the pin to the new `=<version>`; regenerate `Cargo.lock`
   (`cargo update -p rocket`) and commit the lockfile with the pin.
3. Re-run the full build+test gate and the theodolite validation of
   the template Rust; record the upgrade in the scaffold README's
   census citation and in this skill's shape section in the same act.

## Pitfalls / failure catalogue

- **Rocket leaks into the core crate** — a `rocket::` type in core
  state makes the domain untestable without a server. Catch: the
  grep gate on the core crate's `[dependencies]` section (zero
  `rocket` hits) plus `cargo test -p <name>-core` standalone.
- **Handler does domain work** — validation inside a handler bypasses
  the core's typed errors and duplicates on the next route. Catch:
  handlers call exactly one core operation; review names the mapping
  for every core error variant.
- **Unmanaged `State`** — a `&State<T>` for a type the builder never
  managed refuses launch (sentinels). Catch: the headless route tests
  construct the real builder, so an unmanaged type fails the test
  gate, not production.
- **Route collisions** — two routes that can match the same request
  abort launch unless `rank` disambiguates. Catch: prefer statically
  distinct paths; where overlap is intended, set `rank` explicitly
  and test both dispatches.
- **Blocking client for concurrent tests** — `local::blocking` cannot
  dispatch simultaneous requests; a test that needs concurrency uses
  `local::asynchronous`. Catch: digest §5; a hanging blocking-client
  test is this trap, not a server deadlock.
- **Feature surprise** — `json`/`secrets`/`tls` are off by default
  (only `http2` is on); a `Json<T>` responder without the `json`
  feature does not compile. Catch: enable features in the surface
  manifest deliberately, listed in the README.
- **Mutex poison mapped silently** — a poisoned service lock turned
  into an empty/`None` response hides a panic. Catch: map poison to
  `Status::InternalServerError` explicitly in the handler.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output.
- Core purity: grep of the core crate's `Cargo.toml`
  `[dependencies]` section for `rocket` — zero hits.
- Theodolite: zero error diagnostics over every template Rust file
  (scaffold + rendered wannier payload), planted-error control caught
  at the exact line; caveat `possibly_incomplete: server_not_quiescent`
  recorded verbatim wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a fresh
  `wannier copy --defaults` render; freeze must-fail control TRIPPED.
- Boudoir: enrolment of `fw-rocket` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "rocket" returns
  `local-rocket`.
