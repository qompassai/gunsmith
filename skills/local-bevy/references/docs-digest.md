# Docs digest — Bevy 0.20.1 (version-pinned)

Digested 2026-12-13 from official sources only: the API docs at
https://docs.rs/bevy/0.20.1/bevy/ and the official learn site
https://bevy.org/learn/quick-start/getting-started/. Every claim cites
its page (URL + section). Census of record:
`~/workspace/rust-framework-templates-20261212/CENSUS.md` row 21 —
`bevy` 0.20.1 (`"max_stable_version": "0.20.1"`, crates.io API),
licence `"MIT OR Apache-2.0"`, stable release dated 2026-10-28.
docs.rs built the 0.20.1 API docs successfully (the crate page was
read firsthand by this lane), so the A6.4 fallback is not engaged.

## 1. What the framework is

- "Bevy is an open-source, modular game engine built in Rust, with a
  focus on developer productivity and performance" —
  https://docs.rs/bevy/0.20.1/bevy/ (crate root, opening).
- "The `bevy` crate is a container crate that makes it easier to
  consume Bevy subcrates"; each root module except the prelude is a
  crates.io crate named with the `bevy_` prefix (`app` -> `bevy_app`,
  `ecs` -> bevy_ecs, `time` -> bevy_time) — same page ("This Crate").
- The official learn site's first step is a plain Rust project plus
  the dependency: "After making a new Rust project … `cargo add bevy`"
  — https://bevy.org/learn/quick-start/getting-started/
  ("Installing Bevy"). OS-specific dependencies are needed only
  "when we want to interact with different parts of our system, like
  creating application windows, playing audio, or reading input" —
  same page. A headless app needs none of them.

## 2. Core types, traits, and entry points

- The minimal app of record: `App::new().add_systems(Update,
  hello_world_system).run()`, where a system is a plain function —
  https://docs.rs/bevy/0.20.1/bevy/ (crate root, "Example").
- `App` (module `app`, crate `bevy_app`) is the builder/entry point:
  plugins are added with `add_plugins`, resources with
  `insert_resource`, systems with `add_systems(schedule, systems)`,
  and the app is driven either by `run()` (hands control to the
  schedule runner) or by counted `update()` calls — same page
  (Example + module list: `app` "is about everything concerning the
  highest-level, application layer of a Bevy app").
- `Plugin` / plugin groups: `DefaultPlugins` "will add all the
  default plugins for a Bevy application" and `MinimalPlugins`
  "will add the minimal plugins for a Bevy application" — same page
  (crate root, closing plugin-group list). Grouping related systems
  and resources behind one `Plugin` impl is the documented way to
  structure an app feature.
- ECS (module `ecs`, crate bevy_ecs): per-entity data is a
  `#[derive(Component)]` type; one-of-a-kind app data is a
  `#[derive(Resource)]` type held in the `World`; systems are plain
  functions whose parameters declare their access (`Res<T>` /
  `ResMut<T>`, `Query<D, F>`, `Commands`) — same page (module list:
  `ecs` "Bevy ECS") and the crate-root Example (a system is an
  ordinary `fn`).
- Schedules: `Startup` runs once at the first update; `Update` runs
  every update — same page (Example uses `Update`).
- `World` access from outside a system: `app.world()` /
  `app.world_mut()` give the ECS world for spawning and for
  assertions in tests — the headless route in §5.

## 3. The idiomatic bootstrap / app shape

- Full game: `App::new().add_plugins(DefaultPlugins).add_systems(...)
  .run()` — the crate-root Example shape with the default plugin
  group (§2). `DefaultPlugins` pulls the windowing/render stack
  (the `default_platform` + renderer collections, §6).
- Headless app (this template): `App::new()
  .add_plugins(MinimalPlugins).add_plugins(<feature plugin>)
  .insert_resource(...)` and then counted `app.update()` calls
  instead of `run()` — `MinimalPlugins` is the documented minimal
  plugin group (§2), and the learn site confirms no OS dependencies
  are needed without windows/audio/input (§1).
- Feature structure: one `Plugin` per feature area; the plugin's
  `build(&self, app: &mut App)` inserts its resources and adds its
  systems. Domain state that is not ECS data lives behind a
  `Resource` wrapper.

## 4. The component / app model

- Data is split three ways: Components on entities (per-entity
  data), Resources in the world (single-instance data), and systems
  (plain functions) that transform both through declared parameters
  (`Query`, `Res`/`ResMut`, `Commands` for deferred structural
  changes such as spawning) — §2 citations.
- Change is schedule-driven: a system added to `Update` runs once
  per `app.update()`; a system added to `Startup` runs on the first
  update only — §2 citations.
- This template's sync system follows the model exactly: it reads
  the core store held in a Resource, and uses `Commands` to spawn
  one entity per not-yet-spawned item, carrying two Components
  (`SceneItemId`, `SceneItemName`).

## 5. The documented headless test route

- Build the app with `MinimalPlugins` (the minimal plugin group,
  §2 — task pool, frame count, time, and the schedule runner; no
  window, no renderer), add the feature plugin, insert the test
  resources, then call `app.update()` a counted number of times and
  assert on the resulting world state through `app.world()` queries
  — composed from the crate-root plugin-group list and the module
  docs (§2). No window is opened and no GPU is touched; the route
  runs under plain `cargo test`.
- Determinism note: assertions count updates, not wall-clock time;
  the template's systems do not read the clock, so N updates always
  produce the same world state.

## 6. Feature graph (A2.5) — what is feature-gated

All citations: https://docs.rs/bevy/0.20.1/bevy/ ("Cargo Features").

- Profiles (high-level groups, "to be paired with
  `default-features = false`"): `default` (= 2d + 3d + ui + audio),
  `2d`, `3d`, `ui`.
- Collections (mid-level groups): `dev`, `audio`,
  `audio-all-formats`, `scene`, `picking`, `default_app`,
  `default_platform`, `common_api`, `2d_api`, `2d_bevy_render`,
  `3d_api`, `3d_bevy_render`, `ui_api`, `ui_bevy_render`,
  `default_no_std`.
- `default_app` — "The core pieces that most apps need … also useful
  as a baseline feature set for scenarios like headless apps that
  require no rendering (ex: command line tools, servers, etc)".
  Feature set: `async_executor`, `bevy_asset`, `bevy_log`,
  `bevy_state`, `reflect_auto_register`.
- `default_platform` — the windowing/input/OS set: `std`,
  `bevy_gilrs`, `bevy_winit`, `bevy_clipboard`, `default_font`,
  `multi_threaded`, `webgl2`, `x11`, `wayland`, `custom_cursor`,
  `sysinfo_plugin`. This is the collection that pulls the X11 /
  Wayland / gamepad system libraries; the headless set excludes it.
- Individual flags gate whole subsystems, e.g. `bevy_render`
  ("Provides rendering functionality"), `bevy_winit` ("winit window
  and input backend"), `bevy_window`, `bevy_audio`, `bevy_gltf`,
  `bevy_pbr`, `bevy_ui`, `bevy_scene`, `x11`, `wayland` — the full
  sorted flag list is on the cited page.
- **The scaffold's chosen set:** `default-features = false`,
  `features = ["default_app"]` — the documented headless baseline
  (§ above). It keeps the app/ECS/time machinery the template's
  systems use and excludes every renderer, windowing, audio, and
  platform flag, so no X11/Wayland/alsa/udev system library is
  needed to build or test it.

## 7. The error model

- Bevy systems do not return `Result` in the documented shape: a
  system is a plain `fn` (§2, Example). Expected domain failures
  therefore belong outside the system signature — this template's
  core crate validates and returns typed errors, and the surface
  only inserts already-validated data into its Resource, so a
  system never has to signal a domain failure.
- Framework misuse (conflicting system parameters, a missing
  resource) is reported by Bevy as a panic when the schedule first
  runs — the failure is loud and immediate, never a silent wrong
  result; the headless tests exercise the schedules so such a panic
  fails the gate.

## 8. Core/surface split notes

- Core (framework-free): the domain store — validated names,
  capacity, duplicate detection, typed errors, deterministic
  ordering. It names no Bevy type; its `[dependencies]` section is
  empty (mechanical grep gate).
- Surface (Bevy-owned, the only crate depending on `bevy`): the
  `Resource` wrapper around the core store, the two item
  Components, the sync system, the `Plugin` that wires them, and a
  `main` that drives a headless app by counted updates.

## 9. Pitfalls (digest level)

- **Default features by accident** — writing `bevy = "0.20.1"`
  without `default-features = false` pulls the full 2d+3d+ui+audio
  profile and the platform collection (§6): a very large tree plus
  system libraries. Catch: the pin line carries the feature set
  explicitly and the README repeats it.
- **`run()` in a test** — `run()` hands control to the schedule
  runner and does not return on the test's schedule. Catch: tests
  use counted `update()` calls (§5).
- **Validation inside a system** — systems return nothing (§7); a
  system that must reject input has nowhere to put the error.
  Catch: validate in the core, insert validated data only.
- **Broad entity queries matching resources** — query for the
  template's own marker Components, never "all entities", when
  counting spawned items in tests.
