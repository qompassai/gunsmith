# Framework semantics — what the JS/TS original guarantees

Companion to `local-js-to-rust-porting`, Stage 1. Sourced from
the JS frameworks tracker
(`~/workspace/js-frameworks-wannier-20261215/TRACKER.md`,
census of Wikipedia's comparison of JavaScript frameworks plus
estate supplements, 2026-12-15). Rendering model and
maintenance below are the tracker's fields; the guarantees are
what user code relies on, stated as what the port must
reproduce or deliberately name absent.

## The Python-combination classification (tracker, first-class)

A combined app is the common case, and its class decides the
port's architecture:

- **(a) SPA-FRONTEND** — the JS app is routinely served against
  a Python API backend (React / Vue / Angular / Svelte over
  Django REST framework, Django Ninja, FastAPI, Flask). Port:
  the API contract (from `census_combined_app`'s joined routes)
  is shared; the two ports proceed independently against it.
- **(b) TEMPLATE-BRIDGE** — htmx, Alpine.js, Stimulus, Turbo,
  jQuery: the JS enhances server-rendered pages from a Python
  template stack. Port: the server-rendered behaviour is the
  app; decide template ownership (usually the backend port)
  before touching the JS.
- **(c) PYTHON-IN-BROWSER** — PyScript, Brython, Transcrypt,
  Anvil: Python itself runs or is compiled in the browser.
  Port: behaviour source is Python; use the Python skill's
  semantics; the JS is a delivery shell.
- **(d) FULL-STACK-REPLACEMENT** — Next.js, Nuxt, SvelteKit,
  React Router framework mode, Fresh: the framework's own
  server tier may have replaced (or be replacing) the Python
  tier. Port: first establish, from the census and the app,
  which tier actually owns each route's data — the tracker
  marks these (a)+(d), and guessing wrong ports the wrong app.
- **(e) NONE** — no meaningful Python combination (Ext JS,
  Webix, Dojo class): port standalone; do not invent a seam.

## SPA tier

- **React** (MIT, active; SPA, SSR via meta-frameworks; class
  (a), the most prevalent Python pairing in the tracker):
  guarantees are render purity assumptions, effect ordering
  (mount/update/cleanup, double-invoke in dev StrictMode is
  not production behaviour), key-based identity in lists, and
  context propagation. The port states state ownership per
  component subtree before mapping anything.
- **Vue.js** (MIT, active; SPA + SSR; (a) co-flagship):
  reactivity is proxy-based tracking — dependency sets are
  implicit; the port enumerates what actually triggers updates
  for shared state. Also the standard progressive step-up
  inside server-rendered templates (a (b)-flavoured usage —
  classify per app, not per logo).
- **Angular** (MIT, active; SPA + built-in SSR; (a)): DI
  scopes, RxJS subscription lifetimes, and change-detection
  assumptions are the guarantees. **AngularJS** (MIT, EOL —
  support ended, 1.8.3 Apr 2022): historical (a); port from
  behaviour; digest-cycle semantics are the app's, not the
  framework's living contract.
- **Svelte** (MIT, active; compiled SPA, SSR via SvelteKit;
  (a)) and **SolidJS** (MIT, active; (a), thinner Python
  evidence): fine-grained reactivity — the guarantee is *which*
  updates are granular; the port states its update granularity
  as a decision.
- **Preact, Qwik, Ember.js, Backbone.js**: (a) with the
  tracker's evidence caveats; Qwik's resumability and Ember's
  FastBoot SSR are their distinguishing guarantees, named per
  app. Backbone is the Tastypie-era (a) — treat as legacy-first.

## Meta-framework tier ((a) + (d))

- **Next.js** (MIT, active; SSR/SSG/RSC): server components,
  server actions, and route handlers mean part of the "frontend"
  is a server. Its data-loading contract (fetch caching,
  revalidation) is observable behaviour.
- **Nuxt** (MIT, active; Vue's meta-framework): Nitro server
  endpoints are the (d) surface; composables carry SSR/CSR
  duality semantics.
- **SvelteKit** (MIT, active): `load` functions (server vs
  universal), form actions, and endpoints — the split is the
  contract.
- **React Router v7 / Remix** (MIT, active / transitioning into
  React Router): loaders and actions in framework mode are a
  server data layer; SPA mode is plain (a).
- **Astro** (MIT, active; SSG + islands): the guarantee is
  zero-JS-by-default with island hydration boundaries; build-time
  content sourcing from headless Python backends (Wagtail/Django)
  is its (a) pattern. **Gatsby** (MIT, declining): build-time
  GraphQL sourcing; treat as SSG with a data-layer contract.

## Template-enhancement tier (class (b))

- **htmx** (0BSD, active): attributes declare requests and swap
  strategies; the server returns HTML fragments. The contract
  list is: triggers, targets, swap modes, and the fragment
  shapes — all server-owned.
- **Alpine.js** (MIT, active; supplement): declarative behaviour
  in markup over server HTML; the standard htmx companion.
- **Stimulus / Turbo** (MIT, active; Hotwire): controllers bind
  to existing HTML; Turbo Drive/Frames/Streams move navigation
  and partial updates to server-rendered HTML over the wire.
  Named Python evidence in the tracker: the django-turbo-response
  and django-htmx packages — their presence in an app is the
  tell that the backend port owns these contracts.
- **jQuery** (MIT, slow; v4 long in beta per tracker): the
  original enhancer; Django's own admin ships it. In a port it
  is almost always incidental DOM glue over a (b) app — classify
  the app, not the library.

## Python-in-browser tier (class (c))

- **PyScript** (Apache-2.0, active): CPython in the browser via
  Pyodide/MicroPython (WASM). **Brython** (BSD-3): a Python
  implementation written in JS. **Transcrypt** (Apache-2.0,
  slow): Python compiled to JS. **Anvil** (proprietary platform):
  Python client (Skulpt) + Python server. In every case the
  behaviour source is the Python code; the tracker's class is
  the instruction to switch skills for semantics and keep this
  skill for the delivery/census questions.

## Server and shell tier

- **Fresh** (MIT, active; Deno, SSR + islands; (d)): adopting
  it replaced the Python tier; its route/middleware semantics
  port to the Axum-class surface like any server framework.
- **Electron** (censused by fathom's JS tools, incl. IPC and
  asar): main/renderer trust split, IPC channel names and
  payloads, and the preload surface are the guarantees; the
  port's shell decision (Tauri vs native) is made against them.

## Maintenance as a porting input (tracker field)

Active rows port against living docs; `slow`/`legacy` rows
(Backbone, Knockout, jQuery, Dojo) port against the app's own
tests and behaviour first; EOL rows (AngularJS, Enyo, MooTools,
Prototype/script.aculo.us, SproutCore) port as migrations —
expect undocumented reliance on framework quirks, and let the
Stage 4 differential, not documentation, arbitrate.
