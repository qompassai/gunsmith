---
name: local-macroquad
description: >-
  Work on macroquad 0.4.16 game loops in the estate shape: a
  framework-free core crate holding the game state (validated,
  bounded entity store with a per-frame step transition), and a
  surface crate that alone pins macroquad at =0.4.16, owns the
  #[macroquad::main] entry, the window_conf, the frame loop and
  all draw calls, and is exercised headlessly by driving its
  factored step_frame method (which delegates every state
  transition to the core) in tests — macroquad documents no
  headless test route, and window creation is the named headless
  limit. Covers the immediate per-frame loop model, the Conf /
  miniquad::Conf pair, the feature graph (6 flags, 0 default),
  and checked procedures for creating a game from the ardor
  scaffold / wannier cell, adding a surface unit, and upgrading
  the pinned version. Use when writing or reviewing a macroquad
  game loop, a #[macroquad::main] entry, or macroquad draw code.
  Trigger keywords: macroquad, miniquad, game loop, next_frame,
  window_conf, draw_circle, game-loop.
metadata:
  origin_lane: rust-framework-templates-w4-macroquad-20261213
  content_label: sfw
---

# macroquad — the estate game-loop shape (core/surface, step-tested)

One job: every macroquad surface in this estate keeps the same
shape — the game state and its per-frame transition live in a
framework-free core crate that never names macroquad, and all
macroquad contact (the `#[macroquad::main]` entry, `window_conf`,
the frame loop, input polling, every `draw_*` call) lives in one
surface crate pinned to the census version — so the simulation
tests in plain `cargo test` by driving the surface's factored
step method, and a macroquad upgrade is one pinned-version event,
never a treasure hunt.

Authored 2026-12-13 by the Rust framework templates programme, wave
W4 (the macroquad lane; record:
`~/workspace/rust-framework-templates-20261212/W4-Macroquad-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 22 — macroquad, version of record **0.4.16**
(`"max_stable_version": "0.4.16"`, crates.io API), licence
`"MIT OR Apache-2.0"`. Docs digested from official sources only
(https://docs.rs/macroquad at 0.4.16, incl. the crate page's
feature list) into `references/docs-digest.md`. Companion
artefacts: wannier cell `cells/rust/templates/macroquad/game-loop`
(wannier repo), boudoir link-record id `fw-macroquad`
(`catalogue/templates/fw-macroquad.json`), ardor scaffold
`ardor/scaffolds/macroquad-game-loop/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (0.4.16) digest
  of the official macroquad docs: core types and the module map,
  the `#[macroquad::main]` entry and `window_conf` bootstrap, the
  immediate per-frame model, the error model, the full feature
  graph the scaffold's feature set is chosen against, the named
  headless boundary (no documented test route; window creation is
  the limit), the core/surface split notes, and digest-level
  pitfalls — every claim cited to its official page (URL +
  section).

## The shape of record

- **Pin:** `macroquad = "=0.4.16"` in the surface crate only, with
  the census citation in the crate doc and README. No optional
  feature is selected (macroquad 0.4.16 has 6 flags, 0 on by
  default — `default` enables nothing; audio/log/serde surface is
  feature-gated and the game-loop template needs none of it).
  Edition 2024 in every crate; `license = "Apache-2.0"` in every
  estate package; toolchain pin `rust-toolchain.toml` = estate pin
  nightly-2026-09-25.
- **Workspace shape:** `macroquad-game-loop/` — a Cargo workspace
  with `crates/<name>-core` (framework-free: a validated, bounded
  entity store — spawn / step / cull — with typed errors, unit +
  adversarial tests; its `Cargo.toml` dependency list contains no
  macroquad crate, a mechanical grep gate) and
  `crates/<name>-surface` (macroquad-owned: the `GameApp` type
  holding the core world, the factored `step_frame` transition,
  the `draw` pass reading core state, and a `main.rs` carrying
  `window_conf` + the `#[macroquad::main]` loop).
- **Loop discipline:** the loop body is three acts in order —
  `step_frame(get_frame_time())` (the ONLY state transition; it
  delegates to the core), `draw()` (reads core state, mutates
  nothing), `next_frame().await`. Input polling, when a game adds
  it, feeds validated core operations through factored surface
  methods — never inline validation in the loop.
- **Headless gate discipline:** macroquad documents no headless
  test route (digest §7). Tests never call the entry, the loop, or
  any draw/window function. They construct `GameApp`, drive
  `step_frame` with fixed deltas, and assert on the core state the
  frame transition produced (spawned counts, positions after
  integration, culled counts). The entry, `window_conf`, and the
  draw path are compile-gated (build `--locked`, incl. linking
  against the system GL/X11 libraries).

## Checked procedures

### Create a game from the scaffold

1. Copy `ardor/scaffolds/macroquad-game-loop/` (or render the
   wannier cell `cells/rust/templates/macroquad/game-loop` with
   `wannier copy --defaults`) to the new project's home; rename
   the crates if the project needs its own names, keeping the
   `-core` / `-surface` suffix split.
2. State the game in the core crate first (entity types,
   validation, the bounded store, the step transition, typed
   errors) with its tests; the core must build and test with no
   macroquad present: `cargo test --locked -p <name>-core`.
3. Author the surface: `GameApp` state on top of the core world,
   `step_frame` delegating to the core, `draw` reading core
   getters; keep every macroquad call inside the surface crate.
4. Wire the entry point: `main.rs` defines `window_conf() ->
   Conf` (title/size on the inner `miniquad_conf`) and
   `#[macroquad::main(window_conf)] async fn main()` running the
   three-act loop of the shape section.
5. Run the full gate: `cargo build --locked` + `cargo test
   --locked` for both crates (on primo: under the heavy broker,
   cargo/test class, declared peak 12 GiB).

### Add a surface unit (a new drawn thing or interaction)

1. If the thing has state or a state transition, add it to the
   core first, with a test (state is a core type; a transition is
   a validated core operation returning the typed error; a frame
   effect belongs in the core's step).
2. Add the rendering in the surface's `draw` (a `draw_*` call
   reading the new core getter) and, for an interaction, a
   factored surface method that polls input and calls the core
   operation — the loop calls the method, the method owns the
   validation path.
3. Extend the step tests: drive `step_frame` (and the factored
   interaction method where applicable) and assert the new state
   is what `draw` would render (and that a rejected input leaves
   the world unchanged and records the error).
4. Rebuild `--locked` and re-run the full gate.

### Upgrade the framework version

1. Re-run the census method for `macroquad` (crates.io API
   `max_stable_version` + the matching version object's
   `license`); file the delta against CENSUS.md row 22 — never
   bump silently.
2. Read the new version's docs for the entry/loop surface first
   (the `main` attribute forms, `Conf` fields, feature graph);
   change the pin to the new `=<version>`, regenerate
   `Cargo.lock`, and commit the lockfile with the pin change.
3. Re-run the full build+test gate and the theodolite validation
   of the template Rust; record the upgrade in the scaffold
   README's census citation and in this skill's shape section in
   the same act.

## Pitfalls / failure catalogue

- **macroquad leaks into the core crate** — a macroquad type in
  core state makes the simulation untestable without a window and
  un-reusable. Catch: the grep gate on the core crate's
  `Cargo.toml` (no `macroquad`/`miniquad` dependency) plus
  `cargo test -p <name>-core`.
- **Testing the loop** — a test that reaches the
  `#[macroquad::main]` entry, `next_frame`, or any `draw_*` /
  `window` function needs the GL context miniquad creates and
  fails or hangs headless. Catch: the factored `step_frame`
  discipline (digest §7); tests assert on core state only.
- **The two `Conf` types** — `window_conf` returns
  `macroquad::conf::Conf`; the window title/size fields live on
  its `miniquad_conf: miniquad::Conf` field. Setting them on the
  outer struct does not compile, and copying examples that return
  the miniquad type fails the attribute's expected signature.
  Catch: digest §3/§9.
- **Feature surprise** — `default` enables nothing (6 flags, 0
  default): audio, logging, and glam-serde code from examples
  fails to compile until the feature is named in the surface
  manifest. Catch: the feature set is chosen against the digest's
  feature graph; a new feature lands with its reason in the
  README.
- **Unbounded spawning** — macroquad bounds nothing about your
  state; a spawn in the loop without a core capacity is an
  unbounded allocation over time. Catch: the core store's
  capacity bound returns a typed error; the surface records it
  instead of panicking.
- **Non-finite frame data** — a NaN position or velocity poisons
  every later comparison silently. Catch: core validation rejects
  non-finite spawn parameters and non-finite/negative frame
  deltas at the boundary, leaving the world unchanged.
- **Link-time system libraries** — the surface links miniquad's
  native backends (X11/GL class on Linux); a build host without
  those libraries fails at LINK time, after all Rust compiles.
  That is an environmental finding, never cured by a system
  install in a template lane. Catch: probe `pkg-config`/headers
  early and record what is present.
- **`#![forbid(unsafe_code)]` in the surface binary** — the
  `#[macroquad::main]` expansion is framework-generated code; if a
  future version's expansion carries an `#[allow(unsafe_code)]`
  that a crate-level `forbid` rejects (the Slint E0453 lesson),
  the surface drops to `deny` with the reason commented and the
  core keeps `forbid`.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output. The test count includes the
  surface step tests driving `GameApp::step_frame` headlessly
  (the named boundary: window creation is compile-gated only).
- Core purity: grep of the core crate's `Cargo.toml`
  `[dependencies]` section for `macroquad`/`miniquad` — zero hits.
- Theodolite: zero error diagnostics over every template Rust
  file (scaffold + rendered wannier payload), planted-error
  control caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail
  control TRIPPED.
- Boudoir: enrolment of `fw-macroquad` validates under boudoir's
  own catalogue law; wrong-hash refusal control on a scratch
  copy.
- Discoverability: `muse.skill_search` for "macroquad" returns
  `local-macroquad`.
