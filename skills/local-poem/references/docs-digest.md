# Poem 3.1.12 — docs digest

Version-pinned digest of the official Poem docs, authored 2026-12-12 by
the Rust framework templates programme, wave W1 lane (record:
`~/workspace/rust-framework-templates-20261212/W1-Poem-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 5 — crate `poem`, `"max_stable_version": "3.1.12"`, licence
`"MIT OR Apache-2.0"` (version object of 3.1.12), stable release dated
2025-07-28 (`"created_at": "2025-07-28T04:39:14.775671Z"`, crates.io API).
Every claim below cites the official page it was digested from (URL +
section). Sources are official only: docs.rs for the pinned version and
the project repo (github.com/poem-web/poem).

## 0. Maintenance signal (census WATCH of record)

CENSUS row 5 carries a WATCH: the newest stable release (3.1.12) is
dated 2025-07-28. Read from the project's own repo page on 2026-12-12
(https://github.com/poem-web/poem, repository details + README): the
repo is public, not archived, default branch `master` at commit
`eddf799728955fa183835ebadd5b834b9ad903d3`, 1,539 commits, and its
README announces "the upcoming Poem 4 release family" with a
major-release migration guide and dependency upgrade notes. Signal:
the project is active and preparing a major release; the 3.1.x line is
simply the current stable line. A watch is not a skip — the template
pins 3.1.12 as censused.

## 1. Core types, traits, and entry points

- `Endpoint` is the central trait: "a type that can handle HTTP
  requests", returning `Result<T: IntoResponse, Error>`. The
  `#[handler]` attribute macro converts an async (or sync) function
  into an endpoint. — https://docs.rs/poem/3.1.12/poem/ §Endpoint
- Top-level re-exports include `Endpoint`, `EndpointExt`,
  `IntoEndpoint`, `Error`, `Result`, `Middleware`, `FromRequest`,
  `IntoResponse`, `RequestBody`, `Request`, `Response`, `Route`,
  `RouteDomain`, `RouteMethod`, `RouteScheme`, `Server`, `Body`, and
  the method helpers `get`, `post`, `put`, `delete`, `head`, `patch`,
  `options`, `trace`, `connect`. — https://docs.rs/poem/3.1.12/poem/
  (crate root, re-export list)
- Modules: `endpoint`, `error`, `http` (the `http` crate's types),
  `i18n` (feature), `listener` (feature `server`), `middleware`,
  `session` (feature), `test` (feature `test`), `web` (extractors and
  response types). — https://docs.rs/poem/3.1.12/poem/ (crate root,
  module list)

## 2. Idiomatic bootstrap (Quickstart)

The documented minimal server: build a `Route` with `.at(path,
method-handler)`, bind a `TcpListener`, and run a `Server`:

```rust
use poem::{Route, Server, get, handler, listener::TcpListener, web::Path};

#[handler]
fn hello(Path(name): Path<String>) -> String {
    format!("hello: {}", name)
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Route::new().at("/hello/:name", get(hello));
    Server::new(TcpListener::bind("0.0.0.0:3000")).run(app).await
}
```

— https://docs.rs/poem/3.1.12/poem/ §Quickstart. Poem is async on
Tokio: the entry point is `#[tokio::main]`, so the surface crate needs
a Tokio runtime (companion pin: `tokio = "=1.54.2"`, crates.io API
`max_stable_version` read 2026-12-12).

## 3. Routing and the handler model

- Three routing objects: `Route` (by path), `RouteDomain` (by Host),
  `RouteMethod` (by HTTP method). Method helpers (`get`, `post`, …)
  build a `RouteMethod`; one path can carry several methods:
  `Route::new().at("/user/:id", get(get_user).delete(delete_user))`.
  — https://docs.rs/poem/3.1.12/poem/ §Routing
- Path parameters use `:name` segments and are read with the
  `Path<T>` extractor (`Path<String>`, `Path<(String, String)>`, or a
  Deserialize struct). `Route` also nests (`nest`) and matches
  wildcards. — https://docs.rs/poem/3.1.12/poem/struct.Route.html
- Handlers are ordinary functions annotated `#[handler]`; their
  parameters are extractors and their return value is the response
  (see §4, §5). — https://docs.rs/poem/3.1.12/poem/ §Endpoint

## 4. Extractors

- An extractor pulls something from the request; Poem ships common
  extractors in `poem::web`: `Path`, `Query<T>` (deserializes the
  query string into `T: Deserialize`), `Json<T>`, `Form<T>`, `Data<T>`,
  `RemoteAddr`, plus request parts directly (`Method`, `Uri`,
  `&RemoteAddr`). Custom extractors implement `FromRequest`.
  — https://docs.rs/poem/3.1.12/poem/ §Extractors;
  https://docs.rs/poem/3.1.12/poem/web/struct.Query.html
- Shared state: `Data<T>` extracts data stored in the request
  extensions; the value is attached with the `EndpointExt::data`
  combinator on the route — `Route::new().at("/", get(index)).data(10i32)`
  with a handler taking `Data<&i32>`. A missing value is a
  `GetDataError`. — https://docs.rs/poem/3.1.12/poem/web/struct.Data.html
- Extractor failure defaults to `400 Bad Request`; taking the
  extractor as `Result<Query<T>>` in the handler lets the handler map
  the failure itself (the docs map `ParseQueryError` to a 500 with the
  reason). — https://docs.rs/poem/3.1.12/poem/ §Extractors

## 5. Responses

- Any type implementing `IntoResponse` can be a handler return:
  `String` / `&str` (text body), `StatusCode` (empty body with that
  status), `()` (always `200 OK`), `Json<T>` (JSON body), `Response`
  itself, and `Result<T, E>` where `T: IntoResponse` — the `Err` arm
  becomes the error response. — https://docs.rs/poem/3.1.12/poem/
  §Responses

## 6. Error model

- Handlers return `poem::Result<T>` = `Result<T, poem::Error>`. Typed
  errors in `poem::error` (e.g. `NotFoundError`) convert into `Error`
  and carry their HTTP status (404 for `NotFoundError`).
  `EndpointExt::catch_error` installs a per-endpoint error handler
  that maps a specific error type to a custom response.
  — https://docs.rs/poem/3.1.12/poem/ §Handling errors; §Endpoint
- Estate mapping rule (this template): core-crate errors are a typed
  enum with no Poem dependency; the surface maps each variant to a
  status + JSON body at the handler boundary (validation → 400,
  missing → 404, capacity → 409 in the scaffold's store), keeping the
  framework's error type out of the core.

## 7. Middleware

- `EndpointExt::with(middleware)` wraps an endpoint (e.g. the bundled
  `middleware::Tracing`); custom middleware implements the
  `Middleware<E: Endpoint>` trait or a function via `around`.
  — https://docs.rs/poem/3.1.12/poem/ §Middleware

## 8. Crate features

All features are off by default except `server`. The ones this
template cares about: `server` (Server + listener APIs, default),
`test` ("Test utilities to test your endpoints"), `websocket`, `sse`,
`session` / `redis-session`, `cookie`, `csrf`, `multipart`,
`compression`, TLS via `rustls` / `native-tls` / `openssl-tls`.
— https://docs.rs/poem/3.1.12/poem/ §Crate features

## 9. The documented headless test route

`poem::test::TestClient` (feature `test`) drives an endpoint in
process — no listener, no port:

```rust
let resp = TestClient::new(app).get("/").send().await;
resp.assert_status_is_ok();
resp.assert_text("hello").await;
```

`TestRequestBuilder` adds `.query(...)`, headers, and `.json(...)`
bodies; `TestResponse` offers `assert_status`, `assert_status_is_ok`,
`assert_text`, and JSON body assertions.
— https://docs.rs/poem/3.1.12/poem/ §Endpoint (the TestClient example);
https://docs.rs/poem/latest/poem/test/struct.TestRequestBuilder.html
(feature note: "Available on crate feature `test` only", read on the
3.1.12 test module via the crate root §Crate features)

Estate rule: the surface crate enables `features = ["test"]` on its
Poem dependency and its route tests run under `#[tokio::test]` through
`TestClient` — the build gate never binds a port.

## 10. Core/surface split notes

- Framework-free (core crate): the domain model and its validation,
  the in-memory store and its bounds, the typed error enum, and the
  serializable DTOs (serde derives only — serde is not the framework).
  Nothing in the core names `poem`, `tokio`, or HTTP status codes.
- Surface-only (surface crate): `#[handler]` functions, `Route`
  assembly, extractors (`Path`, `Json`, `Data`), the core-error →
  status mapping, `Server`/`TcpListener` in `main`, and the
  `TestClient` route tests. Shared state crosses as
  `Data<&Arc<Mutex<Core>>>` attached by `.data(...)` (§4).
- Companion pins (crates.io API, read 2026-12-12): `tokio = "=1.54.2"`
  (`max_stable_version`, licence MIT), `serde = "=1.0.230"` with
  `derive` (docs.rs crate page title `serde 1.0.230`),
  `serde_json = "=1.0.157"` (docs.rs crate page title
  `serde_json 1.0.157`).

## 11. Digest-level pitfalls

- Forgetting `features = ["test"]` makes `poem::test` unresolvable —
  the feature is off by default (§8).
- Duplicate paths in one `Route` panic at assembly ("Panic when there
  are duplicates in the routing table") — route tables are built once,
  in one place. — https://docs.rs/poem/latest/poem/struct.Route.html
- `Data<T>` without a matching `.data(...)` is a runtime
  `GetDataError`, not a compile error — the surface test that boots
  the real route table is what catches it (§4, §9).
- Extractor failures are 400 by default; a handler that must
  distinguish "bad input" from "missing resource" maps core errors
  itself instead of relying on extractor defaults (§4, §6).
