# Docs digest — egui 0.38.0 (version-pinned)

Digested 2026-12-13 from official sources only: the API docs at
https://docs.rs/egui/0.38.0 and https://docs.rs/eframe/0.38.0, and the
project repo https://github.com/emilk/egui (named as the project's own
home in the census). Every claim cites its page (URL + section).
Census of record:
`~/workspace/rust-framework-templates-20261212/CENSUS.md` row 14 —
`egui` 0.38.0 (`"max_stable_version": "0.38.0"`, crates.io API),
licence `"MIT OR Apache-2.0"`, stable release dated 2026-12-01.
Companion crate of record: `eframe` 0.38.0 (crates.io API,
`max_stable_version` 0.38.0, licence MIT OR Apache-2.0, released
2026-12-01) — the framework crate that hosts an egui app natively
and on the web.

## 1. What the framework is

- "`egui`: an easy-to-use GUI in pure Rust" and "an immediate mode
  GUI library" — https://docs.rs/egui/0.38.0/egui/ (crate root,
  opening + "Immediate mode" discussion). In immediate mode the
  whole interface is laid out and painted each frame; a widget call
  such as `if ui.button("click me").clicked() { … }` both draws the
  widget and returns its interaction result for that frame — same
  page ("Widgets" / "How widgets work").
- "You need to have rust 1.95.0 or later to use `egui`" — same page
  (crate root, opening). The estate pin nightly-2026-09-25 satisfies
  this.
- "`egui` is in heavy development, with each new version having
  breaking changes" — same page. This is why the template pins
  `=0.38.0` exactly.

## 2. Core types, traits, and entry points

- `Context` — "Your handle to egui. This is the first thing you need
  when working with egui"; cheap to clone (refcounted), all methods
  `&self` with interior mutability —
  https://docs.rs/egui/0.38.0/egui/struct.Context.html (struct docs,
  "Locking").
- To build a GUI "you first need a `Context` … Then you add a
  `Window` or a `Panel` to get a `Ui`, which is what you'll be using
  to add all the buttons and labels" —
  https://docs.rs/egui/0.38.0/egui/ (crate root, opening).
- `Ui` — the surface widgets are added to; widgets implement the
  `Widget` trait (`fn ui(self, ui: &mut Ui) -> Response`), and a
  widget call returns a `Response` whose `clicked()` etc. report
  that frame's interaction — same page ("How widgets work",
  "Widget interaction").
- `RawInput` / `FullOutput` — the integration boundary: "You need
  to collect `RawInput` and handle `FullOutput`" — same page
  ("Integrating with egui").
- Containers: `CentralPanel` (the panel that fills the remaining
  space), `Panel` (top/bottom/left/right/side), `Window`,
  `ScrollArea`, `Grid` — same page (opening, "Quick start",
  "Multi-pass immediate mode") and the Context page (`root_ui`,
  panels stack on the root `Ui`).
- Text editing: `ui.text_edit_singleline(&mut my_string)` — same
  page ("Quick start"). This is the template's validated-add input.

## 3. The frame model (Context::run_ui / run_pass)

- `Context::run_ui(raw_input, |ui| …)` — "Run the ui code for one
  frame"; the callback's `Ui` covers the entire content rect; at
  most `Options::max_passes` passes run, and only when
  `Context::request_discard` is called —
  https://docs.rs/egui/0.38.0/egui/struct.Context.html (`run_ui`).
  NOTE: 0.38.0 has NO `Context::run` — the pre-0.38 name is gone;
  the current names are `run_ui` (callback gets the root `Ui`) and
  `run_pass` (callback gets the `Context`; "the same as `run_ui`,
  except the callback is given the `Context` rather than the root
  `Ui`") — same page (`run_pass`). `begin_pass`/`end_pass` are the
  manual alternative — same page.
- The documented integration loop is: keep one `Context`, each
  frame build a `RawInput`, call `run_ui`, handle
  `full_output.platform_output`, tessellate
  `full_output.shapes` at `full_output.pixels_per_point`, paint
  `full_output.textures_delta` —
  https://docs.rs/egui/0.38.0/egui/ ("Integrating with egui").
- State is the app's own: "egui does not store the slider value for
  you — it only displays the current value … it is responsibility
  of the egui user to store the state so that it persists between
  frames" — same page (immediate-mode discussion). The template
  therefore keeps all domain state in the core crate's store; the
  surface holds only widget-local state (the draft text, the last
  validation error).

## 4. The eframe app shape (idiomatic bootstrap)

- "In short, you implement `App` (especially `App::ui`) and then
  call `crate::run_native` from your `main.rs`" —
  https://docs.rs/eframe/0.38.0/eframe/ (crate root).
- `eframe::App` — "Implement this trait to write apps that can be
  compiled for both web/wasm and desktop/native"; the one REQUIRED
  method in 0.38.0 is
  `fn ui(&mut self, ui: &mut Ui, frame: &mut Frame)`; provided
  methods include `logic`, `save` (persistence feature only),
  `on_exit`, `raw_input_hook`, `output_hook` —
  https://docs.rs/eframe/0.38.0/eframe/trait.App.html.
  NOTE: older egui versions named the required method `update`
  with a `&Context`; 0.38.0's required method is `ui` with the
  root `Ui` — code written to the old signature does not compile.
- Native bootstrap of record (eframe crate root, "Usage, native"):
  build `eframe::NativeOptions::default()`, then
  `eframe::run_native("My egui App", native_options, Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc)))))`;
  the app is constructed from the `CreationContext` (fonts/style
  customisation and storage restore happen there).
- The documented panel shape inside `App::ui` is
  `egui::CentralPanel::default().show(ui, |ui| { … })` — same page
  ("Simplified usage" / "Usage, native" examples).
- "If your app is only for native, and you don't need advanced
  features like state persistence, then you can use the simpler
  function `run_ui_native`" — same page. The template uses
  `run_native` (the full shape), not the simplified route.

## 5. The documented headless test route

- There is no window in the `Context` API at all: a test constructs
  `egui::Context::default()`, feeds `egui::RawInput::default()`
  ("no viewport" beyond the default input), and calls `run_ui` /
  `run_pass`; the returned `FullOutput` (shapes, platform output,
  textures delta) is the assertion surface —
  https://docs.rs/egui/0.38.0/egui/struct.Context.html (the
  `run_ui` example uses exactly `egui::RawInput::default()`).
  No GPU, window, or display is involved: painting (tessellation
  to GPU primitives) is a separate step the test never performs.
- Fonts: egui's `default_fonts` feature "is off by default, because
  only the application should decide whether to pay for the bundled
  fonts. `eframe` enables it by default" —
  https://docs.rs/egui/0.38.0/egui/ ("Feature flags"). A headless
  test that lays out text therefore needs fonts installed: going
  through `eframe`'s re-exported egui (eframe enables
  `default_fonts`) is the template's route.
- The template's choice (per the lane brief §4): the `App` type
  lives in the surface crate and implements `eframe::App`; its
  panel logic is a inherent method taking `&mut egui::Ui`, so the
  headless test drives the SAME method through
  `Context::run_ui(RawInput::default(), …)` without constructing
  an `eframe::Frame` (which only the winit integration can build).
  The validated add interaction is factored as an inherent method
  the button calls and the test calls, so the test exercises the
  real validation path, and a frame is also rendered through
  `run_ui` before and after the add to prove the panel shows the
  new state.

## 6. Error model

- egui's UI calls do not return `Result`: widget calls return
  `Response`, and layout proceeds infallibly for the frame —
  https://docs.rs/egui/0.38.0/egui/ ("How widgets work"). Domain
  validation errors are therefore the app's own typed errors,
  surfaced by the app in the UI (the template shows the core
  store's typed error as a label and leaves the store unchanged).
- The fallible boundary is startup: `eframe::run_native` returns
  `eframe::Result` = `Result<T, eframe::Error>` ("The different
  problems that can occur when trying to run `eframe`") —
  https://docs.rs/eframe/0.38.0/eframe/ (crate root, `Error` /
  `Result`). The template's `main` propagates it as the process
  `Result`.
- Panics are contract violations, not control flow: e.g.
  `Context::root_ui` "panics if the root `Ui` is already borrowed"
  — Context page (`root_ui`). Template code never calls `root_ui`
  from inside a `run_ui` callback.

## 7. Feature graph (A2.5 — the scaffold's set is chosen against this)

egui 0.38.0 — "This version has 15 feature flags, 0 of them enabled
by default" — https://docs.rs/crate/egui/0.38.0/features. The flags
(docs.rs/egui/0.38.0/egui/, "Feature flags"):
- `default` — enables nothing by itself.
- `default_fonts` — bundle fonts via `include_bytes!`; OFF by
  default in egui, ON via eframe. The template relies on eframe's
  enablement (see §5).
- `persistence` — "Enable persistence of memory (window positions
  etc)". Not enabled by the template (no persistence in a starter).
- `serde` — "Allow serialization using `serde`". Not enabled.
- `rayon` — parallel tessellation. Not enabled.
- `bytemuck`, `cint`, `mint`, `color-hex`, `unity`,
  `monochrome_emoji_fonts`, `callstack`, `web_file`, `ron`,
  `document-features`, `experimental` — interop/debug/opt-in
  extras; none enabled by the template. `experimental` "enables
  the theme plugin" and carries breaking-change risk — never in a
  template pin.
So the surface's egui feature set is: **none selected directly** —
egui arrives through `eframe = "=0.38.0"` with eframe's defaults,
which is the documented application route (§4, §5).

eframe 0.38.0 defaults (https://docs.rs/eframe/0.38.0/eframe/,
"Feature flags"): `accesskit`, `default_fonts`, `wayland`,
`system_fonts`, `web_screen_reader`, `wgpu`,
`wgpu_no_default_features`, `x11`, `links`, `clipboard` are
enabled by default; `glow` is an alternative renderer ("Switching
from `wgpu` (the default) to `glow` can significantly reduce your
binary size"); `persistence` is opt-in. The template keeps
eframe's default set unchanged — the starter's job is the
documented default shape, and the headless gate never initialises
a renderer, so the wgpu/glow choice costs build time only.

## 8. Core/surface split notes

- Core (framework-free): the domain store — a bounded, validated
  in-memory item store with typed errors. Nothing in egui's model
  (§3: the app owns its state) requires framework types in domain
  state; the store is plain Rust and tests without a `Context`.
- Surface (egui-owned): the `DesktopApp` type implementing
  `eframe::App`, the `CentralPanel` content (headings, item rows,
  the `text_edit_singleline` draft, the add button, the error
  label), widget-local state (draft + last error), and `main.rs`
  calling `eframe::run_native`. All `egui::` / `eframe::` names
  live here and only here.

## 9. Digest-level pitfalls

- **`Context::run` does not exist in 0.38.0** — it is `run_ui` /
  `run_pass` (§3). Briefs or examples written against older egui
  fail with E0599.
- **`eframe::App::update` does not exist in 0.38.0** — the required
  method is `ui(&mut self, ui: &mut Ui, frame: &mut Frame)` (§4).
- **No fonts, no text layout** — a bare `egui` dependency without
  `default_fonts` (and no installed `FontProvider`) lays out no
  text; route through eframe or enable the feature (§5).
- **Widget state is not stored by egui** (§3) — any value that must
  survive a frame lives in the app struct or the core store.
- **A dropped `FullOutput` with unapplied texture deltas panics**
  in epaint ("Deltas need to be handled. If you want to drop this
  intentionally call `clear` before dropping") — the §2
  integration contract applied to tests: a headless test clears
  `output.textures_delta` before the drop. Proven by the egui
  lane's build-gate run 1 (2026-12-13).
- **Interaction is one frame behind layout** — "when a new widget
  shows up you cannot click it in the same frame" because
  interaction is computed from the previous frame's rects —
  https://docs.rs/egui/0.38.0/egui/ ("Widget interaction"). Tests
  that simulate clicks must run at least two frames; the template
  avoids simulated clicks entirely (§5).
