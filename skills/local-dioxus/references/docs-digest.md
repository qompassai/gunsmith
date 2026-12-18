# Dioxus 0.7.10 — docs digest (version-pinned)

Digest of the official Dioxus documentation at the census version of
record, **dioxus 0.7.10** (CENSUS.md row 10:
`~/workspace/rust-framework-templates-20261212/CENSUS.md`; crates.io API
`"max_stable_version": "0.7.10"`, licence `"MIT OR Apache-2.0"`).
Every claim below cites the official page it was digested from (URL +
section). Sources are official only: docs.rs crate pages for `dioxus`
and `dioxus-ssr` at 0.7.10, and the Dioxus book at
https://dioxuslabs.com/learn/0.7/. Digested 2026-12-12. No framework
code is copied; snippets are short idiomatic forms written from the
docs.

## 1. What Dioxus is

- Dioxus is a framework for building cross-platform apps (web,
  desktop, mobile, server) with one Rust codebase; apps are declared
  with HTML/CSS markup in the `rsx!` macro and reactivity is
  signals-based, inspired by React and SolidJS.
  (https://dioxuslabs.com/learn/0.7/ — "What is Dioxus?" and "Syntax
  and Ecosystem".)
- The crate root summary: "Build for web, desktop, and mobile, and
  more with a single codebase. Zero-config setup, integrated
  hot-reloading, and signals-based state management."
  (https://docs.rs/dioxus/0.7.10/dioxus/ — crate description.)

## 2. Core types, traits, and entry points

- `dioxus::launch(app)` — "Launch your Dioxus application with the
  given root component, context and config. The platform will be
  determined from cargo features." `LaunchBuilder` is the builder
  form for a fullstack app.
  (https://docs.rs/dioxus/0.7.10/dioxus/ — items `launch`,
  `LaunchBuilder`.)
- `dioxus::prelude::*` is the import of record: it carries `Element`,
  `VirtualDom`, the `rsx!` macro, `#[component]`, and the hooks
  (`use_signal`, …). The crate also re-exports its subcrates:
  `dioxus_core` (as `core`), `dioxus_hooks`, `dioxus_signals`,
  `dioxus_html`, `dioxus_router` (feature `router`), `dioxus_ssr`
  (as `ssr`), `dioxus_web`, `dioxus_server`, `dioxus_fullstack`,
  `dioxus_liveview`, `dioxus_document`, `dioxus_history`.
  (https://docs.rs/dioxus/0.7.10/dioxus/ — re-export list.)
- `VirtualDom` (dioxus-core) — "A virtual node system that progresses
  user events and diffs UI trees." Construct with
  `VirtualDom::new(app)` or `VirtualDom::new_with_props(app, props)`;
  build the first tree with `rebuild_in_place()` /
  `rebuild_to_vec()`; drive later work with `render_immediate()` /
  `render_with_deadline(...)`.
  (https://docs.rs/dioxus/0.7.10/dioxus/ — `VirtualDom` via the
  dioxus-core prelude; guide text on the VirtualDom docs page.)
- `Element` — the return type of every component: a component is a
  Rust function taking its `Properties` (or nothing) and returning an
  `Element`, usually built with `rsx!`.
  (https://dioxuslabs.com/learn/0.7/ — "Syntax and Ecosystem".)
- `CapturedError` — "An `anyhow::Error` wrapped in an `Arc` so it can
  be cheaply cloned and passed around"; `dioxus::Result` is a result
  type with `CapturedError` as its default error, and `dioxus::Ok(v)`
  is `Ok::<_, CapturedError>(v)`.
  (https://docs.rs/dioxus/0.7.10/dioxus/ — items `CapturedError`,
  `Result`, `Ok`.)

## 3. Idiomatic bootstrap / app shape

The minimal correct app (crate-root example, docs.rs dioxus 0.7.10):

```rust
use dioxus::prelude::*;

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    let mut count = use_signal(|| 0);
    rsx! {
        h1 { "High-Five counter: {count}" }
        button { onclick: move |_| count += 1, "Up high!" }
    }
}
```

- The book's shape is the same: a root component (`pub fn App() ->
  Element`) holding signal state and returning `rsx!`.
  (https://dioxuslabs.com/learn/0.7/ — Introduction.)
- The CLI route of record for real apps is the Dioxus CLI (`dx new`,
  `dx serve --web|--desktop|…`, `dx bundle`); the template scaffold
  deliberately does not depend on the CLI — it is a library + SSR
  binary shape that builds with plain cargo.
  (https://docs.rs/dioxus/0.7.10/dioxus/ — "Quick start".)

## 4. Component / render model

- Components are functions: `fn Component(name: String) -> Element`
  under `#[component]` for prop-taking components; hooks
  (`use_signal(|| 0)`) define reactive state inside the component
  body; markup is declared only with `rsx! {}` — "We only support
  markup declared with the `rsx! {}` macro".
  (https://dioxuslabs.com/learn/0.7/ — "Syntax and Ecosystem".)
- Rendering is VirtualDom diffing: the VirtualDom progresses events
  and diffs UI trees, producing mutations a renderer applies; the
  same VirtualDom can be rendered by the web (web-sys), desktop
  (webview), liveview, server, or SSR renderers.
  (https://docs.rs/dioxus/0.7.10/dioxus/ — VirtualDom guide;
  "Experimental Native Renderer" section of the crate root.)
- Signals are the state primitive of record: `use_signal` creates a
  reactive cell read by interpolation in `rsx!` (`{count}`) and
  written through the signal handle in event closures.
  (https://docs.rs/dioxus/0.7.10/dioxus/ — crate-root example.)

## 5. Error model

- Framework-level fallible APIs surface `dioxus::Result<T>` with
  `CapturedError` (an `Arc`-wrapped `anyhow::Error`) as the error —
  errors are values to propagate with `?`, not panics.
  (https://docs.rs/dioxus/0.7.10/dioxus/ — `Result`, `CapturedError`.)
- Domain errors are the application's own: the estate shape keeps
  them as a typed enum in the framework-free core crate (see §8);
  Dioxus imposes no error type on component rendering — a component
  returns `Element`, and fallible data work happens before or beside
  the render, with failures mapped to rendered output by the surface.

## 6. Documented headless test route — SSR (dioxus-ssr)

The documented headless route is server-side rendering with the
companion crate `dioxus-ssr` (version 0.7.10, the dioxus project's own
crate; https://docs.rs/dioxus-ssr/0.7.10/dioxus_ssr/):

```rust
fn app() -> Element {
    rsx! { div { "hello world!" } }
}

let mut vdom = VirtualDom::new(app);
vdom.rebuild_in_place();
let text = dioxus_ssr::render(&vdom);
assert_eq!(text, "<div>hello world!</div>");
```

- `dioxus_ssr::render(&vdom)` renders an existing VirtualDom to a
  string; `dioxus_ssr::render_element(rsx! { … })` renders an `rsx!`
  call directly; `dioxus_ssr::Renderer` (with `pre_render = true`)
  is the configurable form used for hydration-ready pre-rendering.
  (https://docs.rs/dioxus-ssr/0.7.10/dioxus_ssr/ — crate root:
  Overview, Basic Usage, Rendering a VirtualDom, Usage in
  pre-rendering.)
- Hydration contract: "both the client and server must generate the
  *exact* same VirtualDOMs" — SSR output must be deterministic.
  (https://docs.rs/dioxus-ssr/0.7.10/dioxus_ssr/ — "Usage in
  pre-rendering".)
- The VirtualDom is not `Send`: it "must remain on the thread it
  started", so SSR renders happen on one thread and the rendered
  `String` — never the VirtualDom — crosses thread boundaries.
  (https://dioxuslabs.com/learn/0.6/guides/ssr — "Multithreaded
  Support"; the 0.6 guide is the SSR guide of record the 0.7 book
  links for the dioxus-ssr route.)
- The estate scaffold's surface tests use exactly this route: build
  a VirtualDom over the app component with props taken from the core
  store, `rebuild_in_place()`, `dioxus_ssr::render`, assert on the
  HTML string. No browser, no server, no port.

## 7. Feature graph (Amendment A2.5 — the record the scaffold's feature set is chosen against)

From the `dioxus` crate root, "Dioxus Crate Features"
(https://docs.rs/dioxus/0.7.10/dioxus/):

- Default features: `signals` (re-exports dioxus-signals), `macro`
  (re-exports dioxus-macro), `html` (dioxus-html as the default
  elements for rsx), `hooks` (re-exports dioxus-hooks),
  `hot-reload` (hot rsx reloading in supporting renderers).
- Non-default integration features: `router` (exports the router and
  enables router features for the current platform), `logger`
  (default tracing subscriber), `third-party-renderer` (disables the
  no-active-platform warnings when no renderer is enabled).
- Platform features — exactly one platform determines what
  `launch()` runs: `web`, `desktop`, `mobile`, `liveview`, `server`,
  and `fullstack` (which combines with `web` for wasm builds and
  `server` for server builds).
- Scaffold's chosen set, against this graph: the surface enables NO
  platform feature and calls no `launch()` — it renders through
  `dioxus-ssr` (§6), which is the documented route for headless /
  server rendering without a live platform. It keeps the defaults
  (`signals`, `macro`, `html`, `hooks`) because components, `rsx!`,
  and `use_signal` live behind them, and adds
  `third-party-renderer` because the SSR renderer is exactly the
  "no bundled platform renderer" case that feature exists for.
  `router` and `fullstack` are deliberately off: a one-page template
  has no routes and no server functions; enabling them is a reviewed
  pin change, not a default.

## 8. Core/surface split notes

- What belongs in the framework-free core crate: the domain model
  and its rules — validated types, bounded stores, typed errors,
  pure functions over them. Nothing in the core names Dioxus,
  `rsx!`, `Element`, signals, or the VirtualDom; the core builds and
  tests with Dioxus absent.
- What is surface-only: the component tree (`rsx!`), props that
  carry core data into components, hooks/state, the VirtualDom
  lifecycle, the SSR render call, and `main` wiring. The surface
  reads core state and renders it; it does not re-implement domain
  rules in components.
- Data flow of record for the scaffold: core store → surface takes
  an owned snapshot (`Vec<Item>`) as component props via
  `VirtualDom::new_with_props` → SSR renders the snapshot. Props are
  data, not the store itself, so rendering stays deterministic (the
  §6 hydration contract) and the core never learns it was rendered.

## 9. Companion versions of record

- `dioxus-ssr` **0.7.10** — the SSR renderer of record (§6); the
  dioxus project's own crate, versioned in lockstep with `dioxus`
  (docs.rs crate page at 0.7.10, fetched 2026-12-12). Pinned
  `=0.7.10` in the surface crate.
- No other companion is required by the scaffold: no router, no
  HTTP server, no async runtime — SSR rendering is synchronous.

## 10. Digest-level pitfalls

- **Holding a VirtualDom across threads/awaits** — it is not `Send`
  (§6); render to a `String` on the owning thread.
- **Non-deterministic render output** — breaks hydration (§6);
  render from an owned snapshot, never from ambient state.
- **Enabling a platform feature by habit** — a platform feature
  changes what `launch()` does and pulls a renderer stack into a
  template that only needs SSR (§7).
- **Domain logic inside components** — a rule written in `rsx!` or a
  hook is untestable without the framework; rules live in the core
  (§8).
