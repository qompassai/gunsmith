# Hydration bugs — catalogue and the estate's contract

Sources: The Leptos Book, *Hydration Bugs*, as ingested by the
Leptos review (`~/workspace/leptos-review-20261209/REVIEW.md`,
finding F6), and the estate's own contract in
`~/workspace/qompass-ai-site-src/src/lib.rs`.

## The mechanism underneath most of them

SSR HTML carries tachys **region markers** — bogus-comment
nodes that delimit the dynamic regions of the view. Hydration
walks the DOM consuming those markers to bind the client view
to the server-rendered nodes. Anything that makes the walked
DOM differ from what the walker expects — a node replaced,
removed, or of the wrong type at a marker position — breaks
the walk, typically as a panic in
`tachys::hydration::failed_to_cast_marker_node`.

Corollaries that prevent most instances:

- Server and client must render the **same** view for the
  same state; a branch that differs between SSR and hydration
  (time, randomness, environment checks) is a mismatch waiting
  for its route to be visited.
- Nothing outside Leptos may mutate marker-bearing DOM until
  hydration has finished consuming it (the estate's contract,
  below).

## The book's cases

- **`<table>` / `<tbody>`**: browsers foster-parent and
  restructure table content, so a view that renders table
  internals without the structure the browser expects arrives
  at hydration already rearranged. Estate check (2026-12-09):
  tables in `src/pages/fathom_doc.rs` and
  `src/pages/field_service.rs` carry `<tbody>` — **no live
  instance found**. Keep it that way: table views carry their
  full structure explicitly.
- **Marker/DOM interference**: third-party scripts, browser
  extensions, and the site's own plain-JS pieces are all
  suspects when a walk panics; the estate's own case below is
  the worked example.

## The estate's case — why the hydration-complete contract exists

`public/js/orcid.js` owns the two ORCID lists on `/research`
and rewrites them with live data. Rewriting that subtree
mid-walk replaces marker nodes the walker has not consumed
yet — the panic above, on the site's most-visited research
surface. The cure is the contract in `src/lib.rs`:

- `hydrate()` runs `hydrate_body(App)` — which walks
  **synchronously**, so on return every marker has been
  consumed — and only then calls
  `signal_hydration_complete()`.
- The signal is two-sided: it dispatches the window event
  `qompass:hydrated` (for scripts already loaded and waiting)
  and sets the `__qompassHydrated` flag on `window` (for
  scripts that evaluate after the walk).
- Plain-JS subtree owners gate on it: flag if late, event if
  early. `stepper.js` and `search.js` ride the same shell.

The review's verdict: this class is already handled **beyond**
the book's treatment on this site. The skill's job is to keep
it that way — new plain-JS subtree owners copy this shape
(SKILL.md §8), and an islands migration re-proves the contract
under `hydrate_islands` semantics instead of assuming it.
