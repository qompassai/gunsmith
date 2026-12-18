---
name: local-gpui
description: >-
  Work on GPUI 0.3.0 desktop apps in the estate dual-surface
  shape: a framework-free core crate holding the domain logic,
  and TWO surface crates over it — a GPUI surface that alone pins
  gpui/gpui_platform at =0.3.0 and owns the root view, and a
  ratatui TUI surface with the same factored operations over the
  same core — both exercised headlessly (GPUI through the
  TestAppContext route, the TUI through ratatui's TestBackend)
  and held to a parity battery. Covers the entity/context model,
  the gpui_platform bootstrap, the div builder and listener
  discipline, the feature graph, and checked procedures for
  creating a dual-surface app from the ardor scaffold / wannier
  cell, adding a surface unit to both surfaces, and upgrading
  the pinned version. Use when writing or reviewing a GPUI app,
  a root view, an Entity, a Render impl, or a dual-surface
  template. Trigger keywords: gpui, gpui_platform, Entity,
  TestAppContext, VisualTestContext, Render, dual-surface,
  dual-app, parity.
metadata:
  origin_lane: gpui-template-verifier-20261215
  content_label: sfw
license: Apache-2.0
---

# GPUI — the estate dual-surface shape (core + GPUI + TUI, parity-gated)

One job: every GPUI surface in this estate keeps the same shape —
domain logic in a framework-free core crate that never names GPUI,
and framework contact in surface crates pinned to the census
version: a GPUI desktop surface (root view, listeners, platform
bootstrap) and, beside it, a full ratatui TUI surface exposing the
**same factored operations over the same core** — so the core
tests anywhere, both surfaces test headlessly, the parity battery
proves they are one application in two presentations, and a GPUI
upgrade is one pinned-version event, never a treasure hunt.

Authored 2026-12-15 by the GPUI template + verifier lane (record:
`~/workspace/gpui-template-verifier-20261215/RECORD.md`). Census
of record: GPUI, version of record **0.3.0** (crates.io API:
`"max_stable_version": "0.3.0"`, published 2026-12-09), licence
**Apache-2.0** (crates.io version object; repo `LICENSE-APACHE`).
Source: `zed-industries/gpui` (https://github.com/zed-industries/gpui)
— GPUI split out of the Zed monorepo into that repo on
2026-12-09. Attribution: GPUI is a project of Zed Industries.
Adaptation basis: **estate-original** — the template, this skill,
and the digest are estate-authored; GPUI itself is consumed only
as a pinned dependency, no GPUI code is copied. Docs digested
from official sources only (https://gpui.rs/docs/ and its concept
pages, https://docs.rs/gpui at 0.3.0, the gpui repo) into
`references/docs-digest.md`. Companion artefacts: wannier cell
`cells/rust/templates/gpui/dual-app` (wannier repo), boudoir
link-record id `fw-gpui` (the `fw-gpui.json` file in the
boudoir catalogue's templates directory), ardor scaffold
`gpui-dual-app` (in the ardor repo's scaffolds directory). Sibling skills:
`local-ratatui` (the TUI surface's own discipline), `local-egui`
and `local-slint` (single-surface framework shapes this one
generalises).

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (0.3.0)
  digest of the official GPUI docs: the two-crate split, the
  `gpui_platform::application()` bootstrap, core types
  (App / Context / Entity / Window), the div builder and
  listener discipline, the documented headless test route
  (TestAppContext + VisualTestContext), the Linux platform
  facts, the core/surface split notes, and the named gaps
  (no media element; Android third-party) — every claim cited
  to its official page.

## The shape of record

- **Pins:** `gpui = "=0.3.0"` and `gpui_platform = "=0.3.0"`
  (features `wayland` + `x11` on Linux) in the GPUI surface crate
  only, with the census citation in the crate doc, its manifest
  comments, and the README. The pair moves together — mixing
  copies yields duplicate `App` types. The TUI surface pins
  `ratatui = "=0.30.2"` (CENSUS.md row 20, MIT). Edition 2024 in
  every crate; `license = "Apache-2.0"` in every estate package;
  toolchain pin `rust-toolchain.toml` = estate pin
  nightly-2026-09-25. A git-rev pin is NOT the route: GitHub's
  upload-pack refuses the direct-SHA fetch for the v0.3.0
  release commit (reproduced in the lane record), so exactness
  is carried by the `=` pins plus the committed, proven
  `Cargo.lock` under `--locked`, and checked by the template's
  `scripts/check-gpui-pin.sh` gate.
- **Workspace shape:** `gpui-dual-app` — a Cargo workspace with
  `crates/<name>-core` (framework-free: a validated, bounded
  in-memory item store with typed errors, unit + adversarial
  tests; its `Cargo.toml` dependency list contains no UI
  framework crate — a mechanical grep gate),
  `crates/<name>-surface-gpui` (GPUI-owned: the `GpuiApp` root
  view implementing `Render`, and a `main.rs` running the
  `gpui_platform::application()` bootstrap), and
  `crates/<name>-surface-tui` (ratatui-owned: the `TuiApp`
  struct, its widget tree, and a `main.rs` running the
  `ratatui::run` loop).
- **Dual-surface discipline (the idiom this skill exists to
  keep):** both surfaces hold the same core store, start from
  the **same seeded state**, and expose the **same factored
  operation set** (`set_draft`, `add_draft`, `remove_by_id`,
  `status_text` over the core's insert / get / list / remove /
  count) with the same contracts and the same status-text
  format. A factored operation is a plain method the widgets /
  listeners call and the tests drive — one validation path, no
  test-only duplicate, no validation logic inline in a widget
  closure or listener. Widget-local state (draft text, last
  error) lives on the app struct of each surface; domain state
  lives only in the core store.
- **Parity gate:** each surface carries a `parity.rs` battery
  in its tests directory — one
  scripted sequence, identical assertions, driving the whole
  behaviour set through that surface — plus the mechanical
  coverage check `scripts/check-parity.sh`, which enumerates
  the operations of record (`scripts/parity-ops.txt`) and fails
  **by name** when either surface's battery or definitions lack
  one. A surface that cannot perform a core operation is a
  failed template, not a smaller surface.
- **GPUI app discipline:** the root view's `render` builds the
  element tree from current core state (rows from `list()`, the
  draft row, the status row, the controls); event handlers are
  `cx.listener(...)` closures that call a factored method and
  then `cx.notify()`. Nothing is stored in the element tree
  between renders.
- **Headless gate discipline:** GPUI tests use `#[gpui::test]`
  with `test-support` on the gpui **dev-dependency** (same
  version): entities driven on a `TestAppContext`, and a window
  opened on the test platform and read back through a
  `VisualTestContext` (`window.root(...)`). TUI tests draw into
  a ratatui `TestBackend` terminal and assert on the buffer.
  No display, no GPU, no simulated pixel clicks in either
  route.

## Checked procedures

### Create a dual-surface app from the scaffold

1. Copy the `gpui-dual-app` scaffold from the ardor repo (or render the wannier
   cell `cells/rust/templates/gpui/dual-app` with
   `wannier copy --defaults`) to the new project's home; rename
   the crates if the project needs its own names, keeping the
   `-core` / `-surface-gpui` / `-surface-tui` split.
2. State the domain in the core crate first (types, validation,
   bounded store, typed errors) with its tests; the core must
   build and test with no framework present:
   `cargo test --locked -p <name>-core`.
3. Author both surfaces in the same act: each gets the factored
   operation set over the core, its rendering, and its entry
   point. An operation added to one surface and not the other
   is the parity defect — land them together or not at all.
4. Write both surfaces' `parity.rs` batteries from the one scripted
   sequence; run `bash scripts/check-parity.sh`.
5. Run the full gate: `cargo build --locked` + `cargo test
   --locked` for all three crates (on primo: under the heavy
   broker, cargo/test class, declared peak 12 GiB), plus
   `bash scripts/check-gpui-pin.sh`.

### Add a surface unit (a new shown value or interaction)

1. If the value or mutation is domain logic, add it to the
   core first, with a test (a shown value is a core getter; a
   mutation is a validated core operation returning the typed
   error).
2. Add the factored operation to **both** surfaces with the
   same name, contract, and error behaviour; wire the GPUI
   widget/listener and the TUI widget/key path to it.
3. Extend **both** parity batteries with the same assertions,
   and the new operation's token in `scripts/parity-ops.txt`;
   re-run `scripts/check-parity.sh`.
4. Extend each surface's headless tests (a rendered frame /
   window state showing the new unit; a rejected input leaving
   the store unchanged with the error recorded).
5. Rebuild `--locked` and re-run the full gate.

### Upgrade the framework version

1. Re-run the census method for `gpui` AND `gpui_platform`
   (crates.io API `max_stable_version` + the matching version
   object's `license` for each); file the delta against the
   census citation — never bump silently. GPUI is pre-1.0 with
   breaking changes between releases by its own versioning
   policy, so budget a migration read.
2. Read the new version's docs for the bootstrap / Render /
   test surfaces first (the 0.3.0 split renamed the entry point
   itself — `Application::new()` → `gpui_platform::
   application()` — which is the shape of break to expect);
   change both pins to the new `=<version>` together,
   regenerate `Cargo.lock`, and commit the lockfile with the
   pin change.
3. Re-run the full build+test gate (parity included) and the
   theodolite validation of the template Rust; record the
   upgrade in the scaffold README's census citation and in this
   skill's shape section in the same act.

## Pitfalls / failure catalogue

- **Pre-split API written from older examples** —
  `Application::new().run(...)`, `open_window(...).unwrap()`,
  `add_window_view` are the 0.2.x monorepo forms; none is the
  documented 0.3.0 route (bootstrap via `gpui_platform`,
  `open_window` returns a task, testing via `open_window` +
  `VisualTestContext::from_window`). Catch: the digest's
  bootstrap/testing sections name the current signatures; check
  any copied snippet against the pinned docs first.
- **GPUI leaks into the core crate** — a `gpui::` (or
  `ratatui::`) type in core state makes the core untestable
  without the framework and unshareable between surfaces.
  Catch: the grep gate on the core crate's `Cargo.toml` (no
  framework dependency) plus `cargo test -p <name>-core`.
- **A stub second surface** — a TUI (or GUI) that shows the
  list but cannot add/remove is the exact failure the
  dual-surface shape exists to prevent. Catch: the parity
  battery + `check-parity.sh` coverage gate, which fail by
  name; a surface operation missing from one side never
  merges.
- **Forgetting `cx.notify()`** — GPUI does not auto-notify on
  mutation; a listener that mutates without notifying leaves a
  stale frame that looks like a rendering bug. Catch: the
  listener discipline (factored call, then notify) and the
  headless window test asserting post-mutation state.
- **State kept in the element tree** — a plain render-local
  value is rebuilt inside `render` each frame, so a
  render-local that must persist resets each frame. Catch:
  state lives on the app struct or in the core store; the one
  sanctioned element-local exception is the documented
  `window.use_state` / `window.use_keyed_state` route (an
  entity created on first use at an element path and returned
  on consecutive frames — entities page of the docs), which is
  for element-owned state such as whether a dropdown is open,
  not a back door for domain state.
- **Pin drift between the pair** — `gpui` and `gpui_platform`
  at different versions produce duplicate `App` types and
  errors that point everywhere except the cause. Catch: the
  pins move together (upgrade procedure step 2) and
  `check-gpui-pin.sh` requires every entry at the same exact
  version.
- **Assuming a media element or an Android target** — GPUI
  0.3.0 has neither upstream (video is a decode-to-texture
  route; Android is the third-party `gpui-mobile` experiment).
  Catch: the digest's named-gaps section; a design that needs
  either stops at the decision tree in the wannier cell's docs
  pack, not at build time.
- **`#![forbid(unsafe_code)]` in the surface crates** — the
  surfaces keep `forbid` (the template's own code needs no
  unsafe; framework internals are the framework's). If a future
  GPUI version's generated code carries an `#[allow(unsafe_code)]`
  that a crate-level `forbid` rejects (the Slint E0453 lesson),
  the surface drops to `deny` with the reason commented and the
  core keeps `forbid`.

## Validation

This artefact is validated by the template's own gates, run in
the lane of record and re-runnable from the scaffold: `cargo
build --locked` + `cargo test --locked` over the three crates
(core unit + adversarial tests; both surfaces' headless
batteries; both parity batteries), `bash
scripts/check-parity.sh` (parity coverage), `bash
scripts/check-gpui-pin.sh` (pin exactness), theodolite zero
error diagnostics over the template Rust with a planted-error
control, and the wannier/boudoir enrolment gates for the
companion artefacts. Gate numbers live in the lane record
(`~/workspace/gpui-template-verifier-20261215/RECORD.md`); this
note states that the gates exist and how to run them.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked`
  (all three crates) under the primo heavy broker, declared
  peak 12 GiB; verdicts from in-log output. The test count
  includes both surfaces' headless tests and both parity
  batteries.
- Core purity: grep of the core crate's `Cargo.toml`
  `[dependencies]` section for `gpui`/`ratatui` — zero hits.
- Parity: `bash scripts/check-parity.sh` PASS, and both
  `parity.rs` batteries green in the test run.
- Pin exactness: `bash scripts/check-gpui-pin.sh` PASS;
  planted floating-pin control TRIPPED.
- Theodolite: zero error diagnostics over every template Rust
  file (scaffold + rendered wannier payload), planted-error
  control caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail
  control TRIPPED.
- Boudoir: enrolment of `fw-gpui` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Adapt-check: this skill, the wannier cell, and the boudoir
  record each return ADAPTED under adapt-check/1 (AC-01…AC-10).
- Discoverability: `muse.skill_search` for "gpui" returns
  `local-gpui`.
