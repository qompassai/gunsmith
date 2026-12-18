# Yew 0.23.0 — docs digest

Version-pinned digest of the official Yew documentation, authored
2026-12-12 for the Rust framework templates programme (W2 Yew lane).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 11 — crate `yew`, `"max_stable_version": "0.23.0"`,
`"license": "MIT OR Apache-2.0"` (crates.io API, quoted). Every claim
below cites the official page it was digested from (URL + section).
Sources are official only: https://yew.rs and https://docs.rs/yew/0.23.0.

## 1. What Yew is

- "Yew is a modern Rust framework for creating multi-threaded front-end
  web apps using WebAssembly" — docs.rs/yew/0.23.0 crate root,
  "Yew Framework - API Documentation".
- It "features a macro for declaring interactive HTML with Rust
  expressions" (the `html!` macro), "achieves high performance by
  minimizing DOM API calls for each page render", and "supports
  JavaScript interoperability" — same source, crate-root bullet list.
- Client-side rendering targets `wasm32-unknown-unknown` — same source,
  "Supported Targets (Client-Side Rendering)".

## 2. Core types, traits and entry points

- `Component` — the struct-component trait: associated `Message` and
  `Properties`, `create(ctx)`, `update(&mut self, ctx, msg) -> bool`,
  `view(&self, ctx) -> Html`; the crate-root example implements it for
  an `App` struct and starts it with
  `yew::Renderer::<App>::new().render()` in `main` — docs.rs/yew/0.23.0
  crate root, "Example".
- `Html` — the virtual-DOM node type returned by `view` and by function
  components — docs.rs/yew/0.23.0, module list (`html`, `virtual_dom`).
- `Properties` — the props trait; props structs derive `Properties`
  (with `PartialEq` so unchanged props skip re-render) —
  docs.rs/yew/0.23.0, `html` module / props macro entry.
- `Callback` — the cloneable handle used for event handlers, e.g.
  `ctx.link().callback(|_| Msg::AddOne)` in the crate-root example —
  docs.rs/yew/0.23.0 crate root, "Example"; module `callback`.
- `Context` / `Context<Self>` — the component context passed to
  `create`/`update`/`view`, carrying the scope link — same example.
- Entry points: `Renderer` (client-side rendering, feature `csr`),
  `ServerRenderer` (server-side rendering, feature `ssr`),
  `LocalServerRenderer` (SSR on the current thread, feature `ssr`) —
  docs.rs/yew/0.23.0 crate root, struct list with feature annotations.
- `set_custom_panic_hook` — feature `csr`; "unless a panic hook is set
  through this function, Yew will overwrite any existing panic hook
  when an application is rendered with Renderer" — docs.rs/yew/0.23.0
  crate root, function list.

## 3. Idiomatic bootstrap / app shape

- Getting started: install Rust, add the `wasm32-unknown-unknown`
  target (`rustup target add wasm32-unknown-unknown`), and use Trunk
  ("a Wasm web application bundler for Rust") as the recommended
  packaging tool — https://yew.rs/docs/getting-started/introduction,
  sections "Install Rust" / "Install WebAssembly target" /
  "Install Trunk".
- MSRV: "The minimum supported Rust version (MSRV) for Yew is 1.84.0"
  — same page, "Install Rust" note. (The estate scaffold pins the
  estate nightly, which satisfies this.)
- CSR bootstrap: `fn main() { yew::Renderer::<App>::new().render(); }`
  — docs.rs/yew/0.23.0 crate root, "Example".
- SSR bootstrap: create `ServerRenderer::<App>::new()` and call
  `renderer.render().await` to render `<App />` into a `String` —
  https://yew.rs/docs/0.21/advanced-topics/server-side-rendering,
  "How it Works". (The SSR guide is versioned 0.21 on yew.rs; the
  0.23.0 API surface it names — `ServerRenderer`, `render().await` —
  is confirmed against docs.rs/yew/0.23.0, §2 above.)

## 4. Component / render model

- Function components are the simplified, recommended form: "Function
  components are a simplified version of normal components. They
  consist of a single function annotated with the attribute
  `#[component]` that receives props and determines what should be
  rendered by returning `Html`" — docs.rs/yew/0.23.0, module
  `functional`. (In 0.23 the attribute is `#[component]`;
  `#[function_component]` is the older name.)
- Hooks live in the same module: `use_state` ("used to manage state in
  a function component"), `use_state_eq`, `use_effect`, `use_reducer`,
  `use_context`, `use_ref`, `use_memo`-family, and the `#[hook]`
  attribute for user-defined hooks — docs.rs/yew/0.23.0, module
  `functional`, function/attribute list.
- The `html!` macro "implements JSX-like templates"; `html_nested!`
  preserves the component type instead of wrapping in `Html`; the
  `classes!` macro builds `Classes`; `props!` builds `Properties`
  outside `html!` — docs.rs/yew/0.23.0 crate root, macro list.
- Rendering is virtual-DOM based: module `virtual_dom` is "Yew's
  implementation of a reactive virtual DOM" — docs.rs/yew/0.23.0
  crate root, module list.
- SSR lifecycle: "The recommended way of working with server-side
  rendering is function components. All hooks other than `use_effect`
  (and `use_effect_with`) will function normally until a component
  successfully renders into `Html` for the first time", and "Web APIs
  such as `web_sys` are not available when your component is rendering
  on the server side" — https://yew.rs/docs/0.21/advanced-topics/
  server-side-rendering, "Component Lifecycle".
- Suspense during SSR: "When the application is rendered on the server
  side, Yew waits until a component is no longer suspended before
  serializing it into the string buffer" — same page, "Data Fetching
  during Server-side Rendering".

## 5. Error model

- Yew has no framework-wide `Result` error type for rendering:
  component logic returns `bool` from `update` (whether to re-render),
  and failures in user code surface as panics (hence the documented
  panic-hook behaviour, §2) or as the application's own typed errors in
  its domain layer — docs.rs/yew/0.23.0 crate root (the `Component`
  example's signatures; `set_custom_panic_hook` note). Estate
  consequence: all fallible domain work lives in the framework-free
  core crate behind a typed error; the surface only renders state.

## 6. Documented headless test route (SSR)

- "Server-Side Rendering should work on all targets when feature `ssr`
  is enabled" — docs.rs/yew/0.23.0 crate root, "Note". SSR therefore
  runs natively (no browser, no wasm target) and is the documented
  headless route the estate scaffold's tests use.
- `ServerRenderer::<App>::new()` + `render().await -> String` —
  yew.rs SSR guide, "How it Works" (§3). The test asserts on the
  rendered `String`.
- `LocalServerRenderer` "renders on the current thread" and "does not
  spawn its own runtime"; it can only be used with the
  wasm-bindgen-futures runtime backend, within a Yew `Runtime`, or
  within a tokio `LocalSet` — docs.rs/yew/0.23.0,
  `struct.LocalServerRenderer.html`, "Note". The scaffold uses the
  plain `ServerRenderer` (which manages its own runtime) inside a
  tokio test, avoiding the LocalSet constraint.
- Hydration: `ServerRenderer` prints hydratable HTML by default;
  `Renderer::hydrate` reconciles the client VDOM with it, and
  hydration only succeeds if the client's initial VDOM exactly matches
  the SSR output — yew.rs SSR guide, "SSR Hydration".

## 7. Feature graph (Amendment A2.5 record)

Read from the crates.io API version object for yew 0.23.0
(`features` field, fetched 2026-12-12 by the census method):

| Feature | Pulls in | Gates |
|---|---|---|
| (default) | — | the core virtual DOM, `html!`, components, hooks — no renderer |
| `csr` | — | `Renderer`, `AppHandle`, `set_custom_panic_hook` (client-side rendering) |
| `ssr` | `dep:html-escape`, `dep:base64ct`, `dep:bincode` | `ServerRenderer`, `LocalServerRenderer` |
| `hydration` | `csr`, `dep:bincode` | hydration support on the client |
| `serde` | `implicit-clone/serde` | serde support for implicit-clone values |
| `not_browser_env` | — | non-browser environment adjustments |
| `test` | — | the internal `tests` module (`csr` + `test`) |

Feature-gated API surface the scaffold's choice is made against:
`Renderer` is `csr`-only, both server renderers are `ssr`-only, and
with no features enabled there is no renderer at all. The scaffold's
surface enables exactly `features = ["ssr"]`: the estate gate renders
headlessly on the server, and a browser entry point is added by the
instantiating project (which then enables `csr`, or `hydration` when
it also serves SSR HTML).

## 8. Core / surface split notes

- Surface-only (crate `yew-web-app-surface`): the `#[component]`
  function components, `html!` views, `Properties` props, and the
  `ServerRenderer` rendering entry. Anything touching `web_sys` is
  surface-only and must stay out of SSR-rendered code paths (§4).
- Core-only (crate `yew-web-app-core`, framework-free): the validated
  in-memory item store and its typed error. The core never depends on
  `yew`; the surface maps core items into `Html`.
- Companion of record: tokio 1.54.2 (MIT; crates.io API
  `max_stable_version` re-derived 2026-12-12 by the census method) —
  used only as the surface's test/dev runtime for the async SSR
  render call, not as an application dependency of the core.
