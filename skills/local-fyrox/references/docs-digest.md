# Docs digest — Fyrox 1.0.1 (version-pinned)

Digested 2026-12-13 from official sources only: the API docs at
https://docs.rs/fyrox/1.0.1 and the project site https://fyrox.rs.
Every claim cites its page (URL + section). Census of record:
`~/workspace/rust-framework-templates-20261212/CENSUS.md` row 23 —
`fyrox` 1.0.1 (`"max_stable_version": "1.0.1"`, crates.io API),
licence `"MIT"`, stable release dated 2026-03-28.

## 1. What the framework is

- "3D/2D Game Engine" — https://docs.rs/fyrox/1.0.1/fyrox/ (crate root).
- "Feature-rich Game Engine Written in Rust" with editor, hot
  reloading, first-class 2D/3D, PBR renderer, audio, 2D/3D physics,
  UI, animation, multiplatform targets, plugins & scripting, and a
  scene graph — https://fyrox.rs (Features list).

## 2. Core types, traits, and entry points

- `Scene` — a container for graph nodes, animations and physics;
  its public `graph: Graph` field is "main container for all scene
  nodes. It calculates global transforms for nodes, updates them" —
  https://docs.rs/fyrox/1.0.1/fyrox/scene/ (module docs) and
  https://docs.rs/fyrox/1.0.1/fyrox/scene/struct.Scene.html (struct
  docs). `Scene::new()` "Creates new scene with single root node"
  and differs from `Default` (empty graph) — same page.
- `Graph` — the hierarchical scene graph; each node has zero to one
  parent and any children; it owns physics worlds, a sound context,
  and an event broadcaster —
  https://docs.rs/fyrox/1.0.1/fyrox/scene/graph/struct.Graph.html
  and https://docs.rs/fyrox/1.0.1/fyrox/scene/graph/ (module docs).
  Documented construction: `PivotBuilder::new(BaseBuilder::new())
  .build(&mut graph)` returns a node handle; `graph.add_node(
  Node::new(Pivot::default()))` is the direct route — same page
  (multi-borrow and capacity examples).
- `BaseBuilder` — "Base node builder allows you to create nodes in
  declarative manner", with `with_name` ("Sets desired name"),
  visibility, local transform, enabled flag, children, tag, and
  script setters —
  https://docs.rs/fyrox/1.0.1/fyrox/scene/base/struct.BaseBuilder.html.
- `PivotBuilder` — "Allows you to create pivot node in declarative
  manner"; `build` creates the node, `build(&mut graph)` creates it
  and adds it to the graph —
  https://docs.rs/fyrox/1.0.1/fyrox/scene/pivot/struct.PivotBuilder.html.
- Node removal: the graph "Destroys the node and its children
  recursively. Scripts of the destroyed nodes will be removed in
  the next update tick" (the `remove_node` entry) —
  https://docs.rs/fyrox/1.0.1/fyrox/scene/graph/struct.Graph.html.
  Graph access is by `Handle<Node>`; `try_get` returns a Result and
  `graph[handle]` indexes — same page.
- `Plugin` — "Plugin is a convenient interface that allow you to
  extend engine's functionality"; the trait bounds are
  `PluginAsAny + Visit + Reflect`, all 13 methods have default
  implementations, and a plugin type is normally written
  `#[derive(Default, Visit, Reflect, Debug)] #[reflect(non_cloneable)]` —
  https://docs.rs/fyrox/1.0.1/fyrox/plugin/trait.Plugin.html.
- `Executor` — "a small wrapper that manages plugins and scripts
  for your game"; `add_plugin` registers a plugin (enabled only on
  `Executor::run`), and `run` "starts your game" —
  https://docs.rs/fyrox/1.0.1/fyrox/engine/executor/struct.Executor.html.
- `Engine` — "container for all subsystems (renderer, ui, sound,
  resource manager). It also creates a window and an OpenGL
  context" — https://docs.rs/fyrox/1.0.1/fyrox/ (engine module).

## 3. The idiomatic bootstrap / app shape

- A game is a plugin: derive `Visit + Reflect + Debug + Default`
  on a struct, implement `Plugin` (typically `register`, `init`,
  `update`), add it to an `Executor` with `add_plugin`, and call
  `Executor::run` —
  https://docs.rs/fyrox/1.0.1/fyrox/plugin/trait.Plugin.html
  (trait example) and the Executor page above (`add_plugin`,
  `run`).
- `Plugin::register` "is called when the plugin constructor was
  just registered in the engine. The main use of this method is to
  register scripts and custom scene graph nodes in
  SerializationContext"; `init` initializes the plugin; `update`
  "Updates the plugin internals at fixed rate" — Plugin page
  (method docs).
- `PluginContext` gives a plugin `scenes: &mut SceneContainer`,
  the resource manager, the UI container, the renderer, and
  `load_scene`/`load_ui` helpers — Plugin page (Error Handling
  example uses `context.scenes.try_get(handle)?` then
  `scene.graph.try_get(node)?`).

## 4. The scene / graph model (the template's surface)

- A `Scene` is built programmatically without any engine instance:
  `Scene::new()`, then builders such as
  `MeshBuilder::new(BaseBuilder::new()).build(&mut scene.graph)`
  in the Scene page's own serialization example —
  https://docs.rs/fyrox/1.0.1/fyrox/scene/struct.Scene.html.
- `Scene::update` "Performs single update tick with given delta
  time from last frame. Internally it updates physics, animations,
  and each graph node. In most cases there is no need to call it
  directly, engine automatically updates all available scenes" —
  same page. Its 1.0.1 signature (measured against the published
  crate source and a compiled probe, this lane) is
  `update(frame_size: Vector2<f32>, dt: f32, switches:
  GraphUpdateSwitches)`. Calling it directly is exactly the
  headless route.
- `Graph::update_hierarchical_data` / `update_hierarchical_data_for`
  calculate local/global transforms and visibility down the tree —
  Graph page.
- `Scene.enabled` (default true) selects which scenes the engine
  updates/renders — a scene-manager mechanism — Scene page.

## 5. The documented headless test route

- No engine, window, or graphics context is needed for the
  scene-graph level: `Scene::new()` + builder `build(&mut
  scene.graph)` + `Scene::update(dt)` are plain data operations
  (Scene and Graph pages above). The template's tests construct a
  scene, add/remove pivot nodes mirroring the core store, run one
  update tick (`Scene::update(frame_size, dt, switches)`), and
  assert on node names and graph node count.
- The engine-level headless alternative also exists: "To run the
  engine in headless mode, pass `None` to the `event_loop`
  argument" of `Executor::from_params` / `Executor::new` —
  Executor page. The template does NOT use it: the scene-graph
  route is smaller and needs no graphics context at all.
- Headless boundary (named per the brief): steps that DO require a
  running engine instance are plugin lifecycle dispatch
  (`Executor::run` enables plugins), rendering, and graphics
  context initialization (`Engine::initialize_graphics_context`
  fails without a platform graphics context — Executor page). The
  template's plugin-shaped controller therefore implements its
  sync logic as inherent methods the tests call directly, and
  implements `Plugin` itself only for the trait-shape proof
  (construction + `register` default), never dispatching it
  through an `Executor` in tests.

## 6. The error model

- Plugin methods return `GameResult` — "a simple wrapper over
  `Result<(), GameError>`"; "There are a number of errors that can
  be automatically handled via `?` operator. All supported error
  types listed in `error::GameError` enum" —
  https://docs.rs/fyrox/1.0.1/fyrox/plugin/trait.Plugin.html
  (Error Handling). `on_game_error` returns `true` when the plugin
  handled an error (suppressing logging), `false` by default —
  same page.
- Graph borrowing is fallible: `SceneContainer::try_get` and
  `Graph::try_get` return Results (invalid/stale handles are
  errors, not panics, on the `try_` route) — Plugin page example
  and Graph page.

## 7. Feature graph (A2.5)

From https://docs.rs/crate/fyrox/1.0.1/features : fyrox 1.0.1 has
4 feature flags, 1 enabled by default:

- `default` = [`fyrox-impl`]
- `fyrox-impl` (default) — `dep:fyrox-impl`, the statically linked
  engine implementation; this is the template's route.
- `dylib` — selects `fyrox-dylib`, the dynamically linked engine
  (hot-reloadable plugin ABI).
- `fyrox-dylib` — `dep:fyrox-dylib`.
- `mesh_analysis` — enables `fyrox-dylib/mesh_analysis` and
  `fyrox-impl/mesh_analysis`.

The scaffold selects NO optional features: `fyrox = "=1.0.1"`
with default features (the `fyrox-impl` route). The `dylib` route
is deliberately not used — dynamic plugins are a different
linking model and the template's plugin-shaped controller is a
static plugin shape.

## 8. Core/surface split notes

- Framework-free core: the domain store (validated, bounded,
  typed errors) names no Fyrox type; it is the source of truth for
  which scene items exist.
- Surface-only: `Scene`/`Graph`/builders/`Handle<Node>` and the
  `Plugin` implementation. The surface mirrors the core store
  into a scene: one named pivot node per core item under the
  scene root, reconciled by a sync method (add missing, remove
  stale), so the graph is a projection, never a second truth.

## 9. Pitfalls (digest level)

- `Scene::default()` is NOT `Scene::new()`: default has an empty
  graph with no root node (Scene page). Builders attach to the
  root returned by `Scene::new()`'s graph.
- Plugin derive set is load-bearing: a `Plugin` impl without
  `Visit + Reflect` (and the `PluginAsAny` blanket machinery) does
  not satisfy the trait bounds (Plugin page).
- Older Fyrox examples (pre-1.0) use a different `Plugin`
  signature (`GameResult` alias, `on_deinit(context)` returning
  unit, `ControlFlow` in `update`); 1.0.1's methods return
  `Result<(), GameError>` and `update` takes only
  `&mut PluginContext` — check snippets against the pinned docs.
- `SceneGraph::is_valid_handle` is generic over the node variant
  and its type parameter does not infer from a `Handle<Node>`
  argument (a compiled probe in this lane failed E0308 expecting
  `Handle<Pivot>`); validity checks in the template use
  `graph.try_get(handle).is_ok()` instead — same probe proved
  `Scene::new` root resolution, `PivotBuilder::build_node` +
  `SceneGraph::add_node`, `Node::name()`, `Scene::update`, and
  `SceneGraph::remove_node` (node count 2 → 1, removed handle's
  `try_get` errors).
- System libraries: the full engine build links graphics/audio
  system libraries on Linux (the engine creates an OpenGL context
  and owns a sound subsystem — crate root, engine module). A
  missing system library is an environmental finding, never a
  template defect.
