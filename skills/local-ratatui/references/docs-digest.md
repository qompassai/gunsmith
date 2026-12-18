# ratatui 0.30.2 — docs digest

Version-pinned digest of the official ratatui documentation,
authored 2026-12-13 by the W4 ratatui lane. Every claim cites the
official page it was digested from (URL + section). Sources:
docs.rs at the census version (https://docs.rs/ratatui/0.30.2) and
the official site (https://ratatui.rs). Census of record:
`~/workspace/rust-framework-templates-20261212/CENSUS.md` row 20 —
ratatui `"max_stable_version": "0.30.2"`, `"license": "MIT"`,
stable release dated 2026-06-19. docs.rs built the 0.30.2 API docs
successfully (the pages below were read firsthand), so the A6.4
fallback does not apply.

## 1. What the crate is

Ratatui "is a crate for cooking up terminal user interfaces in
Rust … a lightweight library that provides a set of widgets and
utilities to build complex Rust TUIs", forked from tui-rs in 2023
(https://docs.rs/ratatui/0.30.2/ratatui/, crate root, intro).
Since 0.30.0 the project is a modular workspace: the main
`ratatui` crate re-exports everything and is "the recommended
starting point" for applications; `ratatui-core` serves widget
libraries, `ratatui-widgets` the built-in widgets alone, and
`ratatui-crossterm` / `ratatui-termion` / `ratatui-termina` /
`ratatui-termwiz` are the backend crates, with `ratatui-macros`
for boilerplate macros (same page, "Crate Organization").

## 2. Core types and entry points

- `Terminal` — "An interface to interact and draw Frames on the
  user's terminal"; `Terminal::new` / `Terminal::with_options`
  for manual construction, `Terminal::draw` / `try_draw` for
  rendering (docs.rs/ratatui/0.30.2, crate root, struct list +
  "Drawing the UI").
- `Frame` — "A consistent view into the terminal state for
  rendering a single frame"; `frame.area()`, `frame.render_widget`
  (same page).
- `DefaultTerminal` — type alias for the default (crossterm)
  terminal type (same page).
- Entry points in the `init` module: `run()` (0.30.0; runs a
  closure with an initialized terminal, handling restoration and
  panic hooks), `init()` / `restore()`, `try_init()` /
  `try_restore()`, `init_with_options()` /
  `try_init_with_options()` for a custom `Viewport` (same page,
  "Which setup path should I use?" + "Initialize and restore the
  terminal"). Guidance of record: "Use `run()` for normal
  applications."
- Modules: `backend`, `buffer` (`Buffer`, `Cell`), `init`,
  `layout`, `prelude`, `style`, `symbols`, `text`, `widgets`
  (same page, module list).

## 3. The app model (immediate rendering)

"Ratatui is based on the principle of immediate rendering with
intermediate buffers. This means that for each frame, your app
must render all widgets that are supposed to be part of the UI"
(same page, "Writing Applications"). Every application implements
the same steps: initialize the terminal, run a main loop that
draws the UI and handles input events, restore the terminal
state (same page). `Terminal::draw` takes a closure receiving a
`Frame`; after the closure returns, "a diff is performed and only
the changes are drawn to the terminal" (same page, "Drawing the
UI"). Resizes are not redrawn automatically — the app loops and
draws again, and layout is computed from the backend's current
size at render time (same page, "What happens if…").

## 4. Layout, text, styling

- `Layout` splits space into areas via `Constraint`s
  (`Length`, `Min`, `Fill`, …); `Layout::vertical([...]).areas(rect)`
  / `.split(rect)` return the sub-areas (same page, "Layout").
- Text building blocks: `Text` = list of `Line`s, `Line` = list
  of `Span`s, a `Span` is a string with a `Style`; the `style`
  module provides `Style`, `Color`, `Modifier`, and the `Stylize`
  shorthand trait (same page, "Text and styling").
- Widgets are the UI building blocks (`widgets` module): the
  scaffold uses `List`/`ListItem`, `Block` (bordered, titled),
  and `Paragraph` (same page, widget examples in "Layout" /
  "Drawing the UI").

## 5. Events — not ratatui's job

"Ratatui does not include any input handling. Instead event
handling can be implemented by calling backend library methods
directly" — with crossterm, `crossterm::event::read()` returning
`Event::Key` with `KeyEventKind::Press` / `KeyCode` (same page,
"Handling events"). The scaffold's `main.rs` follows exactly this
shape and reaches crossterm through ratatui's re-export
(`ratatui::crossterm`, listed in the crate root's re-exports).

## 6. Error model

The convenience entry points and `Terminal::draw` return
`std::io::Result` (the quickstart's `fn main() ->
std::io::Result<()>`; `run_app(&mut terminal) -> std::io::Result<()>`).
If `Terminal::try_draw` returns an error, "the render pass stops
early and Ratatui does not promise that the terminal, cursor, and
internal buffers are still synchronized … return the error and let
the surrounding setup path restore terminal state on exit" (same
page, "What happens if…"). There is no framework error enum for
applications to match on: I/O errors propagate with `?`, and
`run()`'s restoration covers exit. Domain errors are the app's
own — in the estate shape they are the core crate's typed errors,
never I/O errors conflated with them.

## 7. The documented headless test route — TestBackend

`TestBackend` is "A Backend implementation used for integration
testing that renders to an memory buffer … intended for
integration tests that test the entire terminal UI"
(https://docs.rs/ratatui/0.30.2/ratatui/backend/struct.TestBackend.html).
`TestBackend::new(width, height)`; `buffer()` returns the internal
`Buffer`; assertion helpers include `assert_buffer_lines`,
`assert_buffer`, and scrollback variants. The docs note unit tests
for individual widgets are preferably written directly against a
`Buffer`, reserving TestBackend for whole-UI integration tests —
the scaffold's surface tests are exactly that class: they build
`Terminal::new(TestBackend::new(40, 8))`, draw the app, and assert
on the buffer's cell symbols. No real terminal is opened.

## 8. Feature graph (A2.5 — the scaffold's set is chosen against this)

docs.rs records 21 feature flags, 7 enabled by default
(https://docs.rs/crate/ratatui/0.30.2/features). The crate root's
"Features" section describes them:

- **default** = the crossterm backend + `underline-color` +
  `macros` + `layout-cache` (crate root, "Features").
- Backend selection (enable exactly one, generally):
  `crossterm` (default; adds crossterm), `crossterm_0_28`,
  `crossterm_0_29` (default selection), `termion`, `termina`,
  `termwiz` (same section).
- `std` (default).
- All-backend options: `serde` (style/color (de)serialization),
  `layout-cache` (default), `palette` (palette-crate color
  conversions), `portable-atomic`, `scrolling-regions`
  (scrolling regions for `Terminal::insert_before`), `macros`
  (default; span/line/text/layout macros), `all-widgets`
  (default).
- Widget-gated: `widget-calendar` (default) — "Widgets that add
  dependencies are gated behind feature flags".
- Backend-limited: `underline-color` (default; crossterm,
  termina, termwiz only).
- Unstable: `unstable` (all unstable), `unstable-rendered-line-info`
  (`Paragraph::line_count`/`line_width`), `unstable-widget-ref`
  (`WidgetRef`/`StatefulWidgetRef`), `unstable-backend-writer`.

**Scaffold choice:** `ratatui = "=0.30.2"` with default features
only. That yields the crossterm 0.29 backend (companion of record:
crossterm 0.29.0, MIT, crates.io API — ratatui 0.30.2's dependency
record requires `crossterm ^0.29` via `ratatui-crossterm`), all
widgets, and the macros/layout-cache. No optional or unstable
feature is selected; a future need (e.g. `serde` for themes) is
an explicit pin-change event, not a silent default.

## 9. Core/surface split notes

What belongs where, per the docs' own layering (§1): widget- and
backend-level contracts live in `ratatui-core` / backend crates;
application code stays in the main crate. The estate split maps
onto it as: the **core crate** holds all domain state and rules
(the item store) and names no ratatui type — it would be equally
usable behind any frontend; the **surface crate** owns everything
ratatui-shaped — the `TuiApp` struct's widget tree (`List` +
status `Paragraph` over a `Layout`), the `Terminal::draw` loop,
crossterm event reading, and the TestBackend tests. The surface's
internal layout follows §3's documented app shape: app struct +
`render(frame)` + draw/event loop in `main.rs`.

## 10. Digest-level pitfalls

- Forgetting terminal restoration on an early return — use
  `run()` (or pair `init()`/`restore()`), which restores on exit
  including panics (§2).
- Assuming a resize redraws — it does not; the loop must draw
  again (§3).
- Continuing after a `try_draw` error as if buffers were in sync
  — they are not promised to be (§6).
- Enabling two backend features "just in case" — the docs say an
  application will generally use only one (§8).
- Reaching for unstable features for ordinary needs — they "may
  change in the future" by their own description (§8).
- Writing widget unit tests through TestBackend when a direct
  `Buffer` test is the documented preference (§7).
