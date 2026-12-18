# GPUI 0.3.0 — docs digest (version-pinned)

Digested 2026-12-15 from official sources only, for GPUI **0.3.0**
(the estate's pinned version; census in the parent SKILL.md).
Every claim cites the official page it was digested from. GPUI is
pre-1.0 and its API moves between releases — re-digest on any
version bump, never code from an older digest.

## Provenance of the framework itself

- GPUI was developed inside the Zed editor's monorepo and **split
  into its own repo, `zed-industries/gpui`, on 2026-12-09**,
  published to crates.io the same day as 0.3.0. Before the split
  it was consumed as a git dependency on the zed repo; that route
  is history.
  (https://github.com/zed-industries/gpui)
- Versioning policy: pre-1.0, breaking changes possible between
  releases; no MSRV — tracks latest stable Rust.
  (https://gpui.rs/docs/reference/versioning/)
- Licence: Apache-2.0 (repo `LICENSE-APACHE`; crates.io version
  object for 0.3.0 states `"license": "Apache-2.0"`).
  (https://github.com/zed-industries/gpui ,
  https://crates.io/crates/gpui)

## The two-crate split

- `gpui` provides the UI types; `gpui_platform` connects them to
  the OS. An application depends on **both**, upgraded together —
  mixing copies yields duplicate `App` types.
  (https://gpui.rs/docs/)
- The documented dependency form is crates.io, with platform
  features selected on `gpui_platform` (e.g. `wayland`, `x11`,
  `font-kit` where applicable).
  (https://gpui.rs/docs/)

## Bootstrap (the standalone entry point)

- Standalone apps start via **`gpui_platform::application()`** —
  NOT the pre-split `gpui::Application::new()` form that older
  examples (and the 0.2.2 docs) show. The builder accepts
  `.with_quit_mode(QuitMode::LastWindowClosed)`; `.run(|cx: &mut
  App| …)` receives the root context.
- `cx.open_window(WindowOptions { … }, |_, cx| cx.new(|_| Root
  { … }))` creates the root entity; in 0.3.0 `open_window`
  returns a **task**, consumed as `.detach_and_log_err(cx)`
  (`TaskExt`), not a `Result` to unwrap.
- `cx.activate(true)` brings the app forward.
  (https://gpui.rs/docs/ — Introduction, adapting the repo's
  `hello_world.rs`)

## Core types

- `App` — the root context, passed to the `run` closure.
- `Context<Self>` — the entity-specialised context (derefs to
  `App`), passed to `Render::render(&mut self, window: &mut
  Window, cx: &mut Context<Self>) -> impl IntoElement`.
- `Entity<T>` — a handle to a GPUI-managed value, created by
  `cx.new(...)` (the `AppContext` trait); read via
  `entity.read(cx)` / `entity.read_with(cx, …)`, mutated via
  `entity.update(cx, |state, cx| …)` (`update_in` when the
  closure also needs `&mut Window`); `cx.entity()` returns the
  current entity inside its own context.
- `Window` — the per-window context.
  (https://gpui.rs/docs/ , https://gpui.rs/docs/concepts/entities/ ,
  https://docs.rs/gpui/latest/gpui/)

## Elements and interaction

- Layout/content is built with the `div()` fluent builder:
  `Styled` methods (`.flex()`, `.flex_col()`, `.gap_2()`,
  `.size_full()`, `.justify_center()`, `.items_center()`,
  `.bg(rgb(..))`, `.px_4()`, `.text_xl()`, `.text_color(rgb(..))`,
  `.hover(…)`, `.cursor_pointer()`), children via
  `ParentElement::child(...)` / `.children(...)` with strings,
  `String`, or `SharedString` rendering as text.
- A clickable element needs an id (`.id("…")`, requiring
  `InteractiveElement` / `StatefulInteractiveElement` in scope)
  and `.on_click(cx.listener(|view, _event, _window, cx| { … }))`
  — `cx.listener` hands the handler `&mut Self` and
  `&mut Context<Self>`.
- State discipline: mutate fields, then **`cx.notify()`** to
  redraw and notify observers; a mutation does not auto-notify.
  (https://gpui.rs/docs/ — Counter example;
  https://gpui.rs/docs/concepts/entities/)

## Headless testing (the estate's GPUI gate route)

- Enable the **`test-support` feature on the `gpui`
  dev-dependency**, at the same version as the app; annotate
  tests with `#[gpui::test]` (plain or `async fn`); the macro
  supplies a `TestAppContext` and registers a normal `cargo test`
  test. Example of record:
  `cargo test --manifest-path crates/gpui/Cargo.toml --example
  testing --features test-support`.
- Without a window: create entities with `cx.new(...)`, drive
  them with `entity.update(cx, …)`, assert via
  `entity.read_with(cx, …)` (note: `TestAppContext` has no
  `read(cx)`; `read_with` is the form).
- With a window: `cx.update(|cx| cx.open_window(Default::
  default(), |_, cx| cx.new(Root::new))).await`, then
  `VisualTestContext::from_window(window.into(), cx)`, and the
  root view via `window.root(&mut visual_cx)`. The
  `VisualTestContext` also offers `simulate_click`,
  `simulate_keystrokes`, `simulate_input`, and the deterministic
  executor controls (`run_until_parked`, `advance_clock`).
- The pre-split `add_window_view` helper is **not** in the
  current official guide; the open-window + `from_window`
  pattern above is the documented 0.3.0 route.
  (https://gpui.rs/docs/concepts/testing/)

## Linux platform facts

- Requirements: latest stable Rust; a graphics driver providing
  a compatible Vulkan or OpenGL adapter; native build tools,
  Fontconfig, backend libraries, the Vulkan loader. Arch package
  list of record: `gcc pkgconf fontconfig wayland libxkbcommon
  libxcb libxkbcommon-x11 vulkan-icd-loader`.
- Enable at least one `gpui_platform` backend feature —
  `wayland` or `x11`; neither is on by default. On Linux the
  backend feature pulls in the renderer and text system, so
  `font-kit` is not needed. Runtime selection: Wayland when
  `WAYLAND_DISPLAY` is set, else X11 when `DISPLAY` is set; no
  fallback retry. `xdg-desktop-portal` is needed only for native
  file dialogs.
- Rendering backends are Metal / DirectX 11 / wgpu /
  WebAssembly — the old Blade renderer is gone from the current
  docs.
  (https://gpui.rs/docs/platforms/linux/ ,
  https://github.com/zed-industries/gpui)

## Core/surface split notes (estate application)

- GPUI contact is surface-only by construction in the estate
  shape: the root view, its `Render` impl, event listeners, and
  the `gpui_platform` bootstrap live in the GPUI surface crate;
  the domain core names no gpui type, so it tests anywhere and
  is shared unchanged with the TUI surface.
- Factored interaction methods on the root view (plain
  `&mut self` methods that mutate core state and return typed
  results) are what listeners call and what tests drive — one
  validation path, no test-only duplicate. `cx.notify()` after
  a factored call is the listener's job, not the method's.
- In the dual-surface template, the GPUI surface and the
  ratatui surface implement the same factored operation set over
  the same core; the parity battery is the contract test.

## Known gaps (named, not papered over)

- **No video/media element exists in GPUI.** The known route
  for video is decode-to-texture (mpv/ffmpeg feeding a texture)
  — a separate capability, not part of the template.
  (Absence verified against the 0.3.0 docs and repo README,
  2026-12-15.)
- **Android is third-party**: `gpui-mobile` is an experimental
  downstream project, not an upstream target. Not covered.
  (https://github.com/zed-industries/gpui)
