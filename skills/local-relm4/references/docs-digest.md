# Relm4 0.11.0 — docs digest

The version-pinned digest of the official Relm4 docs for the estate
template set. Every claim cites the official page it was digested
from (URL + section). Sources: the Relm4 book (https://relm4.org,
book/stable) and the docs.rs crate page for `relm4` 0.11.0. Census
of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 17 — `relm4` 0.11.0, `"max_stable_version": "0.11.0"`,
`"license": "Apache-2.0 OR MIT"`, stable release dated 2026-04-08.

A note on the docs.rs build: docs.rs **failed to build** the
`relm4-0.11.0` API docs (the crate page states "docs.rs failed to
build relm4-0.11.0" and links its build logs) — so the per-item API
reference for exactly 0.11.0 is not readable on docs.rs; the crate
page still carries the README (feature table, counter example,
licence) and the book at relm4.org/book/stable is the readable
API-shape source of record for this digest. Recorded as a
docs-source fact, not filled in from memory.
— https://docs.rs/relm4/0.11.0/relm4/ (crate page, header)

## What Relm4 is

- "An idiomatic GUI library inspired by Elm and based on gtk4-rs";
  "a new version of relm that's built from scratch and is compatible
  with GTK4 and libadwaita". Relm4 depends on GTK4 (system library;
  install route via gtk-rs.org).
  — https://docs.rs/relm4/0.11.0/relm4/ (§ Dependencies, intro)
- Minimum Rust version 1.93 (crate-page badge).
  — https://docs.rs/relm4/0.11.0/relm4/ (badges)
- The book: "Relm4 uses the term model as a data type that
  represents the application state, the memory of your application.
  Components are the fundamental building blocks of Relm4."
  — https://relm4.org/book/stable/print.html (introduction /
  components chapters, via the book's own summary)

## Core types, traits and entry points

- `Component` — "The `Component` trait is the base of every
  component inside Relm4, it defines how a component should behave,
  communicate and produce widgets."
  `SimpleComponent` — "a convenience trait that implements the
  `Component` trait, but removes some advanced features"; "For each
  implementation of `SimpleComponent`, Relm4 will automatically
  implement `Component` as well" (blanket implementation).
  — https://relm4.org/book/stable/print.html (components chapter)
- `SimpleComponent` associated types: `Input: Debug + 'static` (the
  messages the component accepts), `Output: Debug + 'static` (the
  messages it emits), `Init` (the initialization parameter),
  `Root: Debug + Clone` (the top-level widget), `Widgets: 'static`.
  Required methods include `init_root() -> Self::Root` and
  `init(...) -> ComponentParts<Self>`; provided methods include
  `update(&mut self, message, sender: ComponentSender<Self>)` and
  `update_view(&self, widgets, sender)`.
  — https://relm4.org/docs/next/relm4/component/trait.SimpleComponent.html
  (trait page; the `next` docs mirror the same trait shape the book
  teaches for the stable line)
- A Relm4 application has three important types: the **model** (app
  state), the **message** type (what can be sent to update the
  model), and the **widgets** type; two important functions:
  `update` (receives a message, updates the model) and
  `update_view` (receives the updated model, updates the widgets).
  "The `Root` type is the outermost widget of the app… the main
  component must use a `Window`."
  — https://relm4.org/book/stable/first_app.html (§ summary,
  § trait associated types)
- Entry point: `RelmApp::new("relm4.example.simple")` then
  `app.run::<App>(init)` — the app id is the GTK application id and
  the generic parameter is the root component, whose `Init` value is
  passed to `run`.
  — https://docs.rs/relm4/0.11.0/relm4/ (§ "A simple counter app");
  https://relm4.org/book/stable/first_app.html (§ "run the app")
- `ComponentParts { model, widgets }` is what `init` returns;
  `ComponentSender<Self>` is how widgets and the component itself
  send input messages (`sender.input(Msg)`).
  — https://relm4.org/book/stable/first_app.html (§ init, § update)
- Sibling traits in the same model: `Worker` (a widget-less
  component whose update loop can run on another thread via
  `detach_worker`; "the replacement for the previously separated
  `RelmWorker` type") and `FactoryComponent` (the factory trait
  replacing `FactoryPrototype`, "almost identical to the `Component`
  trait").
  — https://relm4.org/book/stable/migrations/0_4_to_0_5.html
- Ecosystem crates (optional companions, NOT used by this template):
  `relm4-macros` (the declarative UI macros), `relm4-components`
  (reusable components), `relm4-icons` (icons).
  — https://docs.rs/relm4/0.11.0/relm4/ (§ Ecosystem)

## Idiomatic bootstrap / app shape

Two documented shapes, same trait:

1. **Manual** (book, "Your first app"): implement `SimpleComponent`
   by hand — `init_root` builds the root `gtk::Window` with the
   builder pattern; `init` builds the child widgets, connects
   signals with `gtk::glib::clone!` + `sender.input(...)` closures,
   stores the widgets it must update in the `Widgets` struct, and
   returns `ComponentParts`; `update` mutates the model;
   `update_view` pushes model state into the stored widgets.
   — https://relm4.org/book/stable/first_app.html (whole chapter)
2. **Macro** (book, "The component macro"): `#[relm4::component]`
   on the trait impl + a nested `view!` tree; the macro generates
   the `Widgets` struct (the outermost widget becomes the root),
   `view_output!()` constructs the widgets inside `init`, signal
   connections use `connect_<signal> => Msg` shorthand or
   `method[clones] => move |args| { … }` closures, and `#[watch]`
   properties are re-applied by the generated `update_view`.
   — https://relm4.org/book/stable/component_macro.html (whole
   chapter)

The estate template uses the **manual** shape: it is the book's
first-taught form, it keeps every widget construction visible to
the compiler and to theodolite (no macro-generated code in the
gate), and the message logic stays in a plain method the headless
tests can drive (see the test route below).

## Component / render model

- Elm loop: the app "waits for messages and once a message is
  received, it runs `update` and then `view`" (update_view).
  "Relm4 separates the data and the UI. The UI never knows which
  message was sent, but can only read the model."
  — https://relm4.org/book/stable/first_app.html (§ summary)
- Components communicate by messages only: a child component's
  `Output` is forwarded to its parent; a component sends itself
  messages through its `ComponentSender`. Background work belongs
  to the full `Component` trait's commands or to a `Worker`;
  `SimpleComponent` "doesn't support commands" (0.4→0.5 migration
  notes) — pick `Component` when a surface needs command outputs or
  root access during update, `SimpleComponent` otherwise.
  — https://relm4.org/book/stable/migrations/0_4_to_0_5.html

## Error model

- Relm4 has no framework `Result` type in the component contract:
  `update`/`update_view` return `()`, and `init` returns
  `ComponentParts` — the trait offers no error channel, so expected
  failures are **model state**, not propagated errors. The estate
  shape follows from this: the framework-free core returns typed
  errors (`StoreError`), and the surface records the last error in
  the model and renders it in `update_view`.
  — trait signatures: https://relm4.org/book/stable/first_app.html
  (§ update); https://relm4.org/docs/next/relm4/component/trait.SimpleComponent.html
- GTK itself reports initialisation failure by panicking inside
  `gtk::Application::run` when no display can be opened — one more
  reason the gate never calls `RelmApp::run` headlessly (below).

## Headless test route (documented boundary)

- The book documents no in-process test harness for components:
  its examples are run with `cargo run --example …` against a
  display. There is no Relm4 equivalent of an SSR/`render_to_string`
  route — a component's widgets exist only after GTK initialisation
  inside a running application.
  — https://relm4.org/book/stable/first_app.html +
  component_macro.html (examples are `cargo run --example` only)
- The estate headless route, built on the documented trait shape:
  the model's message handling lives in a plain inherent method
  (`ItemsApp::apply`) that `SimpleComponent::update` delegates to,
  so tests construct the model from an `Init` store and drive
  `apply` directly — no GTK init, no display, no `RelmApp::run`.
  **Boundary, named exactly:** everything up to widget construction
  is gated headlessly (model + update logic + core rules, and the
  whole surface crate must compile against GTK4); widget
  construction in `init`/`init_root` and the `RelmApp::run` loop
  are compile-gated only and run only on a real display.

## Feature graph (Amendment A2.5)

The `relm4` crate's feature flags (crate page, § Features):

| Flag | Purpose | Default |
| --- | --- | --- |
| `macros` | re-exports `relm4-macros` (the `#[component]` / `view!` macros) | ✅ (default) |
| `libadwaita` | improved libadwaita support | — |
| `libpanel` | improved libpanel support | — |
| `gnome_42` | version flags of all dependencies matching the GNOME 42 SDK | ✅ (default) |
| `gnome_43` … `gnome_50` | same, for GNOME 43–50 SDKs | — |

— https://docs.rs/relm4/0.11.0/relm4/ (§ Features table)

Feature-gated API surface: the macro API (`#[relm4::component]`,
`view!`, `view_output!`) exists only under `macros`; the libadwaita
widget support only under `libadwaita`; the `gnome_*` flags raise
the GTK/libadwaita version features of the whole dependency tree
(they change which gtk4-rs APIs are available, e.g. newer widget
methods). **Scaffold choice:** default features only (`macros` +
`gnome_42`) — the manual component shape needs no optional feature,
and the GTK 4.24 system library on the build host satisfies the
default version floor with room to spare. The template does not
enable `libadwaita` (its widgets are not used) — turning it on is a
deliberate, recorded step when a surface adopts Adwaita widgets.

## Core/surface split notes

- Core (framework-free): the domain store and its rules — name
  validation, capacity, duplicate detection, typed errors. Nothing
  GTK- or Relm4-shaped may appear: no widget types, no
  `ComponentSender`, no message enum (messages are a surface
  concept; the core exposes operations, the surface maps them).
- Surface (Relm4-owned): the model struct (holds the core store +
  presentation state such as the last error), the message enum,
  the `SimpleComponent` impl (manual shape), widget construction,
  and `main` (`RelmApp::new(...).run::<ItemsApp>(...)`).
- System prerequisite: GTK4 must be installed for the surface to
  build at all (pkg-config `gtk4`); the core builds anywhere.
  — https://docs.rs/relm4/0.11.0/relm4/ (§ Dependencies)

## Digest-level pitfalls

- **docs.rs has no rendered API docs for 0.11.0** (its build
  failed) — do not cite a docs.rs item page for this version; cite
  the book or the crate page. (Crate page, header.)
- **`update` has no error channel** — a surface that `unwrap()`s a
  core result inside `update` panics the whole app on bad input;
  record the error in the model instead. (Trait signatures, above.)
- **The main component's root must be a `Window`** — a nested
  component may root at any widget, the app's root may not.
  (first_app.html, § associated types.)
- **Widgets not stored are not updatable** — GTK keeps children
  alive, but `update_view` can only touch what the `Widgets` struct
  holds. (first_app.html, § widgets struct.)
