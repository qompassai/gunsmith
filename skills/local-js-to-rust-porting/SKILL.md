---
name: local-js-to-rust-porting
description: >-
  Port JavaScript/TypeScript to Tiger Style Rust, estate shape: fathom
  census first (analyze_javascript_application/source trees;
  census_js_bundle/build output; census_combined_app/JS frontend +
  Python backend); framework semantics from frameworks tracker (incl.
  Python-combination classes a-e); per-module wannier port
  (framework-free core + pinned surface crate) via phlow
  planner/coder/reviewer loop; oracle differential vs original. Idiom
  mapping; framework mapping
  (React/Vue/Angular/Svelte/SvelteKit/Next.js/Nuxt, Express-class,
  htmx/Alpine templates, PyScript/Brython/Transcrypt
  Python-in-browser); contract checklist; failure modes: silent
  semantic drift, transliteration without behaviour, dependency
  substitution without crates.io availability check. Use:
  porting/rewriting/reviewing such ports
  (app/frontend/server/Electron) to Rust. Trigger keywords: javascript
  to rust, typescript to rust, port js, port ts, react rust, node
  rust, census_js_bundle, oracle differential, wannier cell port.
metadata:
  origin_lane: porting-skills-20261215
  content_label: sfw
license: Apache-2.0
---

# JavaScript/TypeScript → Rust porting — census first, behaviour first

One job: move a JavaScript or TypeScript application into Rust
without losing what the application *does* — including the parts
that exist only in its build output, its bundler configuration,
and its runtime's implicit coercions. The port is a
re-implementation of measured behaviour in the estate shape —
a framework-free core crate holding the domain logic and its
typed errors, and one surface crate that alone touches the UI
framework, the HTTP framework, the runtime, and the outside
world — proven against the original by an oracle differential,
module by module.

Source: estate-original. This skill is estate-authored method,
not an adaptation of any external text; no external code or
prose is copied. Adaptation basis: estate-original. Inputs of
record: the fathom Python/JS RE census record
(`~/workspace/fathom-pyjs-re-20261215/RECORD.md` — its capability
findings scope the census stage below, in particular the split
between source-tree census and build-output census), the JS
frameworks tracker
(`~/workspace/js-frameworks-wannier-20261215/TRACKER.md` —
source-framework semantics and the Python-combination
classification), and the estate target shapes carried by the
sibling skills `local-axum`, `local-dioxus`, `local-leptos`,
`local-yew`, `local-gpui`, and `local-egui`. Lane record of
record: `~/workspace/porting-skills-20261215/RECORD.md`.

Attribution: estate-original work by the porting-skills lane;
fathom, phlow, and wannier are estate tools named as the
pipeline's instruments, not external sources.

## References index

Load this body first; open references on demand.

- `references/mapping-tables.md` — the full JS/TS→Rust idiom
  mapping tables: values and the coercion minefield, objects
  and the type system (TS interfaces, unions, `any`/`unknown`),
  control flow and errors, async and the event loop, the DOM
  and component model, and the per-framework mapping.
- `references/framework-semantics.md` — what each major source
  framework actually guarantees (rendering model, state,
  routing, server semantics — from the JS frameworks tracker),
  the tracker's Python-combination classes (a)–(e) and what
  each class means for a combined-app port, and the behaviours
  JS runtimes provide implicitly that Rust provides not at all
  unless the port adds them.

## The target shape (non-negotiable)

- **Core / surface split.** `crates/<name>-core` is
  framework-free: no UI framework, no web framework, no async
  runtime, no DOM or Node API in its `[dependencies]`
  (mechanical grep gate, as in `local-axum`). Domain types,
  validation bounds, state transitions, and the typed error
  enum live there and test without a browser, a server, or a
  runtime. `crates/<name>-surface` alone pins its framework
  with an exact `=` requirement and owns rendering, routing,
  event wiring, and the bootstrap. A dual-surface app (desktop
  + TUI, or web + desktop) follows the `local-gpui`
  dual-surface discipline: same core, same factored operations,
  a parity battery.
- **Wannier cell.** The port starts from a wannier cell / ardor
  scaffold of the matching kind (web service, web app, desktop
  dual-surface, CLI), never from a blank layout; the cell's
  decision tree decides the surface framework before any module
  is ported. Frontend ports decide the rendering target
  explicitly: native desktop (GPUI / egui), web via the estate
  web surfaces (Dioxus / Leptos / Yew), or server-rendered from
  an Axum-class surface — the original's rendering model
  (SPA / SSR / SSG / template enhancement, per the tracker) is
  the input to that decision, not an afterthought.
- **Edition 2024, workspace inheritance.** Every crate states
  `edition.workspace = true`, `version.workspace = true`,
  `license.workspace = true`; the values live once in
  `[workspace.package]` (`edition = "2024"`,
  `license = "Apache-2.0"`). Declare `rust-version` only when a
  real MSRV is known.
- **Pins.** Every substituted dependency is pinned `=<version>`
  in the one crate that owns that contact, with the crates.io
  census citation recorded in the port record (Stage 2, step
  0). `Cargo.lock` is committed; every gate runs `--locked`.

## The stage pipeline

### Stage 0 — Fathom census (no target code is executed)

Choose the census that matches what actually exists; the
fathom census record draws this line precisely, and crossing
it silently is how originals get lost.

1. **Source tree present:** `analyze_javascript_application`
   (per-module imports/exports, the module graph, Electron IPC
   where present). For Electron apps also `inspect_asar` /
   `extract_asar` over the shipped archives. TypeScript source
   is censused as source; its types are Stage 1 evidence, not
   decoration.
2. **Only build output present:** `census_js_bundle` over the
   output directory — file inventory (path, kind, bytes,
   SHA-256); entry points from HTML `script`/`modulepreload`
   references and the four recognised manifest formats (Vite
   `manifest.json`, webpack `asset-manifest.json`, esbuild
   metafile, Django `staticfiles.json`); the chunk graph
   (manifest edges including dynamic imports, plus statically
   resolved relative imports between generated files);
   `sourceMappingURL` pairing for file maps and inline `data:`
   maps; and the per-map recovered-source census (each original
   source's path with `sourceRoot` applied, embedded-content
   presence, byte and line counts, SHA-256). Files **with**
   maps: recover content with `recover_source_map_sources` —
   that recovered source is the porting source of record.
   Files **without** maps: the census gives a structural census
   (shape, minified heuristic) and a bounded string-literal
   census (URL-like strings aggregated) plus one explicit
   unknown — **their originals are not recoverable from the
   build output**. Such a module is a named porting blocker
   (re-derive its behaviour via the Stage 4 oracle, or obtain
   source); it is never reverse-guessed from minified text and
   called ported.
3. **Python backend + JS frontend:** also `census_combined_app`;
   its seam report (template references resolved or named
   unresolved, shared static manifests checked entry by entry,
   API routes joined across the seam after normalisation —
   `<converter:name>` / `{name}` / `:name` / `${...}` and
   all-digit segments all read as `{}`) is the contract list
   between this port and the Python port
   (`local-python-to-rust-porting`). JS-only routes and
   Python-only routes are each named — a JS-only route the
   backend never served is a finding, not a detail.
4. Record the census's stated limits in the port record:
   manifest coverage is the four formats above (an unrecognised
   JSON manifest is named an unknown, never guessed at); the
   string census retains URL-like strings only; runtime
   observation of JS apps is NOT-IMPLEMENTED in fathom — all
   census evidence is static.

Gate: census artefact(s) on disk, module inventory reconciled
against the module graph / chunk graph, every unrecoverable
module named as a blocker with its chosen resolution route.

### Stage 1 — Framework semantics

For each framework the census found, read its semantics in
`references/framework-semantics.md` (sourced from the JS
frameworks tracker: licence, maintenance, rendering model) and
write the *guarantees list*: React's render/re-render and
effect ordering, a meta-framework's data-loading contract
(Next.js / Nuxt / SvelteKit loaders, server actions, endpoints),
an htmx/Alpine app's server-rendered contract (the JS is an
enhancement layer — the behaviour lives in the backend's
templates, and the port decides template ownership first), a
Python-in-browser app's actual language (PyScript / Brython /
Transcrypt: the *behaviour* source is Python — port it under
`local-python-to-rust-porting`'s semantics and treat the JS as
a delivery shell). Maintenance matters: an EOL framework
(AngularJS, MooTools, Enyo class) means the port is also a
migration — its guarantees list is written from the app's
behaviour, not from living documentation. A guarantee with no
named Rust home is a Stage 2 design task.

### Stage 2 — Per-module port into a wannier cell

Port in dependency order over the census module graph (leaves
first), one module at a time, each landing green:

0. **Dependency substitution, checked first.** For every npm
   dependency the module needs, choose the Rust crate by
   census, not by memory or name resemblance: query the
   crates.io API for the exact crate name, record
   `max_stable_version` and `license`, confirm existence and
   maintenance before any code names it. The npm and crates.io
   namespaces do not correspond — a familiar name in one may
   be absent, squatted, or a different library in the other.
   No substitute → the behaviour is written in the core
   (bounded, tested) or the module is blocked by name.
1. State the module's contract in the core first: types (TS
   types are the first draft — then close every place the JS
   runtime was looser than its types: `any` leaks, optional
   chaining over values that can be `null` *or* missing,
   numeric strings), bounds, typed errors; then implementation;
   then tests (validation half / adversarial half).
2. Apply the idiom tables (`references/mapping-tables.md`) as
   behaviour mappings, closing each row's difference column.
3. Surface contact (DOM, rendering, HTTP, filesystem, timers,
   storage) lives in the surface crate only; the core takes
   time, randomness, and I/O results as parameters — JS code
   that called `Date.now()`, `Math.random()`, or `fetch`
   inline has hidden inputs, and the port makes every one of
   them explicit.

### Stage 3 — The phlow loop

Each module runs the phlow planner → coder → reviewer loop
(`local-flow-agent`): the planner states the module contract
and its differential cases; the coder ports; the reviewer
checks against this skill's contract checklist and the Stage 1
guarantees list — not against the JS text. Findings are cured
in the module, never carried as "known limitations".

### Stage 4 — Oracle differential against the original app

1. Golden corpus from the original: run the original app (its
   own environment; the one stage that executes it) over a
   fixed corpus — every route and entry point from the census,
   every user-visible state transition, boundary and
   adversarial inputs (empty, oversized, unicode-edge,
   ordering, rapid/duplicate events). For a frontend, the
   oracle artefact is: rendered output (HTML / DOM state /
   screenshots classed as fixture vs finished per estate
   discipline), network requests emitted, storage state, and
   console output, hashed per case. For a server, request /
   response as in the Python skill's differential.
2. Run the identical corpus against the Rust port and diff,
   with tolerated differences named *before* the run (rendering
   whitespace, generated ids, timestamps under an injected
   clock) and everything else treated as a defect.
3. JS-specific differential cases are mandatory where the
   module touches them: number formatting and precision
   (JS `number` is f64 with integer safety only to 2^53;
   JSON round-trips of large ids), string handling (UTF-16
   code units vs Rust's UTF-8 — indexing, length, slicing,
   emoji/surrogate pairs), equality (`==` coercion cases the
   original relied on, `NaN`, `-0`, `null` vs `undefined`),
   object key ordering, `Date` parsing/formatting leniency,
   and regular-expression dialect differences.
4. Whole-corpus re-run after every cure; zero unexplained
   differences is the gate, with executed-case counts stated
   and reconciled.

### Stage 5 — Close-out

Full gate in the cell: `cargo build --locked`,
`cargo test --locked`, clippy clean, core-purity grep gate,
parity battery where the app is dual-surface, and the port
record completed (census artefacts, guarantees lists,
substitution census, differential report, blockers and their
dispositions). The original tree is untouched throughout.

## Tiger Style contract checklist (every module, every port)

- [ ] Contracts first: accepted/rejected inputs, trust boundary,
      max work / memory / output / time — named and bounded
      with named constants carrying units. JS's unbounded
      arrays, strings, and `JSON.parse` of arbitrary depth are
      bound decisions in the port, stated per site.
- [ ] Errors are a typed enum in the core. JS throws anything
      (strings, objects, `undefined`); the port enumerates the
      values the original actually threw/caught and maps each
      to a variant or a named behaviour change. Unhandled
      promise rejections and swallowed `catch {}` blocks are
      findings, listed, never reproduced silently.
- [ ] No `panic!` / `unwrap()` on external data; assertions only
      for established invariants.
- [ ] Every hidden input is explicit: clock, randomness, locale,
      timezone, environment, network. JS ambient access
      (`Date`, `Math.random`, `localStorage`, `process.env`)
      becomes a parameter or a surface-owned service.
- [ ] Event and callback ownership is named: listeners,
      subscriptions, timers/intervals, and observers each have
      an owner and a teardown; a leaked `setInterval` in the
      original is a defect to name, not a behaviour to clone.
- [ ] `Send`/`Sync` and shared-state decisions are explicit
      where the original relied on the single-threaded event
      loop; "it was safe because JS is single-threaded" is a
      design finding, recorded.
- [ ] Tests: half validation, half adversarial; counts reported
      from the run.

## Failure modes (named; a port exhibiting one is not done)

- **Silent semantic drift** — compiles, happy path matches, and
  a JS semantic quietly changed: `==` coercion, `null` and
  `undefined` collapsing into one `Option::None` where the
  original distinguished them (absent key vs present-null is a
  JSON contract difference), UTF-16 length/index semantics,
  f64-to-int truncation vs JS's `| 0` / `Math.floor` choices,
  object key iteration order, prototype-chain property lookup
  resolving a value the Rust struct does not have, `this`
  binding in a callback, regex dialect, `Date` leniency.
  Cure: one differential corpus case per drift class the
  module touches.
- **Transliteration without behaviour** — component-for-component
  or class-for-class mirroring (a Rust struct per JS class,
  `Rc<RefCell<JsValue>>`-style universal values, hooks copied
  as shapes with their effect semantics dropped) that
  reproduces the text's shape and none of the framework
  guarantees from Stage 1. Catch: the reviewer checks
  guarantees; the differential is the gate.
- **Dependency substitution without a crates.io availability
  check** — assuming the npm package's name (or its obvious
  Rust analogue) exists on crates.io, is maintained, and does
  the same thing. Cure: Stage 2 step 0 is a hard gate; the
  port record carries the crates.io census line per
  substitution.
- **Build-output over-trust** — treating a bundle census as a
  source census: porting the *recovered* sources and silently
  omitting the unmapped files the census named unrecoverable,
  or guessing a manifest format the census named unknown.
  Cure: Stage 0 gate names every blocker and its route.
- **Type theatre** — trusting the TS types as the contract
  where the runtime accepted more (JSON from the network is
  not the interface it was typed as). Cure: validation lives
  in the core at every boundary the original crossed with
  external data, whatever the types claimed.
- **Framework leak into the core** — DOM, UI-framework, or
  runtime types in the core crate. Catch: the grep gate, every
  module gate.

## Validation

This skill is validated by the estate adapt validation:
gunsmith `adapt-verify` (adapt-check/1, AC-01…AC-10) run on
primo against this skill's directory, with the verdict and the
per-check lines filed in the lane record
(`~/workspace/porting-skills-20261215/RECORD.md`).
Discoverability is checked with `muse.skill_search` for
"javascript to rust porting". The skill's own method is
exercised by its Stage 4 differential requirement on every
port it governs; a port that skips the differential has not
used this skill, whatever it claims.

## Gate list

- Census: fathom census artefact(s) on disk; module inventory
  reconciled; unrecoverable modules and unknown manifests
  named as blockers with routes.
- Substitution: crates.io census line (name,
  `max_stable_version`, licence) recorded per substituted
  dependency.
- Per module: core-first build + tests green (`--locked`),
  core-purity grep gate clean, phlow reviewer pass.
- Differential: whole-corpus run, zero unexplained
  differences, counts reconciled; JS drift-class cases present
  for every class the port touches.
- Close: full build + test + clippy clean; parity battery
  green where dual-surface; port record complete.
