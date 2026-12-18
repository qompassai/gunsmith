# Salvo docs digest — salvo 1.3.0 (version-pinned)

Digested 2026-12-12 from official sources only: the Salvo guide at
https://salvo.rs and the API docs at https://docs.rs/salvo/1.3.0/salvo/.
Every claim cites its page (URL + section). Census of record:
`~/workspace/rust-framework-templates-20261212/CENSUS.md` row 6 — crate
`salvo`, `"max_stable_version": "1.3.0"`, `"license": "Apache-2.0"`
(crates.io API), stable release dated 2026-12-07.

## 1. Core types and entry points

- The crate root re-exports the whole framework surface: `Router`,
  `Service`, `Server`, `Request`, `Response`, `Depot`, `FlowCtrl`,
  `Error` / `Result`, and the traits `Handler`, `Listener`, `Writer`,
  `Scribe`, `Extractible` (docs.rs salvo 1.3.0 crate page, "Structs" /
  "Traits" lists). `salvo::prelude` is "a list of things that
  automatically imports into application use" (same page, `prelude`
  module) — the idiomatic import is `use salvo::prelude::*;`.
- `Handler` is the central trait: "Processes a request and writes to a
  response" (crate page, trait list). Its full form is
  `async fn handle(&self, req: &mut Request, depot: &mut Depot, res: &mut Response, ctrl: &mut FlowCtrl)`
  (salvo.rs guide, Concepts / Handler, "What is a Handler").
- `Depot` is per-request temporary storage: "Store temporary data for
  the current request" (crate page, struct list). Middleware passes
  data to endpoints through it.
- `FlowCtrl` "Controls execution of a matched handler chain" (crate
  page): `ctrl.call_next(req, depot, res).await` continues the chain
  (the onion model), `ctrl.skip_rest()` skips the remaining handlers
  (guide, Concepts / Handler, "Middleware and the Onion Model").
- `Service` wraps a `Router` into the request-serving value
  (`Service::new(router)`); `Server::new(acceptor).serve(router).await`
  serves it over a bound listener (guide, Quick Start; docs.rs
  `salvo::test` example).

## 2. Idiomatic bootstrap

From the Quick Start (salvo.rs guide, Quick Start, "Write Your First
Salvo Program"), at edition 2024 with `rust-version = "1.94"` (Salvo's
MSRV is 1.94, same page, "Install Rust"):

```toml
[dependencies]
salvo = "1.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

```rust
use salvo::prelude::*;

#[handler]
async fn hello() -> &'static str { "Hello World" }

#[tokio::main]
async fn main() {
    let acceptor = TcpListener::new("0.0.0.0:8698").bind().await;
    let router = Router::new().get(hello);
    Server::new(acceptor).serve(router).await;
}
```

- The async runtime is Tokio, brought by the application, not by
  Salvo: the manifest pairs `salvo` with `tokio` (macros +
  rt-multi-thread) and `#[tokio::main]` (Quick Start).
- Feature flags shape the compiled surface (docs.rs crate page,
  "Feature flags"): defaults include `server`, `http1`, `http2`,
  `cookie`, `routing-regex`, the `catcher-*` error-page formats, and
  `test` (testing utilities). Middleware such as `cors`, `csrf`,
  `compression`, `session`, `websocket`, `oapi` are opt-in features.
  A minimal HTTP/1-only build is documented as
  `salvo = { version = "1", default-features = false, features = ["server", "http1"] }`
  (same page).

## 3. Routing and handler model

- `Router` is a tree of filters; a route matches when its filters
  consume the whole path (guide, Concepts / Router, "What is
  Routing"). The recommended shape is tree-like:
  `Router::with_path("writers").get(list).post(create).push(Router::with_path("{id}").get(show).patch(edit).delete(remove))`
  (same page, "Tree-like Definition"). Method helpers `.get`, `.post`,
  `.patch`, `.delete`, `.put` attach the goal handler for that method.
- Path parameters are `{name}` segments, read back with
  `req.param::<T>("name")` (same page, "Retrieving Parameters from
  Routes"). Typed wisps constrain matching: `{id:num}` matches digit
  segments (with range forms like `{id:num(3..=10)}`); `{**rest}`
  wildcards match the remaining path (same page).
- Middleware is any `Handler` added with `.hoop(...)` on a `Router`
  (affects that router and its descendants), on the `Service`, or on
  the `Catcher` (guide, Concepts / Handler, "Handler as Middleware").
- `#[handler]` on a function generates the `Handler` impl: unused
  parameters (`req`, `depot`, `res`, `ctrl`) may be omitted, in any
  order, and any return type implementing `Writer`/`Scribe` (e.g.
  `&'static str`, `String`) is rendered as the response (guide, Quick
  Start, "Detailed Explanation"; Concepts / Handler, "Using the
  `#[handler]` Macro"). `#[handler]` also applies to a struct's `impl`
  block, whose `handle` method becomes the trait implementation —
  the route to a handler that owns state (same page).
- A handler may instead implement `Handler` directly with
  `#[async_trait]` (guide, Concepts / Handler, "Directly Implementing
  the Handler Trait") — the estate template uses this form for its
  stateful handlers so the state ownership is explicit in the type.

## 4. Error model

- A handler may return `Result<T, E>` where both `T` and `E`
  implement `Writer`; the `Err` value writes the error response
  (guide, Concepts / Handler, "Handling Errors").
- `salvo::http::StatusError` is the built-in error value: a
  `#[non_exhaustive]` struct with `code: StatusCode`, `name`,
  `brief`, `detail`, `cause`, `origin` fields, named constructors per
  status (`StatusError::bad_request()`, `::not_found()`,
  `::conflict()`, `::payload_too_large()`,
  `::internal_server_error()`, …) and builder setters `.brief(...)`,
  `.detail(...)`, `.cause(...)` (docs.rs salvo 1.3.0,
  `salvo::http::StatusError`). It is rendered directly:
  `res.render(StatusError::payload_too_large())` (guide, Concepts /
  Handler, "Directly Implementing the Handler Trait").
- Unmatched routes and rendered `StatusError`s are formatted by the
  `Catcher`: built-in error pages are plain text unless the
  `catcher-html` / `catcher-json` / `catcher-xml` features are enabled
  (docs.rs crate page, "Feature flags" notes).

## 5. The documented headless test route

`salvo::test` (feature `test`, on by default) is the documented way to
exercise a service without binding a socket (docs.rs salvo 1.3.0,
`salvo::test`):

```rust
use salvo::prelude::*;
use salvo::test::{ResponseExt, TestClient};

#[tokio::test]
async fn test_hello() {
    let service = Service::new(route());
    let content = TestClient::get("http://0.0.0.0:8698/")
        .send(&service).await
        .take_string().await.unwrap();
    assert!(content.contains("Hello"));
}
```

- `TestClient::get/post/put/...` builds a `RequestBuilder`;
  `.send(&service)` dispatches against a `Service` (or a `Router` /
  `Handler` via `SendTarget`); `ResponseExt::take_string()` reads the
  body. No port is bound and no server is left running — this is the
  estate template's surface-test route.

## 6. Core/surface split notes

Salvo's own architecture separates `salvo_core` (routing, handler,
HTTP types — re-exported as `salvo::core`) from the feature crates
(`salvo_cors`, `salvo_session`, … re-exported under feature flags;
docs.rs crate page, module list). The estate split is the same idea
one level up:

- **Core crate (framework-free):** domain state and rules only — the
  item store, its validation, its bounds, its typed errors. No
  `salvo`, no `tokio`: the core is synchronous and unit-testable
  without a runtime.
- **Surface crate (Salvo-owned):** the `Router` tree, the handlers
  (which translate core outcomes into `StatusError`s), the shared
  state handle (`Arc<Mutex<Core>>` owned by the handler structs),
  `TcpListener` + `Server` in `main`, and the `TestClient` surface
  tests. Companion crate: `tokio` pinned at its current stable
  (1.54.2, MIT, crates.io API 2026-12-12) with features
  `["macros", "rt-multi-thread"]` per the Quick Start manifest.

## 7. Digest-level pitfalls

- Returning a type that does not implement `Writer` from a
  `#[handler]` function is a compile error, not a runtime one — the
  fix is a `Writer` type or an explicit `res.render(...)` (guide,
  Concepts / Handler).
- A route whose filters do not consume the entire path does not
  match: `Router::with_path("articles")` alone never matches
  `/articles/123` (guide, Concepts / Router, "What is Routing").
- Feature unification can silently re-enable HTTP/2 (`full`,
  `proxy`, `acme`, … pull `h2` back in) — a minimal-feature build
  must be checked against the lockfile, not the manifest alone
  (docs.rs crate page, "Feature flags" notes).
- `jwt-auth` and `jwt-auth-ring` enable the same middleware with
  different crypto providers; enabling both requires
  `jwt_auth::install_crypto_provider()` before any JWT operation
  (docs.rs crate page).
