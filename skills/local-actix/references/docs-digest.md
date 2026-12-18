# Docs digest — actix-web 4.23.0 (official sources only)

Digested 2026-12-12 from official sources only: the Actix Web user
guide at https://actix.rs and the API docs at
https://docs.rs/actix-web/4.23.0/actix_web/. Every claim cites its page
(URL + section). Version of record: `actix-web` **4.23.0**, licence
MIT OR Apache-2.0 (CENSUS.md row 3, crates.io API, quoted; re-verified
against the crates.io API on 2026-12-12: `max_stable_version` 4.23.0,
version object `created_at` 2026-12-12T20:28:45.046752Z).

## 1. What the framework is

- Actix Web is "a powerful, pragmatic, and extremely fast web framework
  for Rust" supporting HTTP/1.x and HTTP/2, streaming/pipelining,
  powerful request routing with optional macros, full Tokio
  compatibility, WebSockets, transparent content compression, multipart
  streams, static assets, and TLS via OpenSSL or Rustls; it runs on
  stable Rust 1.89+ (MSRV 1.89).
  — https://docs.rs/actix-web/4.23.0/actix_web/ (§ crate description,
  § Features)
- Crate-name divergence: the web framework's crate is `actix-web`; the
  `actix` crate is the separate actor framework. The census row records
  the same note.
  — ~/workspace/rust-framework-templates-20261212/CENSUS.md row 3 (flag)

## 2. Core types, traits, and entry points

- Top-level re-exports: `App` (the application builder), `HttpServer`
  (the server instance), `HttpRequest`, `HttpResponse`,
  `HttpResponseBuilder`, `Resource`, `Route`, `Scope`, `Either`, and
  the traits `FromRequest`, `Handler`, `Responder`, `HttpMessage`,
  plus `Error` / `ResponseError` and the convenience `Result` type.
  — https://docs.rs/actix-web/4.23.0/actix_web/ (§ Re-exports,
  § Structs, § Traits)
- Modules of record: `web` (route registration + handler utilities),
  `test` (testing helpers), `error`, `guard`, `http`, `middleware`,
  `rt` (re-exports from tokio and actix-rt), `dev`, `body`, `cookie`.
  — https://docs.rs/actix-web/4.23.0/actix_web/ (§ Modules)
- Routing macros (feature `macros`, on by default): `#[get]`,
  `#[post]`, `#[put]`, `#[delete]`, `#[patch]`, `#[head]`,
  `#[options]`, `#[trace]`, `#[route]`, `#[routes]`, `#[scope]`, and
  the runtime macro `#[actix_web::main]` (also usable as
  `#[tokio::main]`) plus `#[actix_web::test]` for tests.
  — https://docs.rs/actix-web/4.23.0/actix_web/ (§ Attribute Macros)

## 3. Idiomatic bootstrap

- Minimal correct bootstrap: handlers are async functions whose
  parameters are extracted from the request (the `FromRequest` trait)
  and whose return type converts into an `HttpResponse` (the
  `Responder` trait). Handlers written with routing macros register
  via `App::service`; manually routed handlers register via
  `App::route(path, web::get().to(handler))`. The `App` is passed to
  `HttpServer::new` as an application factory (a closure), then
  `.bind((host, port))?.run().await`; `#[actix_web::main]` executes
  the async main inside the actix runtime.
  — https://actix.rs/docs/getting-started/ (§ Hello, World!)
- `HttpServer` accepts an application factory rather than an
  instance and constructs an application instance for each thread;
  state that must be shared across threads must be `Send + Sync` and
  created outside the factory closure.
  — https://actix.rs/docs/application/ (§ shared state, "Key
  takeaways")

## 4. Routing / handler model

- All servers are built around the `App` instance, which registers
  routes, resources, and middleware and stores application state
  shared across all handlers within the same scope.
  — https://actix.rs/docs/application/ (opening paragraphs)
- A `web::scope("/app")` acts as a namespace: all its routes share the
  URL path prefix. `App` and `web::Scope` both offer `configure`,
  taking a `fn(&mut web::ServiceConfig)`, so route configuration can
  live in another module or library.
  — https://actix.rs/docs/application/ (§ Application scope,
  § Configure)
- Shared state is registered with `App::app_data(web::Data::new(state))`
  and read in handlers through the `web::Data<T>` extractor;
  internally `web::Data` uses `Arc`, so create the `Data` once before
  registering to avoid a second `Arc`. Mutable shared state wraps its
  fields in `Mutex` (the guide's counter example); the guide warns
  that blocking synchronization primitives inside async handlers need
  care.
  — https://actix.rs/docs/application/ (§ shared state);
  https://actix.rs/docs/extractors/ (§ Other, closing note)
- Guards are objects implementing the `Guard` trait — a predicate over
  the request (e.g. `guard::Host`) usable as a filter on scopes and
  routes.
  — https://actix.rs/docs/application/ (§ Application Guards and
  Virtual Hosting)

## 5. Extractors (handler inputs)

- Extractors are types implementing `FromRequest`, used as handler
  arguments; up to 12 extractors per handler. Only the first
  body-consuming extractor succeeds; `Either<Json<T>, Bytes>` gives
  fallback behaviour.
  — https://actix.rs/docs/extractors/ (opening paragraphs)
- `web::Path<T>` deserializes dynamic `{segment}` path parts (tuple or
  a serde `Deserialize` struct matched by segment name);
  `web::Query<T>` deserializes query parameters via serde_urlencoded
  (failure ⇒ 400); `web::Json<T>` deserializes a request body where
  `T: serde::Deserialize`; `web::Form<T>` does the same for
  URL-encoded forms; `web::Data<T>`, `HttpRequest`, `String`,
  `Bytes`, and `Payload` are also extractors.
  — https://actix.rs/docs/extractors/ (§ Path, § Query, § JSON,
  § URL-Encoded Forms, § Other)
- `Json<T>` failure never reaches the handler: invalid JSON or
  undeserializable data ⇒ 400, unacceptable content type ⇒ 400, body
  over the configured limit ⇒ 413. `web::JsonConfig` (registered via
  `.app_data()`) sets the payload limit and a custom error handler.
  — https://actix.rs/docs/extractors/ (§ JSON, § JSON Configuration)

## 6. Error model

- Handlers return errors through actix-web's own
  `actix_web::error::Error` type and the `ResponseError` trait
  (`error_response()` + `status_code()`); a `Responder` coerces
  `Result<T, E: Into<Error>>` into a response. The default
  `error_response()` renders 500; overriding `status_code()` /
  `error_response()` maps domain errors to statuses (the guide's
  example maps variants to 500 / 400 / 504).
  — https://actix.rs/docs/errors/ (§ Error Handling, § An Example of
  a Custom Error Response)
- Extractors run before the handler; an extraction failure returns the
  extractor error type's `ResponseError` response and the handler is
  not called. Wrapping an extractor in `actix_web::Result<T>` (or
  `Option<T>`) moves that failure into the handler.
  — https://actix.rs/docs/errors/ (§ Error Handling, extractor
  paragraph)
- Error helper functions (`error::ErrorBadRequest`, …) convert
  arbitrary errors into specific HTTP statuses via `map_err`; the
  guide's recommended practice is to split user-facing errors from
  internal ones and map internal failures to a generic message.
  — https://actix.rs/docs/errors/ (§ Error Helpers, § Recommended
  Practices in Error Handling)
- Actix logs all errors at WARN; DEBUG + `RUST_BACKTRACE` adds
  backtraces.
  — https://actix.rs/docs/errors/ (§ Error Logging)

## 7. The documented headless test route

- The `actix_web::test` module is the documented testing surface:
  `test::init_service` initializes a service from an application
  builder instance; `test::TestRequest` builds test requests;
  `test::call_service` calls the service and awaits the response;
  `test::call_and_read_body` / `call_and_read_body_json` return
  response bodies (with `try_` fallible variants); `read_body` /
  `read_body_json` read a `ServiceResponse` payload. No socket is
  bound and no server is started — the service is exercised
  in-process.
  — https://docs.rs/actix-web/4.23.0/actix_web/test/index.html
  (§ Initializing A Test Service, § Calling Test Service,
  § Reading Response Payloads)
- `#[actix_web::test]` marks async test functions to run under the
  actix runtime (the test counterpart of `#[actix_web::main]`).
  — https://docs.rs/actix-web/4.23.0/actix_web/ (§ Attribute Macros,
  `test` entry)

## 8. Companion crates (surface-only, pinned from crates.io)

- `serde` 1.0.230 (`max_stable_version`, crates.io API 2026-12-12;
  licence MIT OR Apache-2.0) with the `derive` feature — required by
  the `Json`/`Path`/`Query` extractors' `Deserialize` bound and by
  `Responder` JSON bodies.
  — https://actix.rs/docs/extractors/ (§ JSON); crates.io API
  `GET /api/v1/crates/serde` (quoted in the lane record)
- `serde_json` 1.0.157 (`max_stable_version`, crates.io API
  2026-12-12; licence MIT OR Apache-2.0) — the JSON body
  (de)serialization actix-web's `Json` extractor/response uses.
  — https://actix.rs/docs/extractors/ (§ JSON); crates.io API
  `GET /api/v1/crates/serde_json` (quoted in the lane record)
- No separate async-runtime dependency is needed in the surface
  crate: `#[actix_web::main]` / `#[actix_web::test]` run on the
  runtime actix-web itself brings (the `rt` module re-exports tokio
  and actix-rt).
  — https://docs.rs/actix-web/4.23.0/actix_web/ (§ Modules, `rt`)

## 9. Core/surface split notes (estate shape, from the docs' seams)

- Framework-free core: the domain service (validation, storage,
  invariants) — nothing in the docs' model requires actix types
  below the handler layer; handlers are thin adapters that extract,
  call the core, and map results/errors to responses.
- Surface-only: `App` construction and `app_data` registration,
  routing macros / `web::resource` registration, extractors
  (`Path`, `Json`, `Data`), the `ResponseError` mapping of core
  errors to status codes (§6's user-facing/internal split), the
  `HttpServer` bootstrap in `main`, and the `test::init_service`
  headless tests (§7).
- State seam: shared mutable domain state lives behind
  `web::Data<Mutex<Core>>` created outside the server factory
  closure (§3/§4) — the one place the surface owns synchronization.

## 10. Pitfalls (digest level)

- State constructed inside the `HttpServer::new` closure is
  per-worker and silently de-synchronizes; construct shared state
  outside and clone the `web::Data` in.
  — https://actix.rs/docs/application/ (§ shared state, "Key
  takeaways")
- Two body-consuming extractors in one handler: only the first
  succeeds.
  — https://actix.rs/docs/extractors/ (opening paragraphs)
- Assuming a handler sees bad JSON: it never runs — the extractor
  answers 400/413 itself unless `JsonConfig` or a `Result<T>`
  extractor says otherwise.
  — https://actix.rs/docs/extractors/ (§ JSON);
  https://actix.rs/docs/errors/ (extractor paragraph)
- Returning internal error text to clients: the guide's recommended
  practice is a user-facing error enum with internal failures mapped
  to a generic body.
  — https://actix.rs/docs/errors/ (§ Recommended Practices)
