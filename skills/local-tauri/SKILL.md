---
name: local-tauri
description: >-
  Tauri 2.13.1 desktop apps in the estate shape: a framework-free core crate
  owning domain logic/typed errors, and a surface crate that alone depends on
  Tauri, pins tauri at =2.13.1 and tauri-build at =2.8.1, follows the
  documented src-tauri app shape (build.rs, tauri.conf.json, capabilities/),
  exposes the core through #[tauri::command] handlers over managed state, and
  is tested headlessly through the tauri::test mock-runtime route. Covers the
  command/IPC model, managed-state model, command error model, the feature
  graph the scaffold's feature set is chosen against, the idiomatic bootstrap,
  and procedures for creating a desktop app from the ardor scaffold / wannier
  cell, adding a command, and upgrading the pinned version. Use when
  writing/reviewing a Tauri app, tauri commands, tauri.conf.json,
  capabilities, or a Rust desktop frontend/backend. Trigger keywords: tauri,
  command, invoke, generate_handler, generate_context, capabilities,
  MockRuntime, tauri::test, desktop app, src-tauri.
metadata:
  origin_lane: rust-framework-templates-w3-tauri-20261213
  content_label: sfw
---

# Tauri — native/desktop apps (core/surface desktop-app)

One job: every Tauri app in this estate keeps the same shape —
domain logic in a framework-free core crate that never names
Tauri, and all Tauri contact (the `Builder`, `generate_context!`,
the `#[tauri::command]` handlers, managed state, the config and
capabilities) in one surface crate pinned to the census version —
so the domain can be tested without a WebView, the app surface
can be tested headlessly through the mock runtime without a
window or a display server, and a Tauri upgrade is one
pinned-version event, never a treasure hunt.

Authored 2026-12-13 by the Rust framework templates programme,
wave W3 (the Tauri lane; record:
`~/workspace/rust-framework-templates-20261212/W3-Tauri-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 13 — Tauri, crate `tauri`, version of record **2.13.1**
(`"max_stable_version": "2.13.1"`, crates.io API), licence
`"license": "Apache-2.0 OR MIT"`. Docs digested from official
sources only (https://docs.rs/tauri at 2.13.1, https://tauri.app/)
into `references/docs-digest.md`. Companion artefacts: wannier
cell `cells/rust/templates/tauri/desktop-app` (wannier repo),
boudoir link-record id `fw-tauri`
(`catalogue/templates/fw-tauri.json`), ardor scaffold
`ardor/scaffolds/tauri-desktop-app/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (2.13.1)
  digest of the official Tauri docs: core types/traits and entry
  points, the idiomatic bootstrap and app shape, the command/IPC
  model, the error model, the documented headless test route
  (`tauri::test` mock runtime), the feature graph (which API
  surface is feature-gated), the Linux prerequisite set, the
  capabilities system, companion versions of record, and
  digest-level pitfalls — every claim cited to its official page
  (URL + section).

## The shape of record

- **Pins:** `tauri = "=2.13.1"` in the surface crate only
  (exact-requirement fleet-pin discipline, following ardor's
  `rmcp = "=3.8.0"` precedent), default features only (the wry
  runtime; digest §7 records the graph this set is chosen
  against); build-dependency `tauri-build = "=2.8.1"`; companion
  `serde = "=1.0.230"` (feature `derive`) and
  `serde_json = "=1.0.157"` pinned where used. The `test`
  feature is enabled ONLY under the surface's
  `[dev-dependencies]`. Edition 2024 in every crate;
  `license = "Apache-2.0"` in every estate package; toolchain
  pin `rust-toolchain.toml` = estate pin nightly-2026-09-25.
- **Workspace shape:** `tauri-desktop-app/` — a Cargo workspace
  with `crates/<name>-core` (framework-free: the validated domain
  service and its typed errors, unit + adversarial tests; its
  `Cargo.toml` dependency list contains no framework crate — a
  mechanical grep gate on the `[dependencies]` section) and
  `crates/<name>-surface` (Tauri-owned: the documented
  `src-tauri/` shape at the crate root — `build.rs`,
  `tauri.conf.json`, `capabilities/default.json`,
  `icons/icon.png`, `frontend/index.html`, `src/lib.rs` with
  `run()`, a thin `src/main.rs`).
- **Command discipline:** commands are thin adapters — lock the
  managed core store, call one core operation, map the outcome.
  A command never re-implements a domain rule. Every shipped
  command is registered in `generate_handler![...]` and invoked
  by name in the surface tests.
- **State discipline:** domain state is the core store, managed
  once via `Builder::manage(Mutex<ItemStore>)` and reached in
  commands as `tauri::State<'_, Mutex<ItemStore>>`. `run()` and
  the test builder manage the same type.
- **Error discipline:** core errors are a typed enum in the core
  crate; the surface wraps them in its own error type that
  serializes as the message string (the documented command error
  model, digest §5). Tauri's own fallible boot uses
  `tauri::Error` / `Builder::run`'s `expect` at the binary edge
  only.
- **Frontend discipline:** the frontend is a static asset the
  config's `frontendDist` points at; the template ships the
  minimal `frontend/index.html` that invokes the two commands
  through `window.__TAURI__.core.invoke` (with
  `app.withGlobalTauri` set in the config). No build step, no
  Node dependency in the template's gate.
- **Testing discipline:** surface tests build the real app
  headlessly by the documented test route — `mock_builder()`
  over the app's real `generate_context!()` (config +
  capabilities + app ACL; `mock_context`'s empty authority
  refuses every command), a `WebviewWindow` over the
  `MockRuntime`, and `tauri::test::get_ipc_response` with
  `INVOKE_KEY` — and assert on the IPC results: no window shown,
  no display server, no port.

## Checked procedures

### Create a desktop app from the scaffold

1. Copy `ardor/scaffolds/tauri-desktop-app/` (or render the
   wannier cell `cells/rust/templates/tauri/desktop-app` with
   `wannier copy "<repo>//cells/rust/templates/tauri/desktop-app" <dst>
   --defaults`) to the new project's home; rename the crates if
   the app needs its own names, keeping the `-core` / `-surface`
   suffix split, and rename the app identifier in
   `tauri.conf.json` + the capability file in the same act.
2. State the domain in the core crate first (types, validation
   bounds, the typed error enum) with its tests; the core must
   build and test with no Tauri present:
   `cargo test --locked -p <name>-core`.
3. Check the host's Linux prerequisites against digest §9
   (pkg-config: webkit2gtk-4.1, gtk+-3.0, libsoup-3.0,
   javascriptcoregtk-4.1, openssl, librsvg-2.0). A missing
   library is an environmental finding — record it; never
   install system packages from a template task.
4. Bind the surface: commands over the managed core store,
   registered in `generate_handler![...]`; keep `build.rs`,
   `tauri.conf.json`, `capabilities/` and the frontend asset
   consistent (identifier, window label `main`, capability
   windows list).
5. Run the full gate: `cargo build --locked` + `cargo test
   --locked` for both crates (on primo: under the heavy broker,
   cargo/test class, declared peak 12 GiB).

### Add a surface unit (a new command)

1. If the command needs new domain behaviour, add it to the core
   first, with a test (a command is an adapter over a core
   outcome, never the operation itself).
2. Add the `#[tauri::command]` function in the surface library's
   `commands` module (never at the crate root — see the E0255
   pitfall below): typed arguments (serde-deserializable), the
   managed-state guard if it touches the store, the surface
   error type on the failure path.
3. Register it in `generate_handler![...]` in `run()` AND in
   the test builder's handler — an unregistered command is
   unreachable (digest §12).
4. Add an IPC test: invoke the command through
   `get_ipc_response` and assert on the deserialized result,
   including at least one rejection path (a validation failure
   must come back as an IPC error, not a panic).
5. Rebuild `--locked` and re-run the full test gate.

### Upgrade the framework version

1. Re-run the census method for `tauri` (crates.io API
   `max_stable_version` + the matching version object's
   `license`); file the delta against CENSUS.md row 13 — never
   bump silently. Re-check `tauri-build` the same way (it
   versions on its own line).
2. Change the pins (`tauri`, `tauri-build`, and the serde pair
   if they moved) to the new `=<version>`; re-check the feature
   graph against the new crate root (features are added,
   renamed and made no-ops between minors — digest §7);
   regenerate `Cargo.lock` and commit the lockfile with the pin
   change.
3. Re-run the full build+test gate and the theodolite
   validation of the template Rust; record the upgrade in the
   scaffold README's census citation and in this skill's shape
   section in the same act.

## Pitfalls / failure catalogue

- **`pub` commands at the crate root fail with E0255** — for a
  public command, `#[tauri::command]` (tauri-macros 2.8.1,
  command/wrapper.rs) emits `#[macro_export] macro_rules!
  __cmd__<name>` and `__tauri_command_name_<name>` PLUS a
  `pub use {__cmd__<name>, ..}` re-import in the defining
  module; at the crate root the re-import collides with the
  exported definition in the same namespace (error[E0255]:
  "the name `__cmd__add_item` is defined multiple times",
  reproduced minimally and in the W3 scaffold's first build
  gate, BUILD_RC=101). Catch: commands live in a `pub mod
  commands` in the surface library — the export hoists to the
  crate root, the re-import lands in the module, and
  `generate_handler![commands::list_items, commands::add_item]`
  registers them; tests import the commands from the module.
- **Tauri leaks into the core crate** — a command, a `State`
  guard, or a Tauri error type in core code couples the domain
  to the runtime and makes it untestable without a WebView.
  Catch: the grep gate on the core crate's `Cargo.toml`
  `[dependencies]` section (no framework crate) plus a core test
  run with no surface build.
- **`generate_context!` fails the build on a missing asset** —
  the macro reads the config, icons and `frontendDist` at
  compile time (digest §12). Catch: config, `icons/icon.png`
  and `frontend/index.html` are committed scaffold files; a
  build error naming the config is a shape error, not an
  environment error.
- **App commands refused with "Plugin not found"** — app
  commands are not plugins and are not auto-allowed in Tauri 2:
  they are authorized through the app ACL manifest
  (`__app-acl__`), which tauri-build generates only from app
  permission definitions, and a capability must reference the
  permission. Catch: `permissions/app-commands.toml` defines
  the permission (`commands.allow = [...]`),
  `capabilities/default.json` lists it beside `core:default`,
  and the generated `gen/schemas/acl-manifests.json` contains
  `__app-acl__`. Related test-route trap: `mock_context`'s
  runtime authority is empty and refuses every command — IPC
  tests build with `mock_builder()` over the app's real
  `generate_context!()`, pass FULL command paths to
  `generate_handler!` (the macro rewrites the last path
  segment to `__cmd__<name>`), import `InvokeRequest` from
  `tauri::webview`, and treat `get_ipc_response`'s Err side as
  the already-deserialized `serde_json::Value` it is. All four
  traps were hit and cured in the W3 scaffold's first gate
  (record: W3-Tauri-RECORD.md).
- **Tray feature by habit** — enabling `tray-icon` (or defining
  a `trayIcon` config, which enables it by default) pulls
  libappindicator on Linux, which primo does not carry. Catch:
  the surface's feature set is defaults only and the config
  defines no tray icon; a tray is a reviewed shape change
  against digest §7/§9.
- **Feature `test` in the shipping dependency** — carries the
  mock runtime into production builds. Catch: `test` appears
  only under `[dev-dependencies]` in the surface manifest.
- **State managed in `run()` but not in tests** (or the reverse)
  — commands taking `State<'_, T>` fail at invoke time when `T`
  was never managed. Catch: both builders manage the same
  `Mutex<ItemStore>`; the IPC tests invoke every command.
- **Domain rules inside commands** — validation written in a
  command body is invisible to core tests. Catch: commands call
  core operations and map outcomes; the adversarial core tests
  cover every rejection path.
- **camelCase wire keys** — command arguments cross IPC as
  camelCase JSON keys while Rust parameters are snake_case
  (digest §4). Catch: prefer single-word argument names in
  template commands; when a multi-word argument is added, the
  IPC test sends the camelCase key it will really receive.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked`
  (both crates) under the primo heavy broker, declared peak
  12 GiB; verdicts from in-log output.
- Core purity: grep of the core crate's `Cargo.toml`
  `[dependencies]` section for `tauri` / `tauri-build` — zero
  hits.
- Theodolite: zero error diagnostics over every template Rust
  file (scaffold + rendered wannier payload), planted-error
  control caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render (the `//` copy route);
  freeze must-fail control TRIPPED.
- Boudoir: enrolment of `fw-tauri` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "tauri" returns
  `local-tauri`.
