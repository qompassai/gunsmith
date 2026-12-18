---
name: local-loco
description: >-
  Loco (loco-rs) 1.4.0 web services in the estate shape: a framework-free core
  crate holding the domain service, and a surface crate that alone depends on
  Loco, pinned loco-rs = "=1.4.0" with default features off (DB-free services
  select cli + cache_inmem; testing in dev-dependencies), with a Hooks impl
  booting via the no-DB create_app, controllers assembled as Routes and
  mounted through AppRoutes::with_default_routes, config/<env>.yaml per
  environment, a cli::main binary, and headless request tests via
  loco_rs::testing::request with #[serial]. Covers the Hooks trait,
  Routes/AppRoutes model, Error status mapping, feature discipline, and
  procedures for creating a service from the ardor scaffold / wannier cell,
  adding a controller, and upgrading the pinned version. Use when
  writing/reviewing a Loco app, a Hooks impl, a Loco controller, or a loco-rs
  dependency. Trigger keywords: loco, loco-rs, Hooks, AppRoutes, Routes,
  create_app, boot_test, testing::request, cargo loco, web service.
metadata:
  origin_lane: rust-framework-templates-w1-loco-20261212
  content_label: sfw
---

# Loco — Rails-shaped web services (core/surface web-service)

One job: every Loco service in this estate keeps the same shape — the
domain service in a framework-free core crate that never names Loco,
and all Loco contact (the `Hooks` impl, controllers, config YAML, the
CLI binary, request tests) in one surface crate pinned to the census
version — so the domain can be tested without a framework, the HTTP
surface can be exercised headlessly through Loco's own testing route,
and a Loco upgrade is one pinned-version event, never a treasure hunt.

Authored 2026-12-12 by the Rust framework templates programme, wave
W1 (the Loco lane; record:
`~/workspace/rust-framework-templates-20261212/W1-Loco-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 8 — Loco, crate of record `loco-rs`, version of record **1.4.0**
(`"max_stable_version": "1.4.0"`, crates.io API), licence
`"Apache-2.0"`. Docs digested from official sources only
(https://loco.rs/, https://docs.rs/loco-rs) into
`references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/loco/web-service` (wannier repo), boudoir
link-record id `fw-loco` (`catalogue/templates/loco.json`), ardor
scaffold `ardor/scaffolds/loco-web-service/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (1.4.0) digest of
  the official Loco docs: what Loco is and its generated-app shape,
  the `Hooks` trait and the no-DB `create_app` bootstrap, the
  `Routes`/`AppRoutes` controller model, the `Error` status mapping,
  configuration/environments, the documented headless request-test
  route, the 1.4.0 feature graph, the core/surface split notes, and
  the companion-crate pins — every claim cited to its official page
  (URL + section).

## The shape of record

- **Pins:** `loco-rs = "=1.4.0"` in the surface crate only (exact-
  requirement fleet-pin discipline, following ardor's
  `rmcp = "=3.8.0"` precedent), with `default-features = false`:
  Loco's defaults pull `with-db` (SeaORM + sqlx), auth, mailers and
  generators that a DB-free service does not use. This template
  selects `cli` + `cache_inmem`; dev-dependencies add `testing`.
  Companions pinned at their crates.io records (digest §9): tokio
  `=1.54.2`, serde `=1.0.230`, serde_json `=1.0.157`, async-trait
  `=0.1.92`, serial_test `=4.0.1` (dev). Edition 2024 in every crate;
  `license = "Apache-2.0"` in every estate package; toolchain pin
  `rust-toolchain.toml` = estate pin nightly-2026-09-25.
- **Workspace shape:** `loco-web-service/` — a Cargo workspace with
  `crates/<name>-core` (framework-free: a validated, bounded in-memory
  item store / domain service with its own typed errors and unit +
  adversarial tests; its `Cargo.toml` dependency list contains no
  Loco crate — a mechanical grep gate) and
  `crates/<name>-surface` (Loco-owned, below).
- **Surface shape (Loco's documented application shape, inside the
  surface crate):** `src/lib.rs` exposes `app::App` (the `Hooks`
  impl) and `controllers::items`; `src/app.rs` implements `Hooks`
  with the documented no-DB boot
  (`create_app::<Self>(mode, environment, config)`),
  `routes()` returning
  `AppRoutes::with_default_routes().add_route(controllers::items::routes())`;
  `src/controllers/items.rs` exposes `pub fn routes() -> Routes`
  (`Routes::new().prefix("items").add("/", get(list)).add("/", post(create)).add("/{id}", get(show))`);
  `src/bin/loco-web-service.rs` is the CLI entry
  (`loco_rs::cli::main::<App>()` under `#[tokio::main]`);
  `config/{development,test,production}.yaml` sit at the surface
  crate root, where Loco's default `load_config` looks for them.
- **Error discipline:** core errors are the core's own typed enum;
  the controller maps them onto Loco's client-facing variants exactly
  once — validation → `Error::BadRequest`, missing item →
  `Error::NotFound` — and Loco's `IntoResponse` impl renders the
  status. No core type ever appears in a response body except as a
  serde DTO defined in the surface.
- **State discipline:** the DB-free template keeps the core store
  behind a process-wide `OnceLock<Mutex<ItemStore>>` in the surface
  crate (documented in the scaffold README as the template's no-DB
  state route; a DB-backed service replaces it with SeaORM models
  behind the same controller surface). Request tests are `#[serial]`
  because they share that store.
- **Testing discipline:** surface behaviour is proven headlessly via
  the documented route — `loco_rs::testing::request::<App, _, _>`
  with the `testing` feature in dev-dependencies, `#[tokio::test]`
  + `#[serial]`, asserting on the in-memory axum-test `TestServer`
  responses. No server is left running; no port is bound beyond the
  in-memory test server.

## Checked procedures

### Create a web service from the scaffold

1. Copy `ardor/scaffolds/loco-web-service/` (or render the wannier
   cell `cells/rust/templates/loco/web-service` with
   `wannier copy --defaults`) to the new project's home; rename the
   crates if the service needs its own names, keeping the `-core` /
   `-surface` suffix split.
2. State the domain in the core crate first (types, validation,
   bounded store, typed errors) with its tests; the core must build
   and test with no Loco present:
   `cargo test --locked -p <name>-core`.
3. Write the controller in the surface crate: handlers over the core
   service, `routes() -> Routes`, error mapping per the discipline
   above; register it in `app.rs`'s `Hooks::routes` with
   `.add_route(...)`.
4. Adjust `config/*.yaml` for the service's environments (the test
   config is what the request tests boot).
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a controller (a new endpoint group)

1. If the endpoint is domain logic, add it to the core first, with a
   test (a read is a core query; a write is a core command with
   validation).
2. Add `src/controllers/<name>.rs` with handlers +
   `pub fn routes() -> Routes` (`Routes::new().prefix("<name>")…`);
   declare the module in `src/controllers/mod.rs`.
3. Mount it in `src/app.rs`: `.add_route(controllers::<name>::routes())`
   in `Hooks::routes`. (In a generated app the generator injects
   this; in the template it is a hand edit — the docs' hand-written
   controller route.)
4. Add a request test in `tests/requests.rs` through
   `testing::request` covering the happy path and one adversarial
   path (invalid input → 400, missing resource → 404).
5. Rebuild `--locked` and re-run the full test gate.

### Upgrade the framework version

1. Re-run the census method for `loco-rs` (crates.io API
   `max_stable_version` + the matching version object's `license`);
   file the delta against CENSUS.md row 8 — never bump silently.
2. Change the pin to the new `=<version>`; re-check the feature
   graph for that version (features are the moving part: names and
   defaults change between Loco releases) and adjust the selected
   feature set in the same commit; regenerate `Cargo.lock` and
   commit it with the pin change.
3. Re-run the full build+test gate and the theodolite validation of
   the template Rust; record the upgrade in the scaffold README's
   census citation and in this skill's shape section in the same act.

## Pitfalls / failure catalogue

- **Loco leaks into the core crate** — a `loco_rs::` type in the
  domain makes the core untestable without booting the framework.
  Catch: the grep gate on the core crate's `Cargo.toml` (no
  `loco-rs` dependency) plus `cargo test -p <name>-core`.
- **Leaving default features on for a DB-free service** — the
  defaults pull `with-db` (SeaORM, sqlx for two databases), auth,
  mailers and code generators: a much larger tree, native build
  dependencies, and a boot that expects a database. Catch: the
  surface manifest carries `default-features = false` with the
  selected features named; the lockfile's package count is the
  tell-tale.
- **Using the DB boot for a DB-free app** —
  `create_app::<Self, Migrator>` is the with-DB form; the documented
  no-DB form is `create_app::<Self>`. Catch: the Hooks docs carry
  both examples side by side; the template's `app.rs` cites the
  no-DB one.
- **Request tests racing each other** — request tests share
  app-level state (here, the process-wide store); un-serialised
  tests interleave. Catch: every request test carries `#[serial]`,
  per the documented route.
- **Testing without the `testing` feature** —
  `loco_rs::testing` is feature-gated; the import fails to resolve
  in a plain build. Catch: `testing` lives in the surface crate's
  dev-dependencies only — never in `[dependencies]`, or the test
  harness (axum-test, scraper) ships in the service.
- **Booting with the default worker mode and no queue** — Loco's
  default `workers.mode` is `BackgroundQueue`, which refuses to
  boot without a `queue:` section ("workers.mode is
  BackgroundQueue but no `queue` configuration is present"). A
  DB-free, queue-free service sets `workers: { mode:
  ForegroundBlocking }` in every `config/<env>.yaml`. Catch: the
  request tests fail at boot with exactly that message (measured
  by the W1 lane's build gate run 2, 2026-12-12).
- **Implementing `Hooks::truncate` / `Hooks::seed` in a DB-free
  app** — both are trait members only under `with-db`; without it
  they are error[E0407] "not a member of trait `Hooks`". Catch:
  the DB-free `Hooks` impl omits them (measured by the W1 lane's
  build gate run 1, 2026-12-12).
- **Config drift from the boot's working directory** — Loco's
  default `load_config` reads `config/<env>.yaml` relative to the
  process working directory; tests run with the surface crate as
  cwd, a deployed binary with its own. Catch: the config directory
  ships at the surface crate root and the README names the cwd
  contract; a missing file fails boot loudly, never silently.
- **Mapping core errors ad hoc per handler** — statuses drift
  between endpoints. Catch: one `From<CoreError> for Error` (or one
  mapping function) in the controller module; handlers use `?`.
- **Editing generated routes by hand in a generated app** — the
  generator injects `.add_route(...)` into `src/app.rs`; a manual
  edit that drops a mount compiles fine and 404s at runtime. Catch:
  `cargo loco routes` (or the request test) proves every controller
  is mounted.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output.
- Core purity: grep of the core crate's `Cargo.toml`
  `[dependencies]` section for `loco` — zero hits.
- Theodolite: zero error diagnostics over every template Rust file
  (scaffold + rendered wannier payload), planted-error control
  caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail control
  TRIPPED.
- Boudoir: enrolment of `fw-loco` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "loco" returns
  `local-loco`.
