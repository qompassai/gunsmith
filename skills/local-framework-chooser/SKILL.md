---
name: local-framework-chooser
description: >-
  Choose the estate framework surface for a new Rust build and start it in
  the estate shape: a decision table over the 25 code-frameworks skills
  (axum, actix, loco, rocket, poem, warp, salvo; leptos, dioxus, yew,
  sycamore; slint, egui, iced, tauri, relm4, gpui; ratatui; bevy, fyrox,
  macroquad; clap; uniffi; embassy, rtic), selection criteria in stated
  order, the core+surface scaffold gate, and each member's pinned version
  and headless test route. Trigger when starting a new Rust service, app,
  site, tool, game scene, or embedded build; when the request names a job
  but no framework — "build me a service", "I need a small app for this",
  "what should this be written in", "make a tool that…" — or when two
  framework skills both seem to fit and the choice needs criteria, not
  taste.
metadata:
  origin_lane: skills-pilot-b-20261216
  content_label: sfw
  category: code-frameworks
---

# Framework Chooser — which surface for this job

## 1. Plain-English version

The estate has one skill per framework surface, all written in the same
core+surface shape. That is a strength once the right one is picked and a
trap before: twenty-five parallel descriptions, most of them containing
the words "web service" or "desktop app", cannot select among themselves.
This skill is the selection. You state the job, walk the decision table
in §3 in the stated order, land on exactly one member skill, and start
the build through that member's own checked procedure. "Done" means the
choice is recorded with the criteria that made it, the scaffold exists in
the estate shape, and the member's headless test route runs green.

If the user or the existing code already names the framework, do not use
this chooser — go straight to the member skill. The chooser exists for
the moment before a framework is named.

## 2. Parameters

Set these from the request before opening the table; each has the
example the estate last used.

| parameter | what it is | example |
|---|---|---|
| JOB | the artefact being started, in the user's words | "a small service that grades submissions" |
| TARGET | where it runs: server process / browser / desktop window / terminal / game loop / microcontroller / inside another language's process | server process |
| STACK_NEIGHBOURS | the estate surfaces this one must agree with (same site, same fleet, same repo family) | qompass.ai → leptos gravity |
| WEIGHT | full-stack (DB + auth + jobs in scope) vs the lightest surface that covers the job | lightest |
| HOST_RULE | any host ruling or engine doctrine that constrains the pick (Fyrox host titles, torogao/lumen native-tooling doctrine) | none |

## 3. Decision table

Walk the criteria **in this order**; the first criterion that decides,
decides.

1. **Runtime target.** The family is chosen by where the artefact runs,
   never by preference: server process → web services; browser → web
   frontends; desktop window → native UI; terminal → TUI; game loop →
   games; microcontroller → embedded; another language's process → FFI.
2. **Incumbent gravity.** If STACK_NEIGHBOURS names a surface the estate
   already runs (qompass.ai is leptos; the MCP-era services are axum /
   actix), match it unless a named constraint forbids it. A second
   framework for the same job is a defect, not variety.
3. **Shape weight.** A full-stack framework (loco) is chosen only when
   DB + auth + background jobs are actually in the job. Otherwise the
   lightest surface that covers the job wins.
4. **Test route.** Every member carries a documented headless test
   route. If the job cannot be exercised headlessly in the surviving
   candidate, name that as a defect in the record — never switch
   silently to a weaker-tested surface.

### 3.1 Web services (server process)

| job shape | choose | pin |
|---|---|---|
| default HTTP service; tower ecosystem, extractor model, typed errors | `local-axum` | axum =0.8.9, tokio =1.54.2 |
| actix App/actor model; neighbouring service already on actix | `local-actix` | actix-web =4.23.0 |
| full-stack app: DB, auth, jobs, mailers in scope (Rails-shaped) | `local-loco` | loco-rs =1.4.0 |
| ergonomic macro routes and guards; quick service, prototype-grade | `local-rocket` | rocket =0.5.4 |
| OpenAPI-centred service, one Route table | `local-poem` | poem =3.1.12 |
| functional filter composition, minimal surface | `local-warp` | warp =0.4.4 |
| router-tree with depot middleware, OpenAPI support | `local-salvo` | salvo =1.3.0 |

### 3.2 Web frontends and sites (browser)

| job shape | choose | pin |
|---|---|---|
| static site, islands-first, prerendered to dist/ (the qompass.ai shape) | `local-leptos` | leptos =0.8.23 |
| full web app: component tree + SSR in one framework | `local-dioxus` | dioxus =0.7.10 |
| component frontend, function components + html!, SSR feature | `local-yew` | yew =0.23.0 |
| fine-grained reactive frontend, render_to_string test route | `local-sycamore` | sycamore =0.9.4 |

### 3.3 Desktop and native UI (desktop window)

| job shape | choose | pin |
|---|---|---|
| the estate game face; declarative .slint UI | `local-slint` | slint =1.19.1 |
| immediate-mode tool UI; fastest surface to stand up | `local-egui` | egui =0.38.0 (via eframe) |
| Elm-architecture desktop app (new/update/view) | `local-iced` | iced =0.14.0 |
| web frontend shipped in a desktop window (webview) | `local-tauri` | tauri =2.13.1 |
| native GTK4 desktop app | `local-relm4` | relm4 =0.11.0 |
| GPU-accelerated pro tool with twin GUI + TUI surfaces | `local-gpui` | gpui =0.3.0 |

### 3.4 Terminal, games, CLI, FFI, embedded

| job shape | choose | pin |
|---|---|---|
| terminal user interface | `local-ratatui` | ratatui =0.30.2 |
| ECS game scene, headless-testable | `local-bevy` | bevy =0.20.1 |
| Fyrox engine scene (host-ruling titles only) | `local-fyrox` | fyrox =1.0.1 |
| minimal 2D game loop; jam or prototype | `local-macroquad` | macroquad =0.4.16 |
| command-line tool with subcommands | `local-clap` | clap =4.6.10 |
| Rust core consumed from Swift/Kotlin/other languages | `local-uniffi` | uniffi =0.33.0 |
| embedded async tasks (executor + #[task] pairs) | `local-embassy` | embassy-executor =0.10.0 |
| hard real-time, interrupt-driven priority scheduling | `local-rtic` | rtic =2.4.0 |

## 4. The gate stack

Every gate in order; a gate this chooser cannot run is a hand-off to
the member skill, named, never dropped.

1. **Selection recorded.** The record names JOB, TARGET, the criterion
   (1–4) that decided, and the member chosen. A pick without its
   deciding criterion fails this gate.
2. **Pin agreement.** The surface crate pins the framework at exactly
   the version in §3 / the member skill. A different version is an
   upgrade act under the member skill's own procedure, not a scaffold
   choice.
3. **Estate shape.** Framework-free core crate (domain logic, typed
   errors, no framework names); the surface crate alone depends on the
   framework. Scaffold from the ardor scaffold / wannier cell per the
   member skill's checked creation procedure.
4. **Headless test route green.** The member skill's documented
   headless route (oneshot / SSR render / Context::run_ui / counted
   App::update / try_parse_from, per member) runs and passes before
   the build is called started.
5. **One framework per job.** The workspace contains no second
   framework pin for the same job; a deliberate migration names the
   old surface's removal in the same act.

## 5. Which sibling skill, when

The route table proper — every member of the family, grouped by the
decision that selects it. Load exactly one for a build; load a second
only to *compare* at gate 1, and say so.

- **Web services:** `local-axum` (default), `local-actix` (actix
  gravity), `local-loco` (full-stack weight), `local-rocket`
  (ergonomics/prototype), `local-poem` (OpenAPI-centred), `local-warp`
  (filter composition), `local-salvo` (router-tree middleware).
- **Web frontends:** `local-leptos` (SSG sites), `local-dioxus` (full
  web apps), `local-yew` (component frontend), `local-sycamore`
  (fine-grained reactive).
- **Desktop:** `local-slint` (game face), `local-egui` (tool UI),
  `local-iced` (Elm architecture), `local-tauri` (webview window),
  `local-relm4` (GTK4), `local-gpui` (dual GUI+TUI pro tool).
- **Terminal:** `local-ratatui`.
- **Games:** `local-bevy` (ECS scenes), `local-fyrox` (host-ruling
  scenes), `local-macroquad` (minimal loops).
- **CLI:** `local-clap`.
- **FFI:** `local-uniffi`.
- **Embedded:** `local-embassy` (async tasks), `local-rtic` (hard
  real-time).

Neighbouring families this chooser does **not** route: MCP servers
(`local-mcp-lifecycle`, fleet-ops), game production process (ardor and
the studio skills, game-production), and engine work in torogao/lumen
themselves — those are not framework surfaces and are never chosen here.

## 6. Exit conditions

The task ends when: the selection is recorded with its deciding
criterion; the scaffold exists in the estate shape at the member's
pinned version; and the member's headless test route passes. The
record that seals it is the build's own lane record, which cites this
chooser and the gate-1 line.

Non-exits: a compiling scaffold with no test route run; a pick made by
taste with no criterion named; two frameworks pinned for one job "to
try both" — comparison happens at gate 1 on paper, not in the tree.

## 7. Failure-mode catalogue pointer

The family's proven failures are the parallel-description failures:
near-identical member descriptions cueing the wrong surface (a warp
pick for a tower job), version drift between the chooser's table and a
member's pin (the member skill governs; report the drift), and
full-stack weight chosen for a lightest-shape job. This section is the
pointer; per-framework failure modes live in the member skills
themselves and are not duplicated here.
