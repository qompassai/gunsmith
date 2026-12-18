# Docs digest — Leptos 0.8.23 (official sources only)

Digested 2026-12-12 by the W2 Leptos lane of the Rust framework templates
programme. Every claim cites the official page it was digested from
(URL + section). Sources: the leptos API documentation on docs.rs at
the census version (0.8.23), the framework's official site
(https://leptos.dev/), and the crates.io API record for the crate
(the census method) for the feature graph and companion versions.
No secondary source is used for any claim.

## 1. What Leptos is

- "Leptos is a full-stack framework for building web applications in
  Rust." One codebase serves three shapes: single-page apps rendered
  entirely in the browser (CSR), multi-page apps rendered on the
  server (SSR over `<a>` / `<form>`), and progressively-enhanced
  apps rendered on the server and hydrated on the client — "you can
  do all three of these using the same Leptos code."
  (https://docs.rs/leptos/0.8.23/leptos/ — "About Leptos")
- The official site describes Leptos as "a cutting-edge Rust web
  framework designed for building fast, reliable, web applications."
  (https://leptos.dev/ — homepage meta description)

## 2. Core types, traits, and entry points

- `leptos::prelude::*` — "Exports all the core types of the library";
  the documented examples import it wholesale.
  (https://docs.rs/leptos/0.8.23/leptos/ — module list, `prelude`)
- Reactivity (the `reactive_graph` implementation, re-exported as
  `leptos::reactive`): signals — `signal()` returning
  `(ReadSignal, WriteSignal)`, plus `RwSignal`; computations —
  `Memo`; async interop — `Resource` (loading data from async code)
  and `Action` (mutations / imperative async); reactions —
  `Effect` and `RenderEffect`. Signal access is `.get()` / `.set()`
  / `.write()` (function-call syntax is a `nightly`-feature extra).
  (https://docs.rs/leptos/0.8.23/leptos/ — "Quick Links: Reactivity";
  "A Simple Counter")
- Templating/views: the `view!` macro (RSX — "like JSX, but Rust")
  and the `IntoView` trait ("implemented for types that can be
  rendered"); `#[component]` "annotates a function so that it can
  be used with your template as a Leptos `<Component/>`";
  `#[island]` is the same API for islands mode.
  (https://docs.rs/leptos/0.8.23/leptos/ — "Quick Links:
  Templating/Views"; macro list `view`, `component`, `island`)
- Control flow: components `<Show>`, `<For>`, `<Await>` in the
  `control_flow` module; `<For/>` is the keyed list component used
  for "efficient keyed list updates".
  (https://docs.rs/leptos/0.8.23/leptos/ — module list,
  `control_flow`; "Learning by Example: counters")
- Context: `context` module — "Provide and access data along the
  reactive graph, sharing data without directly passing arguments."
  (https://docs.rs/leptos/0.8.23/leptos/ — module list, `context`)
- Mounting: `leptos::mount::mount_to_body` mounts a CSR app to the
  DOM; the `mount` module covers mounting and hydrating from
  server-rendered HTML.
  (https://docs.rs/leptos/0.8.23/leptos/ — "A Simple Counter" Trunk
  example; module list, `mount`)
- Server functions: the `#[server]` macro "declares that a function
  is a server function" whose body "will only run on the server,
  i.e., when the `ssr` feature on this crate is enabled";
  `ServerAction` is the action form.
  (https://docs.rs/leptos/0.8.23/leptos/ — "Quick Links: Server
  Functions"; macro list, `server`)
- Routing lives in the companion crate `leptos_router` ("Routing:
  the `leptos_router` crate"); head management in `leptos_meta`.
  (https://docs.rs/leptos/0.8.23/leptos/ — "Quick Links: Routing")
- Module map of record: `attr`, `callback`, `children`, `config`,
  `context`, `control_flow`, `either`, `error`, `form`, `html`,
  `hydration`, `leptos_dom`, `logging`, `math`, `mount`, `nonce`,
  `oco`, `portal`, `prelude`, `reactive`, `server`, `server_fn`,
  `subsecond`, `suspense`, `svg`, `tachys`, `task`, `text_prop`.
  (https://docs.rs/leptos/0.8.23/leptos/ — module list)

## 3. Idiomatic bootstrap / app shape

- A component is a `#[component]` function returning
  `impl IntoView`, building its view with `view! { ... }`; state is
  created inside the component with `signal(initial_value)`, and
  the `(value, set_value)` pair is `Copy`, so handlers are plain
  closures (`move |_| set_value.set(0)`,
  `*set_value.write() -= 1`).
  (https://docs.rs/leptos/0.8.23/leptos/ — "A Simple Counter")
- CSR bootstrap: `mount_to_body(|| view! { <SimpleCounter
  initial_value=3 /> })` from `fn main()`, run with Trunk (or a
  wasm-bindgen setup).
  (https://docs.rs/leptos/0.8.23/leptos/ — "A Simple Counter",
  Trunk paragraph)
- Full-stack shape: the same app code is imported by both sides —
  "The server renders the app directly to an HTML string, and the
  client hydrates that HTML to make it interactive" (the `todomvc`
  isomorphic example); server integrations (the `hackernews_axum`
  example) add SSR + hydration + routing against a real server.
  (https://docs.rs/leptos/0.8.23/leptos/ — "Learning by Example:
  todomvc, hackernews_axum")

## 4. Component / render model

- Rendering is fine-grained and reactive: signals are the state
  primitive, `Memo`s are derived computations, and `Effect` /
  `RenderEffect` are the reactions that re-run when their tracked
  signals change — the view tree updates at signal granularity,
  not by re-rendering whole components.
  (https://docs.rs/leptos/0.8.23/leptos/ — "Quick Links:
  Reactivity")
- Views are typed values: anything implementing `IntoView` can be
  returned from a component or interpolated into `view!`; the
  underlying renderer is `tachys` (the `tachys` module: "Allows
  rendering user interfaces based on a statically-typed view
  tree").
  (https://docs.rs/leptos/0.8.23/leptos/ — module list, `tachys`;
  macro list, `view`)
- Parent/child communication is by props (including closures),
  by context, and by the `<For/>` keyed-list pattern (the
  `parent_child` and `counters` examples are the documented
  catalogue of the four routes).
  (https://docs.rs/leptos/0.8.23/leptos/ — "Learning by Example:
  parent_child, counters")

## 5. Error model

- Errors are ordinary `Result` values in components: the
  `error_boundary` example "shows how to use `Result` types to
  handle errors", and the `error` module carries "Tools for
  handling errors" (the `<ErrorBoundary>` component renders a
  fallback for a `Result`-returning child view).
  (https://docs.rs/leptos/0.8.23/leptos/ — "Learning by Example:
  error_boundary"; module list, `error`)
- Server-function errors travel the same `Result` channel: a
  `#[server]` function's `Result<T, ServerFnError>` is the
  documented shape for a fallible server call, surfaced to the
  client as an error value the component handles (typically via a
  `Resource` / `Action` result or an `<ErrorBoundary>`).
  (https://docs.rs/leptos/0.8.23/leptos/ — "Quick Links: Server
  Functions"; module list, `server_fn`)
- Estate reading (the template's discipline, not a docs claim):
  domain errors stay typed in the framework-free core crate; the
  surface decides presentation (fallback view vs. error text) in
  the component tree — there is no framework exception channel to
  catch.

## 6. Documented headless test route (SSR)

- With the `ssr` feature, a view renders to an HTML string on the
  server: SSR is documented as "Generate an HTML string (typically
  on the server)" (feature list, §7). The rendering trait is
  tachys's `RenderHtml` (`leptos::tachys::view::RenderHtml`):
  `view! { <App/> }.to_html()` produces the HTML string, inside a
  reactive owner (`Owner::new().with(...)`) so signals created by
  the components have a live runtime. This is the route the
  template's surface tests use: render the real component tree
  in-process and assert on the HTML — no browser, no server, no
  port. (https://docs.rs/leptos/0.8.23/leptos/ — "Feature Flags:
  ssr"; module list, `tachys`)
- There is no `leptos::ssr::render_to_string` in 0.8 — that was the
  pre-0.7 API; 0.8 renders through `RenderHtml::to_html` /
  `to_html_async` on the view value itself. (docs.rs/leptos
  0.8.23 module list — no `ssr` module exists; `tachys` carries the
  rendering traits.)

## 7. Feature graph (Amendment A2.5 record)

From the crates.io API record for `leptos` 0.8.23 (`features`
object of the version record, fetched 2026-12-12 by the census
method). The crate has **no `default` feature set** in the record —
a rendering mode must be chosen explicitly:

- **Mode features (exactly one per build target):** `csr`
  (client-side rendering: generate DOM nodes in the browser),
  `ssr` (server-side rendering: generate an HTML string),
  `hydrate` (add interactivity to an SSRed app). "You must enable
  one of `csr`, `hydrate`, or `ssr`… You should only enable one of
  these per build target, i.e., you should not have both `hydrate`
  and `ssr` enabled for your server binary, only `ssr`."
  (https://docs.rs/leptos/0.8.23/leptos/ — "Feature Flags",
  Important Note)
- `islands` — components are not interactive on the client unless
  they use `#[island]`; pulls `leptos_macro/islands`.
- `nightly` — function-call signal syntax + experimental
  optimizations (leptos_macro/reactive_graph/tachys nightly).
- `nonce` — CSP nonces; `rkyv` — rkyv serialization of resources
  in SSR/hydrate; `tracing`, `trace-component-props` — tracing
  integration; `delegation` — event delegation via tachys;
  `rustls` / `default-tls` — TLS choice for server functions;
  server-function encodings: `cbor`, `msgpack`, `postcard`,
  `bitcode`, `serde-lite`, `multipart`; `spin` — Spin runtime
  macro; `subsecond` — hot-patching support.
  (https://docs.rs/leptos/0.8.23/leptos/ — "Feature Flags";
  crates.io API `features` object for 0.8.23)
- **Scaffold's chosen set:** `features = ["ssr"]` in the surface
  crate only — the minimal set that exercises the documented
  headless test route (§6) with no browser target, no server
  integration, and no encoding/TLS extras. A CSR or hydrated app
  derived from the template flips the mode feature per target
  (never two modes in one target) and records the change as a pin
  event.

## 8. Core/surface split notes

- Framework-free core: the domain (types, validation, typed
  errors, the store) names no Leptos type — Leptos's reactivity is
  a *view-layer* state system (signals live in components), so
  domain state does not need signals to be renderable: the
  surface reads core values and interpolates them into `view!`.
- Surface-only: `#[component]` functions, `view!`, signals,
  `Resource`/`Action`, context provision, `leptos_router` /
  `leptos_meta` use, the mode feature (`ssr` here), and the
  `RenderHtml::to_html` rendering entry point.
- Why the split holds for Leptos specifically: the same component
  tree compiles for `csr`, `ssr`, and `hydrate` targets (§1) —
  keeping the domain out of the framework means a mode flip or a
  Leptos upgrade touches one crate.

## 9. Companion versions of record

Fetched 2026-12-12 by the census method (crates.io API
`max_stable_version`): `leptos_meta` **0.8.7**, `leptos_router`
**0.8.17** — both in the 0.8 line that matches `leptos` 0.8.23.
The scaffold itself needs no companion: SSR rendering of a
component tree is in `leptos` + `tachys` (re-exported) alone.

## 10. Digest-level pitfalls

- **Two mode features in one target** — `ssr` + `hydrate` on the
  server binary is the documented anti-pattern (§7 Important
  Note); the compiler errors are confusing because both modes
  generate the same items differently.
- **Pre-0.7 SSR API** — `leptos::ssr::render_to_string` does not
  exist in 0.8 (§6); code copied from old examples fails at the
  import. The 0.8 route is `RenderHtml::to_html`.
- **Rendering without an owner** — signals need a reactive owner;
  rendering a component tree outside `Owner::new().with(...)`
  (or a server integration that installs one) panics or drops
  reactivity.
- **`nightly` syntax on stable mental models** — `value()` call
  syntax for signals is `nightly`-only; the portable form is
  `.get()` / `.set()` / `.write()` (§2).
