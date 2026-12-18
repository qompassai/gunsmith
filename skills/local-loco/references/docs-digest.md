# Loco docs digest — loco-rs 1.4.0 (version-pinned)

Digested 2026-12-12 by the Rust framework templates programme, W1 Loco
lane, from official sources only: the Loco documentation site
(https://loco.rs/) and the docs.rs API documentation for `loco-rs`
1.4.0 (https://docs.rs/loco-rs/1.4.0/loco_rs/). Every claim below
carries its source (URL + section). Census of record:
`~/workspace/rust-framework-templates-20261212/CENSUS.md` row 8 —
`loco-rs`, `"max_stable_version": "1.4.0"`, `"license": "Apache-2.0"`,
stable release dated 2026-11-30.

## 1. What Loco is

- "Loco is Rust on Rails" — a Rails-inspired, convention-over-
  configuration full-stack framework: controllers on Axum, SeaORM
  models, background workers, scheduler, mailers, storage, cache.
  (https://docs.rs/loco-rs/1.4.0/loco_rs/ — crate root, "What's Loco?" /
  "Features of Loco".)
- Getting started is CLI-first: `cargo install loco` (plus
  `sea-orm-cli` when a DB is needed), `loco new` generates an app
  (SaaS / lightweight choices, DB provider, worker type), and the app
  is run with `cargo loco start` (listens on port 5150 in the tour).
  (https://loco.rs/docs/getting-started/tour/ — "A Quick Tour".)
- The generated app is a single crate with `src/app.rs` (the `Hooks`
  impl), `src/controllers/`, `src/models/`, `config/<env>.yaml`, and
  `tests/` (`tests/requests/`, `tests/models/`); generators
  (`cargo loco generate controller|scaffold|model …`) write files and
  inject route registrations into `src/app.rs`.
  (https://loco.rs/docs/getting-started/tour/ — "Adding a CRUD API";
  https://loco.rs/docs/how-to/add-controller/ — "Add a controller".)

## 2. Core types and entry points

- `loco_rs::app::Hooks` — the trait an application implements to
  customise the framework. Required methods: `app_name()`,
  `boot(mode, environment, config)`, `routes(ctx)`,
  `connect_workers(ctx, queue)`, `register_tasks(tasks)`,
  `truncate(ctx)`, `seed(ctx, path)`. **Feature qualification
  (measured by this lane's build gate, 2026-12-12):** `truncate`
  and `seed` are trait members only under the `with-db` feature —
  under `default-features = false` without `with-db`, implementing
  them fails with error[E0407] ("not a member of trait `Hooks`"),
  so a DB-free `Hooks` impl omits them. Provided methods include
  `load_config(env)`, `before_routes`, `after_routes`, `initializers`,
  `middlewares`, `before_run`, `after_context`, `serve`, `on_shutdown`.
  (https://docs.rs/loco-rs/1.4.0/loco_rs/app/trait.Hooks.html — trait
  signature + method docs.)
- `boot` delegates to `loco_rs::boot::create_app`: with a DB,
  `create_app::<Self, Migrator>(mode, environment, config).await`;
  **without a DB, `create_app::<Self>(mode, environment, config).await`**
  — the documented no-DB bootstrap this template uses.
  (https://docs.rs/loco-rs/1.4.0/loco_rs/app/trait.Hooks.html — `boot`,
  "With DB" / "Without DB" examples.)
- The binary entry point of a generated app is the Loco CLI:
  `loco_rs::cli::main::<App>()` (the `cli` feature), driven through
  `cargo loco …` in development.
  (https://loco.rs/docs/getting-started/tour/ — running via
  `cargo loco start`; feature list at
  https://docs.rs/crate/loco-rs/1.4.0/features — `cli` is a default
  feature.)
- `AppContext` — the context every controller receives (config, DB
  connection when present, mailer, queue, environment); controllers
  extract it with Axum's `State<AppContext>`.
  (https://docs.rs/loco-rs/1.4.0/loco_rs/controller/index.html —
  module example; https://loco.rs/docs/how-to/request-tests/ —
  "the same AppContext your controllers see".)
- `loco_rs::Result<T>` — `Result<T, loco_rs::Error>`, the return type
  of handlers and hooks. (https://docs.rs/loco-rs/1.4.0/loco_rs/ —
  crate root re-exports `Result`, `Error`.)

## 3. Routing and the controller model

- An app assembles routes in `Hooks::routes`:
  `AppRoutes::with_default_routes().add_route(controllers::x::routes())`;
  `with_default_routes()` also mounts the built-in `/_ping`,
  `/_health`, `/_readiness` monitoring endpoints.
  (https://loco.rs/docs/how-to/add-controller/ — §3 "Write a controller
  by hand"; https://docs.rs/loco-rs/1.4.0/loco_rs/controller/index.html
  — module example.)
- A controller is a module exposing `pub fn routes() -> Routes`;
  `Routes::new().prefix("items").add("/", get(list)).add("/", post(create))`
  — `Routes::add(uri, axum::routing::MethodRouter)`, plus verb-explicit
  `.get/.post/.put/.delete/.patch` alternatives, `.nest`, `.merge`,
  `.layer` (a `tower::Layer` scoped to one controller).
  (https://docs.rs/loco-rs/1.4.0/loco_rs/controller/struct.Routes.html
  — `add`, `prefix`, `get`, `post`, `merge`, `nest`, `layer` examples;
  paths use Axum's `{id}` capture syntax.)
- `AppRoutes::prefix("/api")` prefixes every controller added after
  it; `Routes::prefix` scopes one controller.
  (https://loco.rs/docs/how-to/add-controller/ — §4–§6.)
- Handlers are Axum handlers returning `Result<Response>`; JSON
  responses go through `loco_rs::controller::format::json(value)`
  (the `format` module: "utility functions for generating HTTP
  responses"). Extractors are Axum's (`State`, `Path`, `Json`), via
  `loco_rs::prelude::*`.
  (https://docs.rs/loco-rs/1.4.0/loco_rs/controller/struct.Routes.html
  — handler examples using `format::json`; controller module page —
  `format` module description.)
- `cargo loco routes` lists the registered routes — the check that a
  controller is actually mounted.
  (https://loco.rs/docs/how-to/add-controller/ — §2.)

## 4. Error model

- `loco_rs::Error` (`loco_rs::errors::Error`, `#[non_exhaustive]`, 34
  variants) is the application-wide error type. Client-facing variants
  map one-by-one to status codes via `impl IntoResponse for Error`:
  `BadRequest(String)` → 400, `NotFound` → 404, `Unauthorized(String)`
  → 401, `CustomError(StatusCode, ErrorDetail)` for an explicit status;
  internal/infrastructure variants (I/O, DB, queue, …) deliberately
  collapse to a generic 500 without leaking details. The controller
  module also offers the free helpers `bad_request(msg)`,
  `not_found()`, `unauthorized(msg)`.
  (https://docs.rs/loco-rs/1.4.0/loco_rs/errors/enum.Error.html —
  variant list + the "two regions" doc; controller module page —
  helper list.)

## 5. Configuration and environments

- Configuration is per-environment YAML in `config/`:
  `config/development.yaml`, `config/test.yaml`,
  `config/production.yaml`; the environment is selected by `LOCO_ENV`
  (or `RAILS_ENV` / `NODE_ENV`); `Hooks::load_config` is the provided
  hook that loads it and may be overridden.
  (https://loco.rs/docs/how-to/request-tests/ and the configuration
  guide surfaced there; Hooks page — `load_config`.)
- Test configuration lives in `config/test.yaml`; DB test setups point
  its `database.uri` at the test database and may set
  `dangerously_truncate: true` (never point it at a database you care
  about). (https://loco.rs/docs/how-to/model-tests/ — §2.)

## 6. The documented headless test route (of record for this template)

- Request (controller) tests need the `testing` Cargo feature in
  dev-dependencies (it pulls `axum-test`, `scraper`, `tree-fs` via
  `testing-core` + `testing-html`), plus `serial_test`:
  `[dev-dependencies] loco-rs = { version = "…", features = ["testing"] }`,
  `serial_test = "…"`.
  (https://loco.rs/docs/how-to/request-tests/ — §1;
  https://docs.rs/crate/loco-rs/1.4.0/features — `testing` =
  `testing-core` + `testing-html`.)
- `loco_rs::testing::request::request::<App, _, _>(|request, ctx| async move { … })`
  boots the app in `Environment::Test` and hands the callback an
  in-memory axum-test `TestServer` plus the `AppContext` — **no real
  bound port, no DB created**. Assertions use the axum-test response
  API (`.get`, `.post`, `.json(...)`, `assert_status_*`, `.text()`).
  (https://loco.rs/docs/how-to/request-tests/ — §2–§3;
  https://docs.rs/loco-rs/1.4.0/loco_rs/testing/request/fn.request.html
  — signature + example.)
- Mark request tests `#[tokio::test]` + `#[serial]` (from
  `serial_test`) whenever they share app-level or DB-level state.
  (https://loco.rs/docs/how-to/request-tests/ — §2;
  https://docs.rs/loco-rs/1.4.0/loco_rs/testing/request/fn.request.html
  — example.)
- `boot_test::<App>()` is the lower-level route when no HTTP is needed
  (boots `Environment::Test` in `ServerOnly` mode and returns the
  `BootResult`); `boot_test_with_create_db` / `request_with_create_db`
  are the DB-creating variants — not used by this DB-free template.
  (https://loco.rs/docs/how-to/request-tests/ — §5;
  https://docs.rs/loco-rs/1.4.0/loco_rs/testing/request/index.html —
  function list.)

## 7. Feature flags (1.4.0)

- Default features: `auth`, `cache_inmem`, `cli`, `compression`,
  `db-postgres`, `db-sqlite`, `generators`, `mailer`, `with-db`,
  `worker`. `with-db` pulls `sea-orm`, `sea-orm-migration`, `sqlx`.
  A DB-free service therefore depends on `loco-rs` with
  `default-features = false` and selects only what it uses (this
  template: `cli` + `cache_inmem`; `testing` in dev-dependencies).
  (https://docs.rs/crate/loco-rs/1.4.0/features — full feature graph.)

## 8. Core/surface split notes (estate application of the above)

- What belongs in the framework-free core crate: the domain service
  itself (here: a validated, bounded in-memory item store) with its
  own typed errors and unit + adversarial tests. It must not name
  `loco_rs`, Axum, or any Loco companion — Loco's own architecture
  keeps business logic in models/services behind the controllers, and
  the core is that layer with the framework removed.
- What is surface-only: the `Hooks` impl (`app.rs` in a generated
  app), the controllers (`Routes` assembly, extractors, `format::json`
  responses), the mapping from core errors onto `loco_rs::Error`
  client-facing variants (§4), the `config/*.yaml` files, the binary
  entry point (`cli::main`), and the request tests (§6).
- Shape conflict, recorded not hidden: a generated Loco app is a
  **single crate** (§1) with the CLI as its entry point, while the
  estate anatomy (ANATOMY §(d)) mandates a two-crate workspace. This
  template keeps the estate core/surface workspace and puts Loco's
  documented application shape (Hooks + controllers + config + CLI
  binary) inside the surface crate — see the lane record's ANATOMY
  DEFECT entry for the conflict and its citation (§1 of this digest).

## 9. Companion crates pinned by the scaffold (crates.io records)

- `tokio` 1.54.2, MIT — `"max_stable_version": "1.54.2"` (crates.io
  API, `GET https://crates.io/api/v1/crates/tokio`, read 2026-12-12):
  the async runtime for `#[tokio::main]` and `#[tokio::test]`.
- `serde` 1.0.230 (docs.rs crate page title `serde 1.0.230`, read
  2026-12-12): DTO derive (`Serialize`/`Deserialize`) for controller
  payloads and core item views.
- `serde_json` 1.0.157 (docs.rs crate page title `serde_json 1.0.157`,
  read 2026-12-12): JSON assertions in the request tests.
- `async-trait` 0.1.92 (docs.rs crate page title `async-trait 0.1.92`,
  read 2026-12-12): the `#[async_trait]` attribute the documented
  `Hooks` impl carries.
- `serial_test` 4.0.1 (docs.rs crate page title `serial_test 4.0.1`,
  read 2026-12-12; MSRV 1.93.1 noted on that page): the `#[serial]`
  attribute the documented request-test route requires (§6).
