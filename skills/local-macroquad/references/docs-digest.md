# macroquad 0.4.16 — docs digest

Version-pinned digest of the official macroquad documentation at the
census version of record. Every claim cites the official page it was
digested from (URL + section). Sources are official only: docs.rs at
0.4.16. Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 22 — macroquad, `"max_stable_version": "0.4.16"`, licence
`"MIT OR Apache-2.0"` (crates.io API, quoted). docs.rs built the
0.4.16 API docs successfully (the item pages below exist and were
read firsthand), so the Amendment A6.4 fallback is NOT engaged for
this framework.

## 1. What macroquad is

- "macroquad is a simple and easy to use game library for Rust" that
  "attempts to avoid any rust-specific programming concepts like
  lifetimes/borrowing, making it very friendly for rust beginners."
  Supported platforms: PC (Windows/Linux/macOS), HTML5, Android, iOS.
  Features of record: the same code for all platforms, efficient 2D
  rendering with automatic geometry batching, an included immediate
  mode UI library, single-command deploy for WASM and Android.
  (https://docs.rs/macroquad/0.4.16/macroquad/ — crate root,
  description + Supported platforms + Features sections.)
- The crate is a library plus one attribute macro; the platform/GL
  layer underneath is `miniquad`, re-exported at the crate root
  (`pub use ::miniquad;`) and under `window`
  (`pub use miniquad;`). (Crate root, Re-exports section;
  https://docs.rs/macroquad/0.4.16/macroquad/window/index.html —
  Re-exports.)

## 2. Entry point and the idiomatic bootstrap

- The entry point is the attribute macro `#[macroquad::main]` —
  "Macroquad entry point". Two documented forms: a title string,
  `#[main("Window name")] async fn main() {}`, and a configuration
  function, `#[macroquad::main(window_conf)]` where
  `fn window_conf() -> Conf` returns the `Conf`.
  (https://docs.rs/macroquad/0.4.16/macroquad/attr.main.html —
  Attribute Macro main, examples.)
- The idiomatic app shape is the crate-root example: glob-import the
  prelude (`use macroquad::prelude::*;`), annotate `async fn main`
  with `#[macroquad::main("BasicShapes")]`, and run an infinite
  `loop` whose body draws (`clear_background`, `draw_line`,
  `draw_rectangle`, `draw_circle`, `draw_text`) and ends with
  `next_frame().await`. (Crate root, Example section.)
- `next_frame` is `macroquad::window::next_frame` — "Block execution
  until the next frame." There is no documented non-window run
  mode: the loop is driven by the window/GL context miniquad
  creates. (https://docs.rs/macroquad/0.4.16/macroquad/window/index.html
  — Functions.)

## 3. Core types and module map

The crate root organises the API into modules (crate root, Modules
section):

- `window` — "Window and associated to window rendering context
  related functions": `clear_background` ("Fill window background
  with solid color"), `next_frame`, `screen_width`, `screen_height`,
  `request_new_screen_size`, `set_fullscreen`, `set_panic_handler`,
  `get_internal_gl` (marked unsafe/internal), and the `Conf`
  re-export. (window module page, Structs + Functions.)
- `conf` — `Conf`, "Describes a hardware and platform-specific
  setup": fields `miniquad_conf: miniquad::Conf`,
  `update_on: Option<UpdateTrigger>`, `default_filter_mode:
  FilterMode`, `draw_call_vertex_capacity: usize`,
  `draw_call_index_capacity: usize`; it implements `Default`. The
  field docs record the batching contract: macroquad pre-allocates
  a CPU/GPU buffer per draw call and starts a new draw call when a
  capacity is exceeded. With
  `miniquad_conf.platform.blocking_event_loop = true`,
  `next_frame().await` waits with zero CPU usage and `update_on`
  tells macroquad when to proceed.
  (https://docs.rs/macroquad/0.4.16/macroquad/conf/struct.Conf.html
  — Struct Conf, Fields.)
- `input` — "Cross-platform mouse, keyboard (and gamepads soon)
  module": `KeyCode` (values based on X11 `keysymdef.h`),
  `MouseButton`, `Touch`, `TouchPhase`; functions `is_key_down`,
  `is_key_pressed` ("Detect if the key has been pressed once"),
  `is_key_released`, `get_keys_pressed`, `mouse_position`
  ("Return mouse position in pixels"), `mouse_wheel`,
  `is_quit_requested`, `prevent_quit`, `touches`.
  (https://docs.rs/macroquad/0.4.16/macroquad/input/index.html —
  Structs, Enums, Functions.)
- `time` — "Cross platform system time access and FPS counters":
  `get_frame_time` ("Returns duration in seconds of the last frame
  drawn"), `get_fps`, `get_time` ("elapsed wall-clock time in
  seconds since start"), `draw_fps`.
  (https://docs.rs/macroquad/0.4.16/macroquad/time/index.html —
  Functions.)
- `shapes` — "2D shapes rendering"; `text` — "Functions to load
  fonts and draw text"; `texture` — "Loading and rendering
  textures. Also render textures, per-pixel image manipulations";
  `color` — "Color types and helpers" (plus the crate-root
  `color_u8` helper); `math` — "Math types and helpers"; `camera`
  — "2D and 3D camera"; `models` — 3D shapes/models; `material` —
  "Custom materials - shaders, uniforms"; `audio` — "Loading and
  playing sounds" (feature-gated, §6); `file` — "Cross platform
  file management functions"; `rand` — "Cross platform random
  generator"; `ui` — "Immediate mode UI"; `telemetry`;
  `experimental` — "The most unstable things in macroquad".
  (Crate root, Modules section.)
- `prelude` — "Most common types that can be glob-imported
  `use macroquad::prelude::*` for convenience." (Crate root,
  Modules section.)

## 4. The frame model (the "component/render model" of this framework)

macroquad has no component tree and no retained scene graph: the
documented model is an immediate per-frame loop — poll input
(`input` functions read the current frame's state), mutate your own
game state, issue `draw_*` calls (automatically batched, §3
`Conf`), and `next_frame().await` to present and block until the
next frame. All state is the application's own; the framework keeps
none of it between frames for you. (Synthesis of: crate root
Example; window module Functions; conf Struct Conf Fields.)

## 5. Error model

- The crate-root error type is `macroquad::Error`, an enum:
  `FontError(&'static str)`, `FileError { kind, path }`,
  `ShaderError(ShaderError)`, `ImageError(ImageError)`,
  `UnknownError(&'static str)`; it implements `Debug`, `Display`,
  and `std::error::Error` (with `source`).
  (https://docs.rs/macroquad/0.4.16/macroquad/enum.Error.html —
  Enum Error, Variants, Trait Implementations.)
- `async fn main` "can have the same signature as a normal `main`":
  `async fn main() {}`, `async fn main() -> Result<(), Error>`
  ("note that `Error` should implement `Debug`"), or
  `async fn main() -> anyhow::Result<()>`; the docs' own pattern
  for mixed error sources is a custom game error enum with `From`
  impls (their example wraps `macroquad::file::FileError`).
  (attr.main page, Error handling section.)
- Estate consequence: the surface binary returns
  `Result<(), macroquad::Error>`-shaped signatures where it returns
  at all, and the core crate never uses `macroquad::Error` — core
  failures are the core's own typed errors (§8).

## 6. Feature graph (Amendment A2.5)

docs.rs records 6 feature flags, 0 enabled by default — the
`default` feature "does not enable additional features":
`audio`, `backtrace`, `glam-serde`, `log`, `log-rs`, `quad-snd`.
(https://docs.rs/crate/macroquad/0.4.16/features — "This version
has 6 feature flags, 0 of them enabled by default", flag list.)
Feature-gated surface of record: the `audio` module's backend
arrives via `audio`/`quad-snd`; logging integration via
`log`/`log-rs` (the crate root re-exports `::log as logging`);
serde support for the math types via `glam-serde`; backtrace
capture via `backtrace`. The scaffold selects NO optional features:
the game-loop template needs none of the gated surface, and a
feature lands only with its reason recorded (the estate feature
discipline).

## 7. Documented headless test route — there is none; the boundary

The 0.4.16 docs document no in-process or headless test route: the
only documented way to run macroquad code is the
`#[macroquad::main]` loop, which creates a window/GL context
through miniquad (§2), and `next_frame` blocks on that context.
The estate headless boundary for this framework is therefore named
exactly: **window creation is the headless limit.** The surface
gate is (a) the compile gate — the full `#[macroquad::main]` entry,
`window_conf`, and the draw path compile and link — plus (b)
core-driven step tests: the per-frame state transition is factored
as a surface method whose only effect is a call into the
framework-free core (`World::step_frame`), and the tests drive that
method directly, asserting on core state. No test opens the loop,
creates a window, or touches a GL context. (Grounding: attr.main +
window module pages above; no test/testing page exists in the
0.4.16 docs' module list, crate root.)

## 8. Core/surface split notes

- Surface-only (macroquad-owned): the `#[macroquad::main]` entry
  and `window_conf() -> Conf`, the frame loop, all `draw_*` calls,
  `clear_background`, `screen_width`/`screen_height`, input
  polling, and `get_frame_time`. Anything that names a macroquad
  type lives here.
- Core (framework-free): the game state itself — entities, their
  validated spawn parameters, the per-frame transition
  (integrate velocity, age, cull), capacity bounds, and the typed
  error for rejected spawns. The core takes plain data (a frame
  delta as `f32` seconds, validated at the boundary) and never
  imports macroquad, so the whole simulation is unit-testable in
  plain `cargo test` — which is what makes §7's step tests a real
  gate rather than a formality.
- The seam: the surface's `step_frame(dt)` method is the only
  bridge — the loop calls it with `get_frame_time()`, the tests
  call it with fixed deltas; drawing reads core state through
  core getters and mutates nothing.

## 9. Pitfalls (digest level)

- **Testing the loop** — a test that calls the `#[macroquad::main]`
  entry or any `draw_*`/`window` function needs a GL context and
  will fail or hang headless. Catch: §7's factored step method.
- **`Conf` confusion** — there are two `Conf` types:
  `macroquad::conf::Conf` (returned by `window_conf`) wraps
  `miniquad::Conf` in its `miniquad_conf` field; window title/size
  live on the inner one. (conf Struct Conf, Fields.)
- **Feature surprise** — `default` enables nothing; audio/logging
  code written from examples that assume those features fails to
  compile until the feature is named. (§6.)
- **Prelude glob in library code** — the docs' example glob-imports
  the prelude in a binary; in the estate surface LIBRARY the
  template imports explicitly per module (Tiger Style), keeping the
  glob for the binary's example-shaped code only where it aids the
  documented shape — this template imports explicitly throughout.
- **Unbounded entity growth** — the framework imposes no bound on
  your state; a spawn-per-frame loop grows without limit. Catch:
  the core's capacity bound is a typed error, not a panic.
