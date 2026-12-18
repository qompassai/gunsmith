---
name: local-warp
description: >-
  Work on Warp 0.4.4 web services in the estate shape: every Warp
  surface follows the core/surface split — a framework-free core crate
  holding the domain logic (validated, bounded, in-memory), and a
  surface crate that alone depends on Warp, pins warp at =0.4.4 with
  the server and test features enabled, composes its routes as
  Filters, maps core errors to rejections/status codes at the
  boundary, and is exercised headlessly through warp::test (no server
  is started in tests). Covers the Filter composition model, the
  rejection error model, the idiomatic bootstrap on tokio, and the
  checked procedures for creating a web service from the ardor
  scaffold / wannier cell, adding a route, and upgrading the pinned
  version. Use when writing or reviewing a warp service, a Filter
  chain, a rejection handler, or a warp::test test. Trigger keywords:
  warp, Filter, rejection, warp::test, web service, hyper.
metadata:
  origin_lane: rust-framework-templates-w1-warp-20261212
  content_label: sfw
---

# Warp — composable web services (core/surface web-service)

One job: every Warp service in this estate keeps the same shape —
domain logic in a framework-free core crate that never names Warp,
and all Warp contact (the filter tree, rejections, JSON DTOs, the
tokio runtime, `warp::serve`) in one surface crate pinned to the
census version — so the domain can be tested without HTTP, the HTTP
surface can be tested headlessly through `warp::test`, and a Warp
upgrade is one pinned-version event, never a treasure hunt.

Authored 2026-12-12 by the Rust framework templates programme, wave
W1 (the Warp lane; record:
`~/workspace/rust-framework-templates-20261212/W1-Warp-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 7 — Warp, crate `warp`, version of record **0.4.4**
(`"max_stable_version": "0.4.4"`, crates.io API), licence `"MIT"`.
Docs digested from official sources only (https://docs.rs/warp, the
warp project repo https://github.com/seanmonstar/warp) into
`references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/warp/web-service` (wannier repo), boudoir
link-record id `fw-warp` (`catalogue/templates/warp.json`), ardor
scaffold `ardor/scaffolds/warp-web-service/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (0.4.4) digest of
  the official Warp docs: the Filter model and composition, the
  idiomatic bootstrap, the routing/handler model, the rejection error
  model, the documented headless test route (`warp::test`), the
  feature-flag table (0.4.4 has no default features), and the
  core/surface split notes — every claim cited to its official page
  (URL + section).

## The shape of record

- **Pins:** `warp = "=0.4.4"` with features `["server", "test"]` in
  the surface crate only (exact-requirement fleet-pin discipline,
  following ardor's `rmcp = "=3.8.0"` precedent). Companions, surface
  crate only: `tokio = "=1.54.2"` (features `macros`, `rt-multi-thread`
  — warp's runtime; crates.io record: tokio 1.54.2, MIT),
  `serde = "=1.0.230"` (feature `derive`) and `serde_json = "=1.0.157"`
  (wire DTOs; crates.io records: MIT OR Apache-2.0). Edition 2024 in
  every crate; `license = "Apache-2.0"` in every estate package;
  toolchain pin `rust-toolchain.toml` = estate pin
  nightly-2026-09-25.
- **Workspace shape:** `warp-web-service/` — a Cargo workspace with
  `crates/<name>-core` (framework-free: a validated, bounded in-memory
  item store / domain service with unit + adversarial tests; its
  `Cargo.toml` dependency list contains no framework crate — a
  mechanical grep gate) and `crates/<name>-surface` (Warp-owned:
  `src/lib.rs` exposing the composed `routes(store)` filter tree,
  `src/main.rs` with `#[tokio::main]` + `warp::serve`, JSON DTOs,
  and `warp::test` integration tests).
- **Routing discipline:** routes are filter composition — method
  filter `and` path filter `and` body/state extraction, `or`-combined
  into one tree, finished with `.recover(handle_rejection)`. Shared
  state is an `Arc<Mutex<Core>>` cloned into the tree by a
  `with_store` filter (`warp::any().map(move || store.clone())`).
  Handlers return `Reply` values; domain failures cross the boundary
  as explicit status replies (404/405/422), never as panics.
- **Testing discipline:** surface tests use `warp::test::request()`
  (`.reply(&routes)` / `.matches(&routes)`) — no server is started,
  no port is bound. The `test` feature is what makes `warp::test`
  exist; it is enabled on the surface crate itself so the tests run
  under plain `cargo test`.

## Checked procedures

### Create a web service from the scaffold

1. Copy `ardor/scaffolds/warp-web-service/` (or render the wannier
   cell `cells/rust/templates/warp/web-service` with `wannier copy
   --defaults`) to the new project's home; rename the crates if the
   service needs its own names, keeping the `-core` / `-surface`
   suffix split.
2. State the domain in the core crate first (types, validation,
   bounded store, typed errors) with its tests; the core must build
   and test with no Warp present: `cargo test --locked -p <name>-core`.
3. Author the routes in the surface `lib.rs`: one composed filter per
   route, state via the `with_store` filter, DTOs at the boundary,
   the tree `or`-combined and `.recover(...)`-finished.
4. Bind in `main.rs`: construct the core store, build `routes(store)`,
   `warp::serve(routes).run(([127, 0, 0, 1], port)).await;` under
   `#[tokio::main]`.
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a route (a new endpoint)

1. If the endpoint is domain logic, add it to the core first, with a
   test (a read is a core query; a write is a core command returning
   the core's typed error).
2. Add the DTO (if any) and the route filter in the surface `lib.rs`;
   compose it into the tree with `or`; map the core error to its
   status reply at the boundary.
3. Add a `warp::test` test for the route: the happy path (status +
   body) and one adversarial path (missing resource, invalid input,
   or wrong method).
4. Rebuild `--locked`; re-run the core-purity grep gate (the new code
   must not have pulled a framework crate into the core).

### Upgrade the framework version

1. Re-run the census method for `warp` (crates.io API
   `max_stable_version` + the matching version object's `license`);
   file the delta against CENSUS.md row 7 — never bump silently.
   Re-check the feature-flag table for the new version (0.4.4 has no
   default features; a later line may differ).
2. Change the pin to the new `=<version>`; move tokio/serde pins only
   on their own census evidence; regenerate `Cargo.lock`
   (`cargo update -p warp`) and commit the lockfile with the pin
   change.
3. Re-run the full build+test gate and the theodolite validation of
   the template Rust; record the upgrade in the scaffold README's
   census citation and in this skill's shape section in the same act.

## Pitfalls / failure catalogue

- **Warp leaks into the core crate** — a `warp::` type (or a tokio /
  serde dependency) in the core makes the domain untestable without
  HTTP machinery and un-reusable. Catch: the grep gate on the core
  crate's `Cargo.toml` `[dependencies]` section (zero framework hits)
  plus `cargo test -p <name>-core`.
- **Missing feature flags** — warp 0.4.4 enables *nothing* by default:
  without `server` there is no `warp::serve`; without `test` there is
  no `warp::test` module and the surface tests do not compile. Catch:
  the surface manifest names both features beside the pin; a missing
  one is a compile error naming the gated item.
- **`map` where rejection is needed** — a `map` closure cannot reject;
  a fallible handler belongs in `and_then` returning
  `Err(warp::reject::custom(...))`, or the route replies with an
  explicit status. Catch: review every `map` for a hidden failure
  case; the digest §4 model governs.
- **Unrecovered rejection shape drift** — an `or` chain's accumulated
  rejections decide the status an unmatched request gets; adding a
  route can silently change another route's 404/405 behaviour. Catch:
  the surface tests pin the health route's 200, the missing item's
  404, and a wrong-method 405; a drift fails a named test.
- **Mutex held across `.await`** — the store lock is taken inside the
  synchronous handler body and dropped before any await point (the
  handlers here never await while holding it). Catch: handlers are
  plain `map` closures over the locked store; an `and_then` async
  block that locks is reviewed for the await-while-held shape.
- **`recover` changes the tree's Error type** — a filter finished
  with `.recover(handler)` has `Error = Infallible`, not `Rejection`:
  declaring `Error = Rejection` on the recovered tree fails with
  E0271 (proven at this template's first build gate, 2026-12-12).
  Catch: the composed `routes()` signature declares
  `Error = Infallible`; the individual un-recovered route filters
  keep `Error = Rejection`. Corollary for tests: `warp::test`'s
  `matches()` is meaningless on a recovered tree (recovery turns
  every rejection into a reply, so everything "matches") — assert
  on the reply's status instead.
- **Unbounded input** — item names are length-capped and the store is
  capacity-capped in the core, with typed errors at the cap; the
  surface maps the cap error to 422. Catch: the core adversarial
  tests (empty name, over-long name, duplicate id, store full).
- **Version drift between the skill, the scaffold, and the cell** —
  the three artefacts pin the same census version. Catch: the upgrade
  procedure changes all three in one act, lockfile included.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output.
- Core purity: grep of the core crate's `Cargo.toml` `[dependencies]`
  section for warp/tokio/serde — zero hits.
- Theodolite: zero error diagnostics over every template Rust file
  (scaffold + rendered wannier payload), planted-error control caught
  at the exact line; caveat `possibly_incomplete: server_not_quiescent`
  recorded verbatim wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a fresh
  `wannier copy --defaults` render; freeze must-fail control TRIPPED.
- Boudoir: enrolment of `fw-warp` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "warp" returns
  `local-warp`.
