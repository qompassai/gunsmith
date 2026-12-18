---
name: local-fyrox
description: >-
  Work on Fyrox 1.0.1 game scenes in the estate shape: a
  framework-free core crate holding the domain store, and a surface
  crate that alone pins fyrox at =1.0.1, owns a Fyrox Scene whose
  node graph mirrors the core store, and carries a plugin-shaped
  controller implementing the documented Plugin trait over the
  store, exercised headlessly at scene-graph level (Scene::new,
  builders, Scene::update — no engine window) in tests. Covers
  the Scene/Graph model, the Plugin trait shape and its derive
  bounds, the Executor bootstrap, the feature graph (default
  fyrox-impl route; dylib not used), and checked procedures for
  creating a game scene from the ardor scaffold / wannier cell,
  adding a surface unit, and upgrading the pinned version. Use
  when writing or reviewing a Fyrox scene, a Graph, a Plugin, or
  a scene node builder. Trigger keywords: fyrox, Scene, Graph,
  Plugin, PivotBuilder, BaseBuilder, game-scene, Executor.
metadata:
  origin_lane: rust-framework-templates-w4-fyrox-20261213
  content_label: sfw
---

# Fyrox — the estate game-scene shape (core/surface, headless-tested)

One job: every Fyrox surface in this estate keeps the same shape —
domain logic in a framework-free core crate that never names
Fyrox, and all Fyrox contact (the `Scene`, its `Graph`, node
builders, node handles, the `Plugin` impl) in one surface crate
pinned to the census version — so the core tests anywhere, the
scene graph is built and updated headlessly in plain `cargo test`
with no engine window, and a Fyrox upgrade is one pinned-version
event, never a treasure hunt.

Authored 2026-12-13 by the Rust framework templates programme, wave
W4 (the Fyrox lane; record:
`~/workspace/rust-framework-templates-20261212/W4-Fyrox-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 23 — fyrox, version of record **1.0.1**
(`"max_stable_version": "1.0.1"`, crates.io API), licence
`"MIT"`. Docs digested from official sources only
(https://docs.rs/fyrox at 1.0.1, https://fyrox.rs) into
`references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/fyrox/game-scene` (wannier repo), boudoir
link-record id `fw-fyrox` (`catalogue/templates/fw-fyrox.json`),
ardor scaffold `ardor/scaffolds/fyrox-game-scene/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (1.0.1) digest
  of the official Fyrox docs: core types and entry points (Scene,
  Graph, builders, Plugin, Executor), the idiomatic plugin
  bootstrap, the scene/graph model, the documented headless
  scene-graph test route and its engine boundary, the error model
  (GameResult / GameError, try_get), the full feature graph the
  scaffold's feature set is chosen against, the core/surface split
  notes, and digest-level pitfalls — every claim cited to its
  official page (URL + section).

## The shape of record

- **Pin:** `fyrox = "=1.0.1"` in the surface crate only, with the
  census citation in the crate doc and README; default features
  only (the `fyrox-impl` static route — fyrox 1.0.1 has 4 flags:
  default/fyrox-impl on, `dylib` and `mesh_analysis` off and
  deliberately unused). Edition 2024 in every crate;
  `license = "Apache-2.0"` in every estate package; toolchain pin
  `rust-toolchain.toml` = estate pin nightly-2026-09-25.
- **Workspace shape:** `fyrox-game-scene/` — a Cargo workspace
  with `crates/<name>-core` (framework-free: a validated, bounded
  in-memory item store with typed errors, unit + adversarial
  tests; its `Cargo.toml` dependency list contains no fyrox
  crate — a mechanical grep gate) and `crates/<name>-surface`
  (Fyrox-owned: a `GameScene` holding a `fyrox::scene::Scene`,
  and a `SceneController` plugin-shaped type over the core store;
  a `main.rs` showing the Executor bootstrap, never run in tests).
- **Scene discipline:** the scene is a projection of the core
  store — one named pivot node per core item, built with
  `PivotBuilder::new(BaseBuilder::new().with_name(name))` into
  `scene.graph`, reconciled by one sync method (add missing nodes,
  remove stale nodes via the graph's remove route). Node handles
  (`Handle<Node>`) live only in the surface's mirror map; the core
  knows item ids and names only.
- **Plugin discipline:** the controller derives
  `Default, Visit, Reflect, Debug` with `#[reflect(non_cloneable)]`
  and implements `Plugin` — the documented derive/bounds set.
  Its sync logic is factored into inherent methods the headless
  tests call directly; `Plugin::update` delegates to the same
  sync when an engine drives it.
- **Headless gate discipline:** tests build `Scene::new()` (NOT
  `Scene::default()` — the default graph has no root), sync nodes
  from the store, run `scene.update(1.0/60.0)`-style ticks via the
  controller, and assert on node names, graph node count, and
  handle validity after add/remove. No window, no GPU, no
  `Executor::run`, no graphics context — those are the named
  headless boundary (digest §5).

## Checked procedures

### Create a game scene from the scaffold

1. Copy `ardor/scaffolds/fyrox-game-scene/` (or render the wannier
   cell `cells/rust/templates/fyrox/game-scene` with
   `wannier copy --defaults`) to the new project's home; rename
   the crates if needed, keeping the `-core` / `-surface` split.
2. State the domain in the core crate first (types, validation,
   bounded store, typed errors) with its tests; the core must
   build and test with no fyrox present:
   `cargo test --locked -p <name>-core`.
3. Author the scene in the surface: the `GameScene` projection
   (sync from the store) and the `SceneController` plugin shape.
4. Wire the entry point: `main.rs` builds an `Executor`, calls
   `add_plugin` with the controller, and runs it — the documented
   bootstrap; tests never call it.
5. Run the full gate: `cargo build --locked` + `cargo test --locked`
   for both crates (on primo: under the heavy broker, cargo/test
   class, declared peak 12 GiB).

### Add a surface unit (a new shown value or interaction)

1. If the value or mutation is domain logic, add it to the core
   first, with a test (a shown value is a core getter; a mutation
   is a validated core operation returning the typed error).
2. Add the scene side in the surface: extend the sync/projection
   so the new core state appears as node state; a mutation goes
   through a factored inherent controller method (never validation
   logic inline in a `Plugin` method body beyond delegation).
3. Extend the headless test: sync, run an update tick, assert the
   new node state (and that a rejected core input leaves the
   graph unchanged).
4. Rebuild `--locked` and re-run the full gate.

### Upgrade the framework version

1. Re-run the census method for `fyrox` (crates.io API
   `max_stable_version` + the matching version object's
   `license`); file the delta against CENSUS.md row 23 — never
   bump silently.
2. Read the new version's docs for the Scene/Graph/Plugin surface
   first (the pre-1.0 → 1.0 Plugin signature change is the shape
   of break to expect); change the pin to the new `=<version>`,
   regenerate `Cargo.lock`, and commit the lockfile with the pin.
3. Re-run the full build+test gate and the theodolite validation
   of the template Rust; record the upgrade in the scaffold
   README's census citation and in this skill's shape section in
   the same act.

## Pitfalls / failure catalogue

- **Fyrox leaks into the core crate** — a `fyrox::` type in core
  state makes the core untestable without the engine and
  un-reusable. Catch: the grep gate on the core crate's
  `Cargo.toml` (no `fyrox` dependency) plus
  `cargo test -p <name>-core`.
- **`Scene::default()` used as a scene** — its graph is empty with
  no root node; builders and updates behave differently than on
  `Scene::new()`. Catch: the surface constructs scenes only via
  `Scene::new()`; a test asserts the root exists.
- **Pre-1.0 Plugin snippets** — older examples return a
  `GameResult` alias type and pass `ControlFlow` to `update`;
  1.0.1 returns `Result<(), GameError>` and `update` takes only
  `&mut PluginContext`. Catch: check any copied snippet against
  the pinned Plugin page (digest §3/§9).
- **Missing Plugin derives** — `Plugin: PluginAsAny + Visit +
  Reflect`; a controller without the derive set does not compile
  as a plugin. Catch: the surface carries a compile-time proof
  (a generic bound check over the controller type) in its tests.
- **`SceneGraph::is_valid_handle` inference trap** — the method
  is generic over the node variant and does not infer from a
  `Handle<Node>` (probe-proven E0308 expecting `Handle<Pivot>`).
  Catch: validity is `graph.try_get(handle).is_ok()` in this
  template; `GameResult` lives at `fyrox::plugin::error`, not
  `fyrox::error`.
- **Stale handles after removal** — removing a node invalidates
  its handle; keeping it in the mirror map makes the next sync
  borrow a dead node. Catch: sync removes the map entry in the
  same act as the graph removal; tests assert `try_get` fails
  for a removed handle.
- **Engine route in tests** — `Executor::run` / graphics context
  init need a window/platform context and hang or fail headless.
  Catch: tests stay at scene-graph level (digest §5 boundary);
  `main.rs` is compile-checked only.
- **Feature creep** — enabling `dylib` changes the linking model
  (dynamic engine, hot-reload ABI). Catch: the feature set is
  chosen against the digest's feature graph; a new feature lands
  with its reason in the README.
- **System libraries** — the full engine build links graphics /
  audio system libraries on Linux; a missing one is an
  environmental finding with the exact boundary named, never
  cured by a system install in a template lane.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output. The test count includes the surface
  headless tests driving the scene through the graph-level route.
- Core purity: grep of the core crate's `Cargo.toml`
  `[dependencies]` section for `fyrox` — zero hits.
- Theodolite: zero error diagnostics over every template Rust file
  (scaffold + rendered wannier payload), planted-error control
  caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail control
  TRIPPED.
- Boudoir: enrolment of `fw-fyrox` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "fyrox" returns
  `local-fyrox`.
