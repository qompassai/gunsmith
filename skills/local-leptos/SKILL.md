---
name: local-leptos
description: >-
  Work on Leptos 0.8 sites in the estate's shape — above all
  qompass.ai: a cargo-leptos SSG prerendered to a static dist/ by an
  axum build-time binary. Covers the islands-first shape decision,
  the checked page-add procedure (page file, mod.rs registration,
  app.rs route, prerender reachability, nav entry, data module),
  CSP-hash discipline for the hydration bootstrap on Leptos
  upgrades, the split WASM profile, WASM-size measurement and
  budgets, and the hydration-complete contract plain-JS subtrees
  (orcid.js) depend on. Use when adding or changing a page on
  qompass.ai, scaffolding from the Rust × Leptos SSG wannier cell,
  upgrading Leptos, or chasing a WASM-size or CSP regression.
  Trigger keywords: leptos, qompass.ai, islands, hydrate,
  prerender, cargo-leptos, CSP hash, wasm bundle.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Leptos — the estate SSG contract (qompass.ai + the wannier cell)

One job: Leptos work in this estate follows one shape — a mostly
static site, prerendered to files, hydrating only its interactivity
— and the procedures that keep that shape true are written down
here, so a page-add, a Leptos upgrade, or a size regression is a
checked drill instead of rediscovered knowledge.

Authored 2026-12-09 as the companion to the Rust × Leptos SSG
wannier cell (branch `pax/wannier-fw-leptos-20261209` in the primo
wannier mirror). Sources of record: the Leptos review
(`~/workspace/leptos-review-20261209/REVIEW.md` — measured baseline,
findings F1–F6, candidates C1/C2) and the live site tree
(`~/workspace/qompass-ai-site-src/`). Where the cell's pattern and
this skill ever disagree, the review plus live site evidence
govern, and the disagreement is named, not silently resolved.

## References index

Load this body first; open references on demand.

- `references/islands.md` — the Islands pattern in depth: the
  book's mechanics (`islands` feature, `hydrate_islands`,
  `#[island]`), its measured example, and what islands mode
  changes about navigation and bundle growth.
- `references/binary-size.md` — the book's WASM binary-size
  checklist (profile split, compressed serving, nightly
  build-std, code splitting) with the estate's measured numbers
  and the measurement protocol.
- `references/hydration-bugs.md` — the hydration-bug catalogue:
  the book's cases, the estate's marker-node case behind the
  hydration-complete contract, and the checks that were run and
  came back clean.
- `references/docs-digest.md` — the version-pinned (0.8.23)
  digest of the official Leptos docs added by the Rust framework
  templates programme (W2 Leptos lane, 2026-12-12): core
  types/traits and entry points, the idiomatic bootstrap, the
  component/render model, the error model, the documented
  headless SSR test route (`RenderHtml::to_html`), the full
  feature graph, and the core/surface split notes — every claim
  cited to its official page (URL + section).

## 1. The shape of record

- Versions: leptos **0.8.22** / leptos_router 0.8.17
  (Cargo.lock), cargo-leptos **0.3.11**, toolchain
  **nightly-2026-10-30** with `rust-src`. The Leptos Book teaches
  this same 0.8 line — there is no version gap; everything here
  is practice the pinned version already supports.
- Shape: the axum binary (feature `ssr`) is a **build tool**. It
  serves the app locally while `scripts/prerender.sh` scrapes a
  fixed-plus-content-derived route list into `dist/`; vongola
  serves the statics. There is no live Leptos server in the
  serving path, so server functions, streaming SSR modes, and
  live-SSR patterns do not apply (see §10).
- Measured baseline (2026-12-09, REVIEW §1): 154 prerendered
  pages; WASM bundle **3,829,997 B raw** in `dist/`
  (4,380,676 B in the live build, served uncompressed);
  **7 of ~45** source files use any signal; `#[island]` 0,
  `#[lazy_route]` 0, `<Suspense>` 0, `#[server]` 0 today.

## 2. Shape decision — islands first

For a mostly-static SSG, **islands mode is the default shape**:
pages render on the server; only components marked `#[island]`
ship WASM and hydrate. The book's rule is the reason: in islands
mode, WASM size grows with interactivity, not with content
(`references/islands.md`).

Decision test, run before writing a component:

1. Count what is actually reactive. If the interactive surface
   is small and enumerable (on qompass.ai today: the reactive
   compass, quizzes, trainer, glossary, timeline, identity
   widget — the 7 signal-using files), the page is an islands
   page. Content — prose, tables, lists, embedded data — is
   server-only components, never a reason to hydrate.
2. A component earns `#[island]` by owning client-side state or
   events, not by being complicated. A static component with a
   large view tree is still server-only.
3. Full hydration (`hydrate_body` over the whole app) is the
   exception: it is what the live site runs today, and the
   review's central finding (F1) is that this shape — 154 pages
   paying one 3.83 MB bundle so 7 files can be reactive — is the
   anti-pattern for an SSG. Reach for full hydration only for a
   genuinely app-like surface where most of the tree is reactive,
   and say so in the work's record.

Named consequence of islands mode: `<A>` client-side routing
becomes full-page navigation between routes. For a prerendered
SSG that is arguably its correct shape, but it is a behaviour
change — on the live site it rides the S2 adoption ruling
(DECISION-OWED `leptos-site-islands-adoption`), not a lane's
unilateral call.

## 3. The page-add procedure — one checked drill

Adding a page to qompass.ai touches six places today. All six,
in order, every time:

1. **Page component** — new `src/pages/<name>.rs` carrying a
   `#[component]`. Static by default (§2); it earns reactivity,
   not the reverse. Match the neighbouring pages' structure
   (`<section class="page">`, `<Title>` per page).
2. **Module registration** — declare the module in
   `src/pages/mod.rs`.
3. **Route** — add the `<Route path=path!(...) view=...>` in
   `src/app.rs`. Slug families ride a dispatch component
   (`/research/:slug`, `/standards/:slug`, `/solutions/:slug`,
   `/solutions/mcp/:name`) — a new member of a family needs no
   new route, only its content/data entry.
4. **Prerender reachability** — a route the prerender never
   visits does not exist in `dist/`. Exactly one of:
   - a fixed entry in the `ROUTES` list in
     `scripts/prerender.sh`;
   - a content loop: a `content/projects|manuscripts|apps/*.toml`
     with `ready = true`, or a `content/tiger-style/*-reference.md`
     (build.rs enforces file stem == slug);
   - an index-scrape family: the page is linked from its index
     and the script scrapes the links (field notes via `NOTES`
     in `src/pages/field_service.rs`; solutions and MCP pages
     via `SOLUTIONS` / `MCP_SERVERS` in
     `src/pages/compass_services.rs`).
   A missing step 4 is the classic silent failure: the route
   works under `cargo leptos serve` and 404s in production.
5. **Nav entry** — top-level pages join the `Header` nav in
   `src/app.rs`. Slug-family members ride their index page and
   take no nav entry.
6. **Data module, where the page carries data** —
   `src/<name>_data.rs`, generated by `build.rs` from
   `content/`, registered in `src/lib.rs`. Never hand-edit a
   generated data module. The standing counterexample is the
   hand-maintained `MCP_SERVERS` const in `compass_services.rs`
   — a stale census mirror; the registry programme replaces it
   with census-generated data (REVIEW S5). Do not start a second
   hand-maintained const.

Close-out checks, all of them:

- `cargo leptos build --release` clean under the crate's lint
  block (the strict-clippy policy in `Cargo.toml` is estate
  standard, not decoration).
- `scripts/prerender.sh` completes and `dist/<route>/index.html`
  exists for the new route.
- The Playwright suite is green — 46 tests including the
  per-route CSP sweep (§4).
- The header search index regenerates inside `prerender.sh`
  (`scripts/generate-search-index.py`); a page absent from
  search is a data problem (step 6), not a script problem.

Renaming a route is not done until its redirect ships:
`prerender.sh`'s `write_redirect` entries are how old addresses
survive on a static host.

## 4. CSP-hash discipline

`src/main.rs`'s `CONTENT_SECURITY_POLICY` pins Leptos' inline
hydration bootstrap by SHA-256 hash (four hashes today) instead
of weakening the policy with `'unsafe-inline'`; `deploy/Caddyfile`
carries the same value at the edge. The two stay in sync — that
is a source comment in `main.rs` and a standing rule here.

On **any** Leptos upgrade, islands switch, or hydration change,
the bootstrap script bodies change and the e2e CSP sweep fails
on every route. That failure is the procedure working:

1. Build, then extract each inline script's exact bytes from
   the built `dist/` HTML.
2. Hash each (SHA-256, base64) and replace the `script-src`
   hashes in `main.rs`.
3. Mirror the identical policy into `deploy/Caddyfile`.
4. Re-run the sweep to green before the upgrade is called done.

Rules that do not bend:

- `'wasm-unsafe-eval'` is present on evidence (without it,
  `WebAssembly.instantiateStreaming` violates the policy and
  hydration is dead — the capture is quoted in `main.rs`). It
  permits WASM compilation only; JS `eval` stays forbidden.
- Never make a CSP failure go away with `'unsafe-inline'`. A
  hash that will not pin is a finding, not an inconvenience.
- The metric this discipline defends: zero CSP surprises per
  Leptos version bump (REVIEW §3, C2 proxy (b)).

## 5. Profile discipline

The book's split (*Binary Size*, item 2): a dedicated
`[profile.wasm-release]` (`opt-level = 'z'`, `lto = true`,
`codegen-units = 1`) wired through
`lib-profile-release = "wasm-release"` in
`[package.metadata.leptos]`, while the server build keeps a
speed profile.

Site state, stated honestly: today one shared
`[profile.release]` (`opt-level = "z"`, fat LTO) covers both
the WASM lib and the server binary, and both `src/main.rs` and
`src/lib.rs` carry `#![recursion_limit = "256"]` workarounds
whose comments blame the fat-LTO server build's query-depth
overflow. The server is a prerender tool — it runs the route
list once per deploy — so it pays a size profile it does not
need on every deploy.

- New Leptos SSG work (the wannier cell) carries the split from
  the start.
- On the live site the split is improvement item S3, gated on a
  primo build-time measurement (DECISION-OWED
  `leptos-profile-split`). Do not claim the site has the split
  until S3 lands and is measured, and do not retire the
  `recursion_limit` workarounds until a build without them
  proves they are no longer needed.

## 6. WASM-size discipline

- **Measure raw bytes**: `dist/pkg/qompass-ai.wasm`, and the
  per-page first-load total. Ratios measured 2026-12-09:
  gzip 0.368×, brotli 0.263× of raw — report the raw number;
  a compressed figure without its raw base is not a measurement.
- **Budgets**: the cell's demo gate is **≤ 250 KB raw** for its
  one-island page (Owner-ruled hard gate: the cell either proves
  the islands shape at scaffold scale or it does not land). The
  live site's islands-adoption gate is **≤ 800 KB raw** with the
  e2e suite green (S2). Full-hydration contrast: 3,829,997 B.
- **What grows the bundle**: under full hydration, everything —
  view code plus embedded content (733 KB of page-component
  source, 1.6 MB under `content/`, generated data modules) is
  compiled into the one bundle every visitor downloads. In
  islands mode only islands and their dependencies ship.
- **Serving**: WASM goes out compressed, always (book,
  *Deployment*). Live state 2026-12-09: HTML/CSS/JS are gzipped
  at the edge, the WASM is not — 4,380,676 B on the wire where
  ≈1.15–1.61 MB would do. That fix is S1, a vongola config act
  and Owner-gated (DECISION-OWED `leptos-wasm-edge-compression`):
  a lane surfaces the measurement; it does not unilaterally
  change serving config.
- **build-std + `panic=immediate-abort`**: the preconditions are
  met (nightly pin, `rust-src` installed) and the book gives no
  number. It is a pilot-measured experiment (S4), adopted only
  on a measured reduction with the suite green — never a
  promised saving, never a default.

## 7. `#[lazy_route]` — the fallback lever, not the first

`cargo leptos build --split` with `#[lazy]` / `#[lazy_route]`
splits per-route WASM chunks (book, *Binary Size → Code
Splitting*), with the book's own warning that the feature is
new and "we may still be ironing out bugs."

Reach for it when:

- the islands shape has been tried and failed its gate, or
- one route carries heavy route-specific interactivity that is
  genuinely router-level (not expressible as an island) and
  would otherwise tax every page's shared bundle.

Cost on this shape: routes here are files scraped by a
prerender script; lazy chunks reintroduce per-route client
loads that islands mode avoids entirely for static pages. It
is recorded as the S2 fallback in the review — not a template
feature and not a default until it is proven on the site.

## 8. The hydration-complete contract (plain-JS subtrees)

The site carries plain-JS pieces that own DOM subtrees —
`public/js/orcid.js` owns the two ORCID lists on `/research`;
`stepper.js` and `search.js` ride the same shell. They are
islands in everything but name, and one contract fences them
from the hydration walk:

- `src/lib.rs`'s `hydrate()` runs `hydrate_body(App)`, then
  `signal_hydration_complete()`: it dispatches the window event
  `qompass:hydrated` and sets the `__qompassHydrated` flag.
- Why: hydration consumes tachys' region markers (emitted in
  SSR HTML as bogus-comment nodes) as it walks. A script that
  replaces those nodes mid-walk leaves the walker facing a node
  of the wrong type and it panics in
  `tachys::hydration::failed_to_cast_marker_node`
  (`references/hydration-bugs.md`). `hydrate_body` walks
  synchronously, so on return every marker is consumed and the
  DOM is safe to mutate. The flag covers scripts that evaluate
  after the walk; the event covers scripts already waiting.

Rules:

- Any plain-JS subtree owner gates its DOM mutation on this
  contract: check the flag if you run late, listen for the
  event if you run early. Never mutate marker-bearing DOM
  before the signal.
- Copy the `lib.rs` shape for new contracts; do not invent a
  second signalling mechanism.
- **Islands caution**: `hydrate_islands` changes completion
  semantics versus `hydrate_body`. If the site adopts islands
  (S2), this contract must be re-proven by the e2e suite, not
  assumed to carry over.

## 9. Prerender discipline

- `scripts/prerender.sh` is the deploy gate, not a convenience:
  fixed `ROUTES` + content loops + index scrapes (§3 step 4).
  Its scrape guards fail loudly when a family finds zero links
  — respect them; a guard firing means the index and the
  content disagree, which is the finding to fix.
- `ready = true` in a content TOML is the publish flag; an
  unready page is deliberately unpublished, not broken.
- `dist/` readability is enforced in the script (chmod `a+rX`
  normalization + a refusal to ship an unreadable dist).
  Lesson of record, 2026-10-12: agent-copied assets arrived
  with owner-only modes and the edge answered 403 for every
  project mark while the pages served fine. Never bypass the
  normalization to save a minute.

## 10. Checked against the book — not findings

Estate practice already matches the book on these; do not
"fix" them (REVIEW F6):

- Static lists render with `.map().collect_view()`; keyed
  `<For>` is for dynamic lists, and this site's lists are
  static at prerender.
- No `<ErrorBoundary>`: with no async resources, a render error
  fails the prerender build — a stronger gate than a runtime
  boundary.
- No `<Suspense>` / resources: all data is compile-time.
- No `#[server]` functions: there is no live server in the path.
- Styling is plain CSS via cargo-leptos `style-file` — the
  book's first-listed approach; scoped-CSS frameworks offer no
  measurable movement on a 64 KB stylesheet.
- Testing is wasm-bindgen-test plus the Playwright suite;
  metadata is `MetaTags` in the shell plus `<Title>` per page.

## 11. The framework template set (W2 lane, 2026-12-12)

Added by the Rust framework templates programme, wave W2 (record:
`~/workspace/rust-framework-templates-20261212/W2-Leptos-RECORD.md`).
Census of record: CENSUS.md row 9 — Leptos, crate `leptos`,
version of record **0.8.23** (`"max_stable_version": "0.8.23"`,
crates.io API), licence `"license": "MIT"`. This skill predates
the programme (it is the ANATOMY §(a) shape precedent, authored
for the qompass.ai SSG shape above); the W2 lane extends it with
the template set below rather than replacing it — the two shapes
coexist: §1–§10 govern the qompass.ai SSG site; this section
governs the generic core/surface web-app template.

- **Template shape:** a Cargo workspace — a framework-free core
  crate (validated domain service + typed errors, unit +
  adversarial tests, no framework dependency — mechanical grep
  gate on its `[dependencies]` section) and a surface crate that
  alone pins `leptos = "=0.8.23"` with exactly one rendering-mode
  feature (`ssr` in the template; never two modes in one target),
  builds the component tree with `#[component]` + `view!`, and is
  tested headlessly via the documented SSR route
  (`RenderHtml::to_html` under `Owner::new().with(...)`) with
  assertions on the rendered HTML, including an escaping test for
  markup-bearing core data. Edition 2024, `license =
  "Apache-2.0"` in every estate package, toolchain pin
  nightly-2026-09-25. Full digest: `references/docs-digest.md`.
- **Artefacts:** ardor scaffold `ardor/scaffolds/leptos-web-app/`;
  wannier cell `cells/rust/templates/leptos/web-app`; boudoir
  link-record `fw-leptos` (`catalogue/templates/fw-leptos.json`).
- **Procedures:** create-from-scaffold, add-a-component, and
  upgrade-the-version follow the digest §7–§8 discipline: state
  the domain in the core first (with tests), components render
  core state (never own it), an SSR test per new component, and a
  version upgrade is a census re-run + pin change + lockfile +
  full gate, never a silent bump.
- **Template pitfalls** (beyond §10): Leptos types/signals
  leaking into the core crate; two mode features in one target;
  pre-0.7 `leptos::ssr::render_to_string` imports (0.8 renders
  via `RenderHtml::to_html`); rendering outside a reactive
  owner; `nightly`-only signal call syntax in portable code;
  raw-HTML injection of core data (the renderer's interpolation
  escaping is the contract).
