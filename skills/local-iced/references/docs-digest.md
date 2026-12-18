# Iced 0.14.0 — docs digest (official sources only)

Digested 2026-12-13 by the Rust framework templates programme, wave W3
(Iced lane). Every claim cites the official page it was digested from
(URL + section). Sources: https://iced.rs (the project's official
site), https://docs.rs/iced/0.14.0/iced/ (the API docs of record),
https://docs.rs/crate/iced/0.14.0/features (the feature graph),
https://docs.iced.rs/iced_test/ (the documented headless test route),
and the crates.io API record for the companion test crate. Census of
record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 15 — Iced, version of record **0.14.0**
(`"max_stable_version": "0.14.0"`, crates.io API), licence `"MIT"`,
stable release dated 2025-12-07.

## What Iced is

- "iced is a cross-platform GUI library focused on simplicity and
  type-safety. Inspired by Elm." — https://docs.rs/iced/0.14.0/iced/
  (crate root, opening + "Disclaimer"). The crate root also warns
  that iced is **experimental** software whose documentation assumes
  advanced Rust (ownership, lifetimes, futures, streams, trait
  bounds) — the template therefore keeps the surface minimal and
  puts every testable behaviour in the framework-free core.
- https://iced.rs/ (landing): "A cross-platform GUI library for Rust
  focused on simplicity and type-safety", with the Book at
  https://book.iced.rs as the getting-started route.

## Core types, traits, and entry points

From https://docs.rs/iced/0.14.0/iced/ (crate root, item list):

- Entry points: `run` ("Runs a basic iced application with default
  `Settings` given its update and view logic"), `application`
  ("Creates an iced `Application` given its boot, update, and view
  logic"), `daemon` ("Creates an iced `Daemon` given its boot,
  update, and view logic"), `exit` (a `Task` that exits the runtime).
- `Program` — "An interactive, native, cross-platform, multi-windowed
  application" (the trait the builders wrap).
- `Element` — "A generic widget"; the `view` function must return an
  `Element` whose `Message` type matches `update`'s (crate root,
  "Widgets and Elements").
- `Task` — "A set of concurrent actions to be performed by the iced
  runtime" (crate root, "Concurrent Tasks"): `update` may optionally
  return a `Task`; tasks can be mapped, chained, batched, cancelled.
- `Subscription` — "A request to listen to external events"; a
  *declarative* builder of streams that may not end on their own
  (crate root, "Passive Subscriptions").
- Value/geometry types re-exported at the root: `Color`, `Font`,
  `Length` (with `Fill`, `FillPortion`, `Shrink`), `Padding`,
  `Pixels`, `Point`, `Rectangle`, `Size`, `Vector`, `Alignment`,
  `Background`, `Theme`, `Settings`, `Renderer` ("The default
  graphics renderer for `iced`"), `Result` ("The result of running
  an iced program"), `Error` (see Error model), `Never`.
- Modules of record: `widget` (built-in widgets), `window`, `theme`,
  `keyboard`, `mouse`, `touch`, `event`, `time`, `clipboard`,
  `executor`, `font`, `animation`, `advanced` (custom widgets),
  `daemon`, `application`, `debug`, `system`, `stream`.

## The idiomatic bootstrap / app shape (the Pocket Guide)

From https://docs.rs/iced/0.14.0/iced/ (crate root, "The Pocket
Guide") — the Elm-style triplet is the whole model:

1. Start by calling `run`: `pub fn main() -> iced::Result {
   iced::run(update, view) }`.
2. `update(state: &mut State, message: Message)` changes the state
   (a plain value — e.g. `&mut u64` — or a custom struct with
   `#[derive(Default)]`).
3. `view(state: &State) -> Element<'_, Message>` displays the state;
   widgets are configured with the builder pattern and turned into
   an `Element` with `.into()`; `column!` / `row!` macros compose
   layout (crate root, "Layout": "There is no unified layout system
   in iced. Instead, each widget implements its own layout
   strategy"; rows/columns/containers are the combinators; sizing is
   `Length` — `Fill`, `Shrink`, or fixed `Pixels`).
4. A `Message` enum (`#[derive(Debug, Clone)]`) connects `view` and
   `update`: widget events (e.g. `button(...).on_press(Message::X)`)
   produce messages; `update` consumes them.
5. Beyond `run`: the `Application` builder —
   `iced::application(new, update, view).theme(theme)
   .subscription(subscription).run()` — where `new` is the boot
   function returning the initial state (crate root, "Theming",
   "Passive Subscriptions"; the `application` module documents
   `Application` as "The underlying definition and configuration of
   an iced application… create and run iced applications step by
   step — without coupling your logic to a trait"). The `Daemon`
   builder (`iced::daemon(...)`) is the same shape for background
   daemons (crate root module list: `daemon` — "Create and run
   daemons that run in the background").
6. Theming/styling: a `theme(state) -> Theme` function returns a
   built-in `Theme` variant (e.g. `Theme::TokyoNight`) or a custom
   theme; widget appearance is set per-widget with `.style(...)`
   closures receiving `(&Theme, Status)` (crate root, "Theming",
   "Styling").
7. Scaling: the triplet composes — screens are sub-states with their
   own `Message`/`update`/`view`, glued by `Element::map`,
   `Task::map`, `Subscription::map` and an `Action` enum returned
   from a screen's `update` (crate root, "Scaling Applications").

**Template consequence:** the surface crate follows the builder
shape — a `DesktopApp` state struct wrapping the core store, free
`new` / `update` / `view` functions, and `main` calling
`iced::application(DesktopApp::new, DesktopApp::update,
DesktopApp::view).run()`. `update` returns `()` in the template
(no async work); the `Task`-returning form is the documented
extension when a surface unit needs async work.

## The component/render model

There are no components in the React sense: rendering is the pure
`view` function over immutable state, producing an `Element` tree
the runtime diffs and draws with the default `Renderer` (wgpu with
a tiny-skia fallback, per the default feature set below). Widgets
are values built per frame; state lives only in the application
state struct; every interaction is a `Message`. Custom widgets are
the `advanced` module's territory and are out of the template's
scope.

## The error model

From https://docs.rs/iced/0.14.0/iced/enum.Error.html: `iced::Error`
is the error "that occurred while running an application", returned
via `iced::Result` from `run()` / the builders' `.run()`. Variants
(0.14.0): `ExecutorCreationFailed(std::io::Error)` ("The futures
executor could not be created"), `WindowCreationFailed(Box<dyn
Error + Send + Sync>)` ("The application window could not be
created"), `GraphicsCreationFailed(iced::Error)`-typed graphics
error ("The application graphics context could not be created").
All three are **startup/runtime-shell failures**, not domain
failures: domain validation errors belong to the application (the
template's core crate carries its own typed `StoreError`), and
`update` has no `Result` return — a rejected input is modelled as
state (the template records the last core error in the app state
and shows it in `view`).

## The documented headless test route

From https://docs.iced.rs/iced_test/ (crate root, "Basic Usage"):
"Test your `iced` applications in headless mode." The documented
approach has two halves, both used by the template:

1. **Drive `update` directly.** Build the state, feed it messages
   (`for message in ui.into_messages() { counter.update(message);
   }`), and assert on the resulting state
   (`assert_eq!(counter.value, 1)`). No runtime, no window.
2. **`iced_test::Simulator`.** `simulator(state.view())` builds a
   headless simulation of the interface; `Simulator::click` takes a
   `Selector` (a `&str` selects a widget by the text it contains),
   `Simulator::find` asserts a widget displaying a value exists
   ("Counter should display 1!"), and `into_messages()` yields the
   messages the interactions produced. `Simulator` also offers
   `tap_key`, `typewrite`, and snapshot testing; the `Emulator`
   runs a whole program in a headless runtime.
   `iced_test` is the companion crate of record: crates.io API —
   `iced_test` `"max_stable_version": "0.14.0"`, licence `"MIT"`,
   released 2025-12-07 alongside iced 0.14.0; the surface crate
   pins it as a dev-dependency at `=0.14.0`.

The related in-crate surface: the `tester` feature of `iced` itself
enables `dep:iced_tester` (the record/replay end-to-end tester
overlay) — a different tool from `iced_test`'s headless `Simulator`;
the template uses `iced_test`, not the `tester` feature.

## Feature graph (A2.5 — the scaffold's set is chosen against this)

From https://docs.rs/crate/iced/0.14.0/features: iced 0.14.0 has
**34 feature flags, 9 enabled by default** (the page counts
`wgpu-bare` inside the default `wgpu` chain; the listed default set
is `default = [crisp, linux-theme-detection, thread-pool,
tiny-skia, wayland, web-colors, wgpu, x11]`):

- **Default:** `crisp` (crisp text rendering in iced_core/iced_widget),
  `linux-theme-detection` (iced_winit), `thread-pool` (the
  iced_futures thread-pool executor), `tiny-skia` (the software
  renderer in iced_renderer), `wayland` + `x11` (windowing backends
  in iced_renderer/iced_winit), `web-colors`, `wgpu` (the GPU
  renderer; pulls `wgpu-bare`).
- **Optional, off by default:** `advanced` (custom-widget API in
  iced_core/iced_widget), `advanced-shaping` / `basic-shaping`
  (text shaping), `canvas` (the canvas widget), `debug` (pulls
  iced_devtools), `fira-sans` (bundled font), `highlighter` /
  `iced_highlighter` (syntax highlighting), `hot` (hot reloading;
  pulls `debug`), `image` / `image-without-codecs` (the image
  widget + codecs), `lazy` (lazy widgets), `markdown`, `qr_code`,
  `selector` (iced_runtime selectors), `sipper` (stream helper),
  `smol` / `tokio` (alternative executors for iced_futures),
  `strict-assertions`, `svg`, `sysinfo`, `tester` (dep:iced_tester),
  `time-travel` (pulls `debug`), `unconditional-rendering`,
  `webgl` (web renderer).

**Scaffold choice:** default features only. The template's widgets
(`text`, `text_input`, `button`, `column`, `row`, `container`,
`scrollable`) are all in the always-available widget surface; no
optional feature gates any API the template uses, and the headless
tests need no feature at all (they never start the renderer).

## Core/surface split notes

- **Core (framework-free):** the domain — a validated, bounded
  in-memory item store (item names validated, capacity bounded,
  typed `StoreError`) with unit + adversarial tests. No `iced`
  import anywhere; the core's `Cargo.toml` `[dependencies]` section
  is empty (mechanical grep gate).
- **Surface (iced-owned):** the `DesktopApp` state wrapping the
  core store, the `Message` enum (`DraftChanged`, `AddRequested`,
  `RemoveRequested`), `new` / `update` / `view` in the documented
  builder shape, the `iced::application(...).run()` entry point,
  and the headless tests (direct `update` driving + `iced_test`
  `Simulator`). A core rejection surfaces as app state
  (`last_error`) rendered by `view` — never a panic, never a
  swallowed error.

## Digest-level pitfalls

- **`update` returning a bare value vs a `Task`** — both forms are
  documented; mixing them mid-refactor changes every call site.
  Pick one per app (the template: bare `()`; add `Task` only with
  the first async surface unit).
- **A `Message` that is not `Debug + Clone`** — the Pocket Guide's
  enum derives both; the runtime requires them.
- **`view` borrowing rules** — `view` takes `&State` and returns
  `Element<'_, Message>` tied to that borrow; storing an `Element`
  in state fights the model. Rebuild the tree every frame.
- **Feature-gated widgets assumed present** — `canvas`, `markdown`,
  `qr_code`, `svg`, and the image widget are NOT in the default
  set; using one without enabling its feature is a compile error
  discovered late. The digest's feature graph is the check.
- **`iced::Error` treated as a domain error channel** — its three
  variants are shell startup failures only (see Error model);
  domain errors are the app's own typed errors.
- **Testing through the window** — the documented route is
  headless (`update` driving + `iced_test`); a test that needs a
  display has left the documented surface.
