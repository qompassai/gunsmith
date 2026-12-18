# Rocket 0.5.4 — docs digest (official sources only)

Version-pinned digest for Rocket **0.5.4** (CENSUS.md row 4:
`"max_stable_version": "0.5.4"`, licence `"MIT OR Apache-2.0"`,
crates.io API). Every claim cites the official page it was digested
from (URL + section). Sources: https://rocket.rs (the guide) and
https://docs.rs/rocket/0.5.4/rocket/ (the API docs). No framework code
is copied; snippets are short idiomatic forms written from the docs.

## 1. Core types, traits, and entry points

- The application type is `Rocket<P: Phase>` with phases `Build`,
  `Ignite`, `Orbit`; `rocket::build()` creates a `Rocket<Build>` with
  the default config provider and `rocket::custom(provider)` one with
  a custom provider. — https://docs.rs/rocket/0.5.4/rocket/ (§Usage,
  structs `Rocket`, `Build`, `Ignite`, `Orbit`, fns `build`, `custom`)
- `#[launch]` generates a `main` that launches the returned
  `Rocket<Build>`; `rocket::execute(future)` runs a future on a new
  tokio-based Rocket runtime. Rocket re-exports `tokio`, `futures`,
  `figment`, and `time`. — docs.rs/rocket/0.5.4 (§Usage, §Features,
  attribute `launch`, fn `execute`)
- Route handler attributes: `#[get]`, `#[put]`, `#[post]`,
  `#[delete]`, `#[head]`, `#[patch]`, `#[options]`, and the generic
  `#[route]`; `routes![]` collects handlers into `Vec<Route>` and
  `catchers![]` collects error catchers. — docs.rs/rocket/0.5.4
  (macros `routes`, `catchers`; attributes list)
- Key traits: `Responder` (handler return types), `FromRequest`
  (request guards), `FromParam` / `FromSegments` (dynamic path
  parameters), `FromForm` (form parsing), `Fairing` (launch / request /
  response callbacks), `Sentinel` (launch-time defence against an
  invalid `Rocket`). — docs.rs/rocket/0.5.4 (module list: `request`,
  `response`, `route`, `form`, `fairing`, trait `Sentinel`)
- Core value types: `Request`, `Response`, `Route`, `Catcher`,
  `Config`, `Data`, `Error` (launch errors), `State` (the managed-state
  request guard), `Shutdown`. — docs.rs/rocket/0.5.4 (structs list)
- Modules of record: `http` (HTTP types incl. `Status`,
  `ContentType`), `config` (Figment-built configuration), `data`,
  `error`, `fairing`, `form`, `fs` (`FileServer`, `NamedFile`),
  `local` (testing), `outcome`, `request`, `response` (incl. `status`
  and `content` wrapping responders, `stream`), `route`, `serde`,
  `shield` (security headers). — docs.rs/rocket/0.5.4 (module list)
- Features are opt-in except `http2` (default): `secrets`, `tls`,
  `mtls`, `json`, `msgpack`, `uuid`. — docs.rs/rocket/0.5.4 (§Features)

## 2. Idiomatic bootstrap

- Depend on `rocket = "0.5.4"`; create a route with a method attribute
  and mount it: `rocket::build().mount("/", routes![index])` inside a
  `#[launch] fn rocket() -> _`. — https://rocket.rs/guide/v0.5/getting-started/
  (§Hello, world!) and docs.rs/rocket/0.5.4 (§Usage)
- Configuration is Figment-based: `Rocket.toml` and/or `ROCKET_{PARAM}`
  environment variables by default; default listen is 127.0.0.1:8000.
  — docs.rs/rocket/0.5.4 (§Configuration);
  https://rocket.rs/guide/v0.5/getting-started/ (launch banner)

## 3. Routing / handler model

- A route attribute + the handler's signature together declare what a
  request must satisfy: method, static/dynamic path segments (typed via
  `FromParam`), query, body data, format, and arbitrary guard policies.
  — https://rocket.rs/guide/v0.5/requests/ (§intro, §Methods, §Dynamic Paths)
- On a guard/parameter mismatch Rocket *forwards* to the next matching
  route in increasing rank order (default ranks prefer static over
  dynamic segments); `Option`/`Result` parameters catch a forward
  instead of propagating it. — guide/requests (§Forwarding, §Default Ranking)
- Request guards are handler arguments not named in the path; they
  implement `FromRequest`, run left-to-right, and short-circuit on
  failure. — guide/requests (§Request Guards)
- Managed state: call `.manage(value)` (one value per type; the value
  must be `Send + Sync`) and retrieve it in handlers with the
  `&State<T>` guard; requesting unmanaged state is caught by sentinels
  at launch. — https://rocket.rs/guide/v0.5/state/ (§Managed State,
  §Adding State, §Retrieving State)

## 4. Error model

- Any type implementing `Responder` can be a handler return type,
  including `Option<T>` (`None` → 404) and `Result<T, E>`; the
  `response::status` wrappers (e.g. `Accepted`, `Custom`, `NotFound`)
  override the status of a wrapped responder. — https://rocket.rs/guide/v0.5/responses/
  (§Responder, §Wrapping, §Option, §Result)
- A responder may fail with a status code; Rocket then invokes the
  error catcher registered for that status (`#[catch]`), or a default
  catcher for standard codes. Returning a bare `Status` in
  [400, 599] forwards to that status's catcher. — guide/responses
  (§Errors, §Status)
- Launch-time failures are `rocket::Error`; invalid applications are
  refused at launch (sentinels), e.g. colliding routes or unmanaged
  `State`. — docs.rs/rocket/0.5.4 (struct `Error`, trait `Sentinel`);
  guide/state (§Retrieving State)

## 5. Documented headless test route

- Tests dispatch requests against a local `Rocket` with no socket:
  build the instance, construct `rocket::local::blocking::Client`
  via `Client::tracked(rocket)`, build requests with `client.get(uri!(...))`,
  and `.dispatch()` them; the returned `LocalResponse` exposes
  `status()`, `content_type()`, `headers()`, `into_string()`,
  `into_bytes()`, `into_json()`. The guide recommends the blocking
  client unless concurrent dispatch is required (then
  `local::asynchronous`). Separating instance *creation* from
  *launch* is what makes this testable. — https://rocket.rs/guide/v0.5/testing/
  (§Local Dispatching, §Validating Responses, §Asynchronous Testing);
  docs.rs/rocket/0.5.4 (§Testing, module `local`)

## 6. Core/surface split notes

- Rocket's own design is self-contained handlers with zero global
  state — handlers are regular functions with regular arguments —
  which is what makes the estate split natural: domain rules live in a
  framework-free core crate, and the surface crate owns only the
  `Rocket` builder, `.manage(...)` of the core service (wrapped for
  `Send + Sync`, e.g. in a `Mutex`), route attributes, guards
  (`&State<T>`), and responder mapping (core errors → `Status` /
  `Option`). — https://rocket.rs/guide/v0.5/introduction/ (§Foreword,
  "self-contained"); guide/state (§Managed State — state must be
  thread-safe, checked at compile time)
- Nothing in the core crate needs Rocket: validation outcomes are
  plain typed errors; the surface translates them to statuses
  (invalid input → 400-class via a status responder, missing resource
  → `Option`'s 404). — guide/responses (§Option, §Errors)

## 7. Pitfalls (digest level)

- Route collisions abort launch unless `rank` disambiguates. —
  guide/requests (§Forwarding)
- A `&State<T>` for an unmanaged `T` refuses launch / 500s the route;
  manage exactly the type the handlers name. — guide/state
  (§Retrieving State)
- The blocking local client cannot dispatch concurrent requests;
  concurrent-progress tests need the asynchronous client. —
  guide/testing (§Asynchronous Testing)
- Features are off by default (except `http2`): returning JSON needs
  the `json` feature. — docs.rs/rocket/0.5.4 (§Features)
