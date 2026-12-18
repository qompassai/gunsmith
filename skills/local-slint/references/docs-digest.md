# Slint 1.19.1 — docs digest

Version-pinned digest of the official Slint documentation, authored
2026-12-12 for the Rust framework templates programme (P1). Every claim
cites the official page it was digested from (URL + section). Sources are
official only: slint.dev/docs, docs.slint.dev, docs.rs. Census of record:
`~/workspace/rust-framework-templates-20261212/CENSUS.md` row 1 — Slint
1.19.1, `"max_stable_version": "1.19.1"`, licence
`"GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0"`.

## 1. The `.slint` language essentials

- A `.slint` file holds one or several components; a component contains a
  tree of elements, can be named and re-used as an element, and the
  outermost element is reachable as `root`, the current as `self`, the
  parent as `parent`. Identifiers may contain letters, digits, `_` and
  `-`. (https://slint.dev/docs — The .slint language reference, sections
  ".slint files" and "Identifiers"; the reference text is also carried at
  https://docs.rs/crate/slint/0.3.3/source/docs/langref.md — same sections.
  The modern declaration form is `export component Name inherits Window { … }`;
  the legacy `Name := Window { … }` form remains valid — language
  reference, "Legacy syntax".)
- Properties: built-in elements carry common properties (colour,
  dimensions); a property assignment is a *binding* — the expression is
  automatically re-evaluated when any property it depends on changes.
  Custom properties are declared `property <type> name;` with an optional
  default and an access qualifier: `private` (component-internal, the
  default for declared properties inside a component body per the guide),
  `in`, `out`, `in-out`. Two-way bindings use `<=>`.
  (https://slint.dev/docs — language reference, "Properties" and
  "Bindings" / "Two-way Bindings"; https://docs.slint.dev/latest/docs/slint/guide/development/custom-controls/
  — "Custom Controls", the counter example: `in-out property <int> counter: 0;`,
  bindings re-computed when `counter` changes.)
- Callbacks: an element's callback is handled with `handler => { … }`;
  a component can alias a child callback as its own with
  `callback button-pressed <=> button.clicked;`. The root element of the
  main component exposes all non-`private` properties and callbacks to
  native code; in native code `-` in identifiers becomes `_`.
  (https://docs.slint.dev/latest/docs/slint/guide/development/custom-controls/
  — "React to a Button Click in Native Code".)
- States, animations, and models: binding expressions can be grouped
  into named states with conditions; animations can be declared on
  properties and states; data structures and models defined in `.slint`
  are accessible from programming languages.
  (https://slint.dev/docs — language reference, overview list.)

## 2. The Rust API surface

- The `slint` crate is "the main entry point for embedding user
  interfaces designed with Slint in Rust programs". There are three ways
  to include a design: inline in the `slint::slint!` macro; in external
  files compiled with `build.rs`; or loaded dynamically at run time via
  the interpreter API. With the first two, markup is translated to Rust
  code and each component becomes a Rust struct.
  (https://docs.slint.dev/latest/docs/rust/slint/ — crate documentation,
  "How to use this crate".)
- Generated code: an exported component that inherits `Window` or
  `Dialog` is mapped to a Rust struct of the same name, re-exported at
  the `include_modules!` / `slint!` macro location. It is instantiated
  with `fn new() -> Self`; `ComponentHandle` provides `clone_strong`,
  `as_weak`, and `global<T: Global<Self>>()`. For each root property:
  `set_<name>` / `get_<name>`. For each root callback:
  `invoke_<name>` and `on_<name>(callback: impl Fn(…) + 'static)`. For
  each public function: `invoke_<name>(…)`. Dashes in names become
  underscores. The generated struct is a handle holding a strong
  reference (similar to `Rc`). Property type mapping includes
  `int → i32`, `float → f32`, `bool → bool`, `string → SharedString`.
  (https://docs.slint.dev/latest/docs/rust/slint/ — "Generated components"
  and the property-type mapping table.)
- Models: the `Model` trait provides data for repeater / `for` elements
  and `ListView`; a mutable model holds a `ModelNotify` and calls its
  notification functions when data changes. Array properties map to
  `ModelRc<T>` (an `Rc<dyn Model<Data = T>>`); `VecModel<T>` is the
  `Vec`-backed implementation with `push`, `row_data`, `set_row_data`
  (which notifies `row_changed`).
  (https://docs.rs/slint/1.5.1/slint/trait.Model.html — trait Model,
  VecModel example; the trait's shape is version-stable across the
  1.x line — the 1.19.1 API is the docs.slint.dev latest line above.)

## 3. Build integration (`slint-build`)

- External-file route: add a `build` assignment in `Cargo.toml` and the
  `slint-build` crate in `[build-dependencies]`; in `build.rs` call
  `slint_build::compile("ui/hello.slint")`; in `main.rs` invoke
  `slint::include_modules!();` to bring the generated components into
  scope.
  (https://docs.slint.dev/latest/docs/rust/slint/ — "The .slint code in
  external files is compiled with build.rs".)
- Estate pin discipline: both `slint` and `slint-build` are pinned
  `=1.19.1` in the scaffold (census version of record); the build script
  propagates compile failures with `expect` on the compile call — a
  `.slint` syntax error is a build failure, never a runtime surprise.

## 4. Core/surface split notes

- Framework-free core: all game state, rules, and deterministic stepping
  live in a crate that does not name Slint. The surface crate owns
  everything Slint-shaped: the `.slint` file, `build.rs`, the generated
  component handle, property writes (`set_<name>`), callback handlers
  (`on_<name>`), and model construction (`VecModel` / `ModelRc`).
- Callbacks are the surface→core direction (user intent enters as a
  callback, the handler mutates core state); properties are the
  core→surface direction (the handler re-reads core state and pushes it
  into properties after each mutation). Weak handles (`as_weak`) are the
  documented way for a callback closure to reach the component without a
  reference cycle (guide, "React to a Button Click in Native Code":
  `let recipe_weak = recipe.as_weak(); recipe.on_button_pressed(move || { let recipe = recipe_weak.upgrade() … })`).

## 5. Licence position

- Tri-licence (census row 1, quoted): Slint is offered under
  `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`.
  Coordinator ruling of record (programme RECORD.md): estate templates
  rely on **LicenseRef-Slint-Royalty-free-2.0**.
- What Royalty-free-2.0 requires, from the official licence text
  (https://docs.rs/crate/i-slint-backend-qt/1.7.2/source/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md
  — the licence file shipped in Slint's own crates; summarised in the
  project's FAQ at https://raw.githubusercontent.com/slint-ui/slint/master/FAQ.md,
  "Royalty-free license"):
  1. Grant: a world-wide, royalty-free, non-exclusive licence to use,
     reproduce, modify, display, perform, and distribute the Software
     **as part of a Desktop, Mobile, or Web Application** (§1).
  2. Attribution condition (§2): distribution as part of an Application
     requires either displaying the `AboutSlint` widget in the
     application, or displaying the Slint attribution badge on a public
     webpage (preferably where the binaries can be downloaded) where it
     can be easily found.
  3. Limitations (§3): no distributing the Software alone / not
     integrated into an Application (use GPLv3 for that); no use within
     Embedded Systems; no distributing an Application that exposes
     Slint's APIs in part or in total; no removing or altering licence
     notices in the source form.
  4. The licence does not restrict how the application itself is
     licensed (FAQ: "The license does not restrict users on how they
     license their application").
- Estate consequence: a game shell built on this template is a desktop /
  mobile application, inside the grant; the attribution duty (§2) is a
  ship-time checklist item for any distributed binary, recorded in the
  scaffold README.

## 6. Pitfalls (digest-level)

- Only exported components inheriting `Window`/`Dialog` map to an
  instantiable Rust struct — a non-exported helper component is
  `.slint`-internal only (docs.slint.dev rust crate docs, "Generated
  components").
- `-` vs `_`: equivalent inside `.slint`, but generated Rust names use
  `_` — a callback `tick-step` is `on_tick_step` in Rust
  (custom-controls guide).
- A mutable model that forgets `ModelNotify` calls shows stale rows:
  mutation without notification is not observed by the UI
  (trait Model documentation).
- The interpreter route loads designs at run time; the estate template
  uses the compiled route (`build.rs` + `include_modules!`) so designs
  are type-checked at build time (crate docs, "How to use this crate" —
  the three routes).
