# Warp 0.4.4 — docs digest

Version-pinned digest of the official Warp documentation, authored
2026-12-12 for the Rust framework templates programme (W1). Every claim
cites the official page it was digested from (URL + section). Sources are
official only: docs.rs/warp and the warp project repo
(https://github.com/seanmonstar/warp). Census of record:
`~/workspace/rust-framework-templates-20261212/CENSUS.md` row 7 — Warp,
crate `warp`, version **0.4.4** (`"max_stable_version": "0.4.4"`,
crates.io API, stable release dated 2026-11-13), licence `"MIT"`.

Companion crates cited from their own crates.io records (same method,
fetched 2026-12-12): tokio **1.54.2** (`"license": "MIT"`, stable dated
2026-12-11, repo https://github.com/tokio-rs/tokio); serde **1.0.230**
(`"license": "MIT OR Apache-2.0"`); serde_json **1.0.157**
(`"license": "MIT OR Apache-2.0"`).

## 1. Core concept — the `Filter` trait

- "warp is a super-easy, composable, web server framework for warp
  speeds." The main concept is the `Filter` trait, which composes to
  describe endpoints; built-in filters cover path routing and parameter
  extraction, header requirements/extraction, query-string
  deserialization, JSON and form bodies, multipart form data, static
  files/directories, websockets, and access logging.
  (https://docs.rs/warp/0.4.4/warp/ — crate documentation, opening
  sections "Filters".)
- Warp builds on hyper, so a service gets HTTP/1, HTTP/2, async
  execution, and hyper's tested HTTP implementation.
  (https://docs.rs/warp/0.4.4/warp/ — "Since it builds on top of
  hyper".)
- Composition: filters combine with `.and(...)` (both must match; the
  extracted values tuple together), `.or(...)` (fall through on
  rejection), `.map(...)` (transform the extraction), and
  `.and_then(...)` (fallible transform that may reject). The crate-doc
  example composes `warp::path("hello")`, `warp::path::param()`, and
  `warp::header("user-agent")` with `and`, then `map`s the extracted
  `(String, String)` into the response body; filters reject requests
  that do not meet their requirements.
  (https://docs.rs/warp/0.4.4/warp/ — "Filters" example.)

## 2. Idiomatic bootstrap

- The project README's example: add `tokio = { version = "1", features
  = ["full"] }` and `warp = { version = "0.4", features = ["server"] }`,
  then in `main.rs`: build a filter (e.g. `warp::path!("hello" /
  String).map(|name| format!("Hello, {}!", name))`) and run it with
  `warp::serve(hello).run(([127, 0, 0, 1], 3030)).await;` inside
  `#[tokio::main] async fn main()`.
  (https://github.com/seanmonstar/warp — README.md, "Example".)
- `warp::serve` creates a `Server` from a `Filter`; the `Server` type
  is the crate's "warp Server ready to filter requests", gated on the
  `server` feature. `warp::service` converts a `Filter` into a
  tower-style `Service` instead of serving it.
  (https://docs.rs/warp/0.4.4/warp/ — item list: `serve`, `Server`,
  `service`.)
- **Feature flags (0.4.4): there are 8, and 0 are enabled by default** —
  `default` itself enables nothing. The flags are: `server`, `test`,
  `websocket`, `multipart`, `compression`, `compression-brotli`,
  `compression-gzip`, `async-compression`. A surface that serves must
  enable `server`; a surface tested through `warp::test` must enable
  `test`. (https://docs.rs/crate/warp/0.4.4/features — feature list.)

## 3. Routing / handler model

- Routing is filter composition, not a route table: method filters
  (`warp::get()`, `warp::post()`, … — the `filters::method` group),
  path filters (`warp::path(...)`, `warp::path::param()`,
  `warp::path::end()`, the `warp::path!` macro — the `filters::path`
  group), header/query/cookie/body filters, combined with `and`/`or`.
  The built-in filter groups are: addr, any, body, compression, cookie,
  cors, ext, fs, header, host, log, method, multipart, path, query,
  reply, sse, trace, ws; `BoxedFilter` is the type-erased filter for
  storing a composed filter behind one type.
  (https://docs.rs/warp/0.4.4/warp/filters/ — module documentation,
  group list.)
- Handlers are the closures/functions given to `map` / `and_then`;
  their return value must implement `Reply` to become a response.
  `warp::reply` provides the reply constructors (the `filters::reply`
  group), including `reply::json` for JSON bodies and
  `reply::with_status` for an explicit status code.
  (https://docs.rs/warp/0.4.4/warp/ — item list: `reply`;
  https://docs.rs/warp/0.4.4/warp/reject/ — the rejection example uses
  `reply::with_status(..., StatusCode::NOT_FOUND)`.)
- Shared state reaches handlers by cloning a handle into the filter:
  the idiomatic pattern is a `with_store` filter built with
  `warp::any().map(move || store.clone())` composed via `and`, so each
  route extracts the same `Arc`-shared state. (Pattern as used across
  the project repo's examples —
  https://github.com/seanmonstar/warp/tree/master/examples.)

## 4. Error model — rejections

- A filter chain rejects a request when a requirement fails; warp
  accumulates the rejections of an `or` chain into the `Rejection`
  type. Built-in filters reject with typed causes (e.g.
  `MethodNotAllowed`, `MissingHeader`, `InvalidQuery`,
  `LengthRequired`, `PayloadTooLarge`, `UnsupportedMediaType`).
  (https://docs.rs/warp/0.4.4/warp/reject/ — module documentation,
  opening paragraphs and item list.)
- Custom causes: a type implementing the marker trait `reject::Reject`
  is wrapped with `warp::reject::custom(...)` inside an `and_then`
  handler; `warp::reject::not_found()` rejects with 404.
  (https://docs.rs/warp/0.4.4/warp/reject/ — "Example": `struct
  InvalidParameter; impl reject::Reject for InvalidParameter {}`.)
- Handling: `Filter::recover(handler)` maps a `Rejection` into a
  `Reply` — the documented handler checks `err.is_not_found()`, then
  `err.find::<InvalidParameter>()` for the custom cause, and falls back
  to a 500 `reply::with_status`. An unrecovered rejection is answered
  by warp's default rejection handling.
  (https://docs.rs/warp/0.4.4/warp/reject/ — "Example",
  `handle_rejection`.)

## 5. Headless testing — `warp::test`

- "Testing your web services easily is extremely important, and warp
  provides a `test` module to help send mocked requests through your
  service." The module is available **only on crate feature `test`**.
  (https://docs.rs/warp/0.4.4/warp/test/ — module documentation,
  availability note.)
- `warp::test::request()` starts a `RequestBuilder`; `.path(...)`,
  `.method(...)`, `.header(...)`, `.body(...)` / `.json(...)` shape the
  mocked request. Terminal operations: `.filter(&filter).await` returns
  the filter's extraction (for asserting handler logic), `.matches(&filter).await`
  reports whether the request matches without rejecting, and
  `.reply(&filter)` (blocking form shown in the docs for Reply filters)
  returns the full response, whose `.status()` and `.body()` are
  asserted directly — e.g. a GET against a POST-only filter replies
  405, a POST replies 200 with the exact body.
  (https://docs.rs/warp/0.4.4/warp/test/ — "Testing Filters" examples.)
- No server is started and no port is bound by the test route — this is
  the documented headless route the estate surface tests use.

## 6. Core/surface split notes

- Warp types (`Filter`, `Rejection`, `Reply`, hyper types) belong only
  in the surface crate: a domain core that returns its own typed errors
  and plain values stays testable without any HTTP machinery, and the
  surface maps core errors to rejections/status codes at the boundary.
  The split is enforced mechanically in the estate scaffold: the core
  crate's `Cargo.toml` dependency list names no warp/tokio/serde crate
  (grep gate).
- JSON at the boundary is surface work: the surface derives
  `serde::Serialize`/`Deserialize` on its wire DTOs and converts to/from
  core domain types; the core never sees a DTO.
- The runtime is surface work too: `#[tokio::main]` and
  `warp::serve(...).run(...)` live in the surface binary; the core is
  synchronous, bounded, in-memory domain logic.

## 7. Pitfalls (digest level)

- **No default features in 0.4.x**: depending on `warp = "0.4"` alone
  yields no `serve` and no `test` module — enable `server` (and `test`
  for the headless tests) explicitly.
  (https://docs.rs/crate/warp/0.4.4/features.)
- **Rejection is not an error return**: a handler that must fail a
  request rejects (`and_then` + `Err(reject::custom(...))`) or the
  route replies with an explicit status; `map` closures cannot reject.
  (https://docs.rs/warp/0.4.4/warp/reject/ — model above.)
- **`or` chains accumulate rejections**: the status warp answers for an
  unmatched request is chosen from the accumulated rejection list, so
  route order and a final `recover` handler decide the visible error
  shape — pin it with `warp::test` assertions.
  (https://docs.rs/warp/0.4.4/warp/reject/ — accumulation paragraph.)
