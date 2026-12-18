---
name: local-bevy
description: >-
  Work on Bevy 0.20.1 game scenes in the estate shape: a framework-free core
  crate holding the domain store, and a surface crate that alone pins bevy at
  =0.20.1 with a minimal headless feature set (default-features off,
  default_app collection), owns the Plugin, the Resource wrapping the core
  store, and systems that spawn/sync item entities, exercised headlessly
  through MinimalPlugins plus counted App::update() calls asserting on ECS
  world state. Covers ECS model (Component / Resource / system / schedule),
  Plugin app shape, error model (systems return nothing — validation lives in
  the core), feature graph the headless set is chosen against, and procedures
  for creating a scene from the ardor scaffold / wannier cell, adding a
  surface system, and upgrading the pinned version. Use when writing or
  reviewing a Bevy App, Plugin, system, Resource, or headless ECS test.
  Trigger keywords: bevy, ECS, App, Plugin, MinimalPlugins, Resource,
  Component, system, schedule, game-scene, headless.
metadata:
  origin_lane: rust-framework-templates-w4-bevy-20261213
  content_label: sfw
---

# Bevy — the estate game-scene shape (core/surface, headless-tested)

One job: every Bevy surface in this estate keeps the same shape —
domain logic in a framework-free core crate that never names Bevy,
and all Bevy contact (the `Plugin`, the `Resource` wrapper, the
Components, the systems) in one surface crate pinned to the census
version with a minimal headless feature set — so the core tests
anywhere, the scene syncs deterministically under counted
`app.update()` calls in plain `cargo test` with no window or GPU,
and a Bevy upgrade is one pinned-version event, never a treasure
hunt.

Authored 2026-12-13 by the Rust framework templates programme, wave
W4 (the Bevy lane; record:
`~/workspace/rust-framework-templates-20261212/W4-Bevy-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 21 — bevy, version of record **0.20.1**
(`"max_stable_version": "0.20.1"`, crates.io API), licence
`"MIT OR Apache-2.0"`. Docs digested from official sources only
(https://docs.rs/bevy/0.20.1/bevy/, https://bevy.org/learn) into
`references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/bevy/game-scene` (wannier repo), boudoir
link-record id `fw-bevy` (`catalogue/templates/fw-bevy.json`),
ardor scaffold `ardor/scaffolds/bevy-game-scene/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (0.20.1) digest
  of the official Bevy docs: core types and entry points, the
  idiomatic App/Plugin shape, the ECS model, the error model, the
  documented headless test route (MinimalPlugins + counted
  updates), the full feature graph the scaffold's headless feature
  set is chosen against (A2.5), the core/surface split notes, and
  digest-level pitfalls — every claim cited to its official page
  (URL + section).

## The shape of record

- **Pin:** `bevy = "=0.20.1"` in the surface crate only, with
  `default-features = false` and `features = ["default_app"]` —
  the documented headless baseline collection (digest §6) — and
  the census citation in the crate doc and README. No windowing,
  render, audio, or platform feature is enabled: the template
  builds and tests with no X11/Wayland/alsa/udev system library.
  Edition 2024 in every crate; `license = "Apache-2.0"` in every
  estate package; toolchain pin `rust-toolchain.toml` = estate pin
  nightly-2026-09-25.
- **Workspace shape:** `bevy-game-scene/` — a Cargo workspace with
  `crates/<name>-core` (framework-free: a validated, bounded
  in-memory item store with typed errors, unit + adversarial
  tests; its `Cargo.toml` dependency list contains no bevy crate —
  a mechanical grep gate) and `crates/<name>-surface` (Bevy-owned:
  the `GameScenePlugin`, the `StoreResource` wrapping the core
  store, the `SceneItemId`/`SceneItemName` components, and the
  sync system).
- **Scene discipline:** the sync system (in `Update`) reads the
  core store from its Resource and uses `Commands` to spawn one
  entity per not-yet-spawned item, tracked in a `SpawnedIds`
  resource. Validation never happens inside a system (systems
  return nothing): callers insert into the core store first and
  only validated items ever reach the world.
- **Headless gate discipline:** tests build
  `App::new()` + `MinimalPlugins` + the surface plugin, insert a
  pre-populated `StoreResource`, call `app.update()` a counted
  number of times, and assert on the world through
  `app.world()` queries over the marker components. No window, no
  renderer, no `run()`.

## Checked procedures

### Create a game scene from the scaffold

1. Copy `ardor/scaffolds/bevy-game-scene/` (or render the wannier
   cell `cells/rust/templates/bevy/game-scene` with
   `wannier copy --defaults`) to the new project's home; rename the
   crates if needed, keeping the `-core` / `-surface` split.
2. State the domain in the core crate first (types, validation,
   bounded store, typed errors) with its tests; the core must build
   and test with no Bevy present: `cargo test --locked -p <name>-core`.
3. Author the surface: components for per-entity data, a Resource
   wrapping the core store, systems as plain functions, and one
   `Plugin` whose `build` inserts resources and adds systems.
4. Wire the entry point: `main.rs` builds the App with
   `MinimalPlugins` + the plugin and drives it by counted updates
   (headless) — a windowed game swaps in `DefaultPlugins` and
   `run()` as a deliberate, recorded change.
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a surface unit (a new system or component)

1. If the behaviour is domain logic, add it to the core first, with
   a test (a shown value is a core getter; a mutation is a
   validated core operation returning the typed error).
2. Add the Bevy side in the surface: a component for new per-entity
   data, or a system function registered by the plugin in the
   schedule where it belongs (`Startup` for one-time setup,
   `Update` for per-frame sync).
3. Extend the headless test: build the app, run the counted
   updates, assert the new world state (and that a rejected core
   insert leaves the world unchanged).
4. Rebuild `--locked` and re-run the full gate.

### Upgrade the framework version

1. Re-run the census method for `bevy` (crates.io API
   `max_stable_version` + the matching version object's `license`);
   file the delta against CENSUS.md row 21 — never bump silently.
   Bevy breaks APIs between minor versions, so budget a migration
   read of the new docs' feature graph first.
2. Change the pin to the new `=<version>`, re-check the feature
   graph: confirm the headless collection still exists under the
   same name and still excludes the platform set; regenerate
   `Cargo.lock` and commit it with the pin change.
3. Re-run the full build+test gate and the theodolite validation;
   record the upgrade in the scaffold README's census citation and
   in this skill's shape section in the same act.

## Pitfalls / failure catalogue

- **Bevy leaks into the core crate** — a `bevy::` type in core
  state makes the core untestable without the engine. Catch: the
  grep gate on the core crate's `Cargo.toml` (no `bevy`
  dependency) plus `cargo test -p <name>-core`.
- **Default features by accident** — `bevy = "0.20.1"` without
  `default-features = false` pulls the full 2d+3d+ui+audio profile
  and the platform collection (X11/Wayland/gamepad system
  libraries, a very large tree). Catch: the pin line states the
  feature set explicitly; the digest §6 records the graph it was
  chosen against.
- **`run()` in tests or in the headless main** — `run()` hands
  control to the schedule runner and does not return on the
  caller's schedule. Catch: counted `app.update()` calls only.
- **Validation inside a system** — systems return nothing, so a
  rejection has nowhere to go and becomes a panic or a silent
  skip. Catch: validate in the core; systems consume validated
  data only.
- **Double-spawning on every update** — a sync system that does
  not track what it already spawned creates a new entity per item
  per frame. Catch: the `SpawnedIds` resource; the headless test
  runs several updates and asserts the exact entity count.
- **Counting entities with a broad query** — an unfiltered entity
  query can match more than the scene's items. Catch: query over
  the template's own marker components (`SceneItemId`).
- **Feature creep** — enabling `bevy_render`/`bevy_winit` "just in
  case" reintroduces the GPU/window stack and its system
  libraries. Catch: a new feature lands only with its reason in
  the README, against the digest's feature graph.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output.
- Core framework-free grep gate: the core crate's `[dependencies]`
  section contains no `bevy` entry.
- Theodolite: zero error diagnostics over every template Rust
  file (scaffold + rendered wannier payload), planted-error
  control caught at the exact line, producer-presence evidence,
  caveat recorded verbatim.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify` on a fresh render via the
  `//` copy route; freeze must-fail control TRIPPED.
- Boudoir: catalogue validation PASS; wrong-hash refusal control
  TRIPPED on a scratch copy.
- Skill discoverability: `muse.skill_search` for "bevy" returns
  `local-bevy`.
- Gunsmith / bespoke annotation census: NOT-APPLICABLE — this set
  ships no MCP surface.
