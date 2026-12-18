# Docs digest — Axum 0.8.9 (official sources only)

Digested 2026-12-12 by the W1 Axum lane of the Rust framework templates
programme. Every claim cites the official page it was digested from
(URL + section). Sources: the axum API documentation on docs.rs at the
census version (0.8.9) — axum's crates.io `documentation` field is null
and docs.rs is the API-docs home of record per CENSUS.md row 2 — and
the crate-level guide text carried on that same docs.rs page (the
Tokio project's axum guide material; axum is a Tokio project and its
guide lives in the crate docs). No secondary source is used for any
claim. Companion versions are cited to their crates.io API records,
fetched 2026-12-12 by the census method.

## 1. What axum is

- "axum is an HTTP routing and request-handling library that focuses
  on ergonomics and modularity." High-level features: macro-free
  routing API, declarative request parsing via extractors, a simple
  and predictable error handling model, minimal-boilerplate responses,
  and full use of the `tower` / `tower-http` middleware ecosystem —
  axum has no middleware system of its own; it uses `tower::Service`.
  (https://docs.rs/axum/0.8.9/axum/ — crate root, "High-level features")
- Compatibility: "axum is designed to work with tokio and hyper.
  Runtime and transport layer independence is not a goal."
  (https://docs.rs/axum/0.8.9/axum/ — "Compatibility")

## 2. Core types, traits, and entry points

- `Router` — "The router type for composing handlers and services";
  `Router::new().route(path, method_router)` sets up which paths go
  to which services. `Router<S>` with `S != ()` is a router *missing*
  state of type `S`; `.with_state(s)` provides it and typically
  produces the `Router<()>` that `serve()` accepts.
  (https://docs.rs/axum/0.8.9/axum/ — "Routing", "The `Router<S>` type
  parameter"; struct page `axum/struct.Router.html`)
- `axum::serve(listener, app)` — "Serve the service with the supplied
  listener"; requires the `tokio` feature and (`http1` or `http2`).
  The listener is a `tokio::net::TcpListener`.
  (https://docs.rs/axum/0.8.9/axum/ — "Example", item list `serve`)
- Handlers: "a handler is an async function that accepts zero or more
  extractors as arguments and returns something that can be converted
  into a response." (https://docs.rs/axum/0.8.9/axum/ — "Handlers";
  module `axum::handler`)
- Extractors: a type implementing `FromRequest` (consumes the whole
  request, body included) or `FromRequestParts` (parts only).
  Built-ins include `Path`, `Query`, `Json`, `Form`, `State`,
  `Extension`, `MatchedPath`, `OriginalUri`, `Multipart` (feature).
  The body-consuming extractor must come last in the argument list.
  (https://docs.rs/axum/0.8.9/axum/ — "Handlers"; module `axum::extract`)
- Responses: anything implementing `IntoResponse` can be returned from
  a handler; `&'static str` becomes `200 OK` with
  `content-type: text/plain; charset=utf-8`; `Json<T>` (any
  `serde::Serialize`) becomes `application/json`.
  (https://docs.rs/axum/0.8.9/axum/ — "Responses"; module
  `axum::response`)
- `ServiceExt` — "Extension trait that adds additional methods to any
  `Service`", including `oneshot`, the documented headless test route
  (§6). (https://docs.rs/axum/0.8.9/axum/ — item list, `ServiceExt`)
- Modules of record: `body`, `error_handling`, `extract`, `handler`,
  `middleware`, `response`, `routing`, `serve` (feature-gated),
  `test_helpers` (`__private`).
  (https://docs.rs/axum/0.8.9/axum/ — module list)

## 3. Idiomatic bootstrap (the minimal correct server)

From the crate root "Example" (verbatim shape, estate-authored
variable naming aside): build a `Router` with
`Router::new().route("/", get(|| async { "Hello, World!" }))`, bind
`tokio::net::TcpListener::bind("0.0.0.0:3000").await`, and run
`axum::serve(listener, app).await`. Using `#[tokio::main]` requires
tokio's `macros` and `rt-multi-thread` features (or `full`).
(https://docs.rs/axum/0.8.9/axum/ — "Example")

Required dependencies per the docs: `axum`, `tokio` (the `"full"`
feature "isn't necessary but it's the easiest way to get started"),
and `tower` ("isn't strictly necessary either but helpful for
testing"). (https://docs.rs/axum/0.8.9/axum/ — "Required
dependencies")

## 4. Routing / handler model

- Method routers: `routing::get`, `post`, `put`, `delete`, … compose
  per path: `.route("/foo", get(get_foo).post(post_foo))`.
  (https://docs.rs/axum/0.8.9/axum/ — "Routing")
- Path captures in 0.8 use brace syntax (`/users/{id}`,
  `/files/{*rest}`); the pre-0.8 `:id` / `*rest` forms are gone.
  (https://docs.rs/axum/0.8.9/axum/routing/ — path syntax; also the
  0.8 migration notes in the crate docs)
- Shared state, in the docs' order of preference: the `State`
  extractor ("You should prefer using `State` if possible since it's
  more type safe"), request extensions (`Extension` layer/extractor —
  a missing extension is a runtime `500`), closure captures (most
  verbose), task-local variables (executor-dependent). State is
  cloned for every request; wrapping it in `Arc` makes the clones
  cheap. `FromRef` extracts a substate from the application state.
  (https://docs.rs/axum/0.8.9/axum/ — "Sharing state with handlers")
- Middleware is tower: `Router::layer`, `middleware::from_fn`, and
  the whole `tower` / `tower-http` ecosystem apply unchanged.
  (https://docs.rs/axum/0.8.9/axum/ — crate root; module
  `axum::middleware`)

## 5. Error model

- axum requires every service's error type to be
  `std::convert::Infallible`: "axum makes sure you always produce a
  response by relying on the type system." A handler returning
  `Result<T, E>` where `E: IntoResponse` sends `Err` variants back as
  responses — they are not transport errors. The idiomatic shape is
  an intermediate application error type implementing `IntoResponse`,
  so handlers can use `?`.
  (https://docs.rs/axum/0.8.9/axum/error_handling/ — "axum's error
  handling model")
- Extractor failures reject the request with a response *without*
  calling the handler. (same page — "This also applies to
  extractors")
- Fallible services and fallible middleware are adapted with
  `HandleError` / `HandleErrorLayer`, which convert their errors into
  responses and their error type to `Infallible`.
  (https://docs.rs/axum/0.8.9/axum/error_handling/ — "Routing to
  fallible services", "Applying fallible middleware")

## 6. The documented headless test route

The docs' "Required dependencies" section points at testing via
`tower`: a `Router` is a `tower::Service`, and
`tower::ServiceExt::oneshot(request)` (re-exported for any `Service`
via axum's own `ServiceExt`) drives one request through the router
in-process — no listener, no port. This is the route the scaffold's
surface tests use: build the router with test state, `oneshot` a
`Request`, assert on status and body bytes (`axum::body::to_bytes`).
(https://docs.rs/axum/0.8.9/axum/ — "Required dependencies", item
`ServiceExt`; the axum repo's testing example linked from that
section)

## 7. Feature flags (defaults that matter)

Default-on: `http1`, `json`, `matched-path`, `original-uri`, `tokio`
(enables `axum::serve`), `tower-log`, `tracing`, `form`, `query`.
Opt-in: `http2`, `macros`, `multipart`, `ws`.
(https://docs.rs/axum/0.8.9/axum/ — "Feature flags")

## 8. Core/surface split notes (estate application of the docs)

- Framework-free core: axum types (`Router`, extractors, `Json`,
  `IntoResponse`, `StatusCode`) are HTTP-surface concepts; none
  belongs in the domain crate. The core owns the validated item
  store and its typed errors (`StoreError`), with no axum, tokio, or
  serde dependency.
- Surface-only: the `Router` construction, the `State` extractor
  carrying `Arc<Mutex<CoreStore>>`, the DTOs (`serde` derive), the
  `IntoResponse` mapping from core errors to status codes, and the
  `#[tokio::main]` + `TcpListener` + `axum::serve` bootstrap in
  `main`. The mutex is never held across an `.await` — handlers do
  their core work in one synchronous lock scope (Tiger Style
  concurrency rule; the docs' `Arc` state guidance above is what
  makes the per-request clone cheap).
- Library authors providing `FromRequest` / `IntoResponse` impls for
  reuse should depend on `axum-core` rather than `axum` ("contains
  core types and traits and is less likely to receive breaking
  changes"). The scaffold's surface is an application, not a
  library, so it depends on `axum` itself.
  (https://docs.rs/axum/0.8.9/axum/ — "Building integrations for
  axum")

## 9. Companion versions of record (crates.io API, 2026-12-12)

Fetched by the census method (API `max_stable_version` + matching
version-object `license`):

| Crate | Version | Licence | Role in the scaffold |
|-------|---------|---------|----------------------|
| axum | 0.8.9 | MIT | the framework (CENSUS.md row 2) |
| tokio | 1.54.2 | MIT | surface runtime (`macros`, `rt-multi-thread`, `net`) |
| serde | 1.0.230 | MIT OR Apache-2.0 | DTO derive (surface only) |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | test body parsing (dev) |
| tower | 0.5.3 | MIT | `ServiceExt::oneshot` headless tests (dev) |

## 10. Pitfalls digest

- **Router state mismatch**: a `Router<S>` missing its state cannot
  be served; `.with_state(...)` must be applied before `serve`.
  (§2, "The `Router<S>` type parameter")
- **Extension state is runtime-checked**: extracting an `Extension`
  that was never layered answers `500` at request time, not a
  compile error — prefer `State`. (§4)
- **Body extractor order**: the extractor that consumes the body
  (`Json`, `Form`, `Bytes`, …) must be the last handler argument.
  (§2)
- **Old path syntax**: `:param` captures from axum 0.7 and earlier
  do not exist in 0.8; captures are `{param}` / `{*wildcard}`. (§4)
- **Unconverted service errors kill the connection**: a fallible
  `Service` routed without `HandleError` can terminate the
  connection without a response when it errors. (§5)
