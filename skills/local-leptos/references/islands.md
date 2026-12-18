# Islands — the pattern in depth

Source: The Leptos Book, *Guide: Islands* (`islands.md` in
leptos-rs/book), as ingested by the Leptos review
(`~/workspace/leptos-review-20261209/REVIEW.md`, finding F1).
Site facts are from the same review's measured baseline
(2026-12-09).

## Mechanics

Islands mode, per the book:

1. Enable the `islands` feature on Leptos.
2. Hydrate with `hydrate_islands()` instead of `hydrate_body`,
   and render `<HydrationScripts islands=true/>` in the shell.
3. Mark each interactive component `#[island]`. Everything not
   marked is a server-only component: it renders to HTML at
   build/SSR time and ships **no** WASM.

The book's own measured example: a static page costs **24 KB**
of WASM in islands mode against **274 KB** fully hydrated; one
island brings it to 166 KB against 355 KB. Its rule, and the
one this estate works by:

> In islands mode, WASM size grows with interactivity, not
> with content.

## Why this estate is the textbook case

qompass.ai (measured 2026-12-09): 154 prerendered pages, one
3,829,997 B bundle under full hydration, and only 7 of ~45
source files using any signal. The genuinely interactive
surface is small and enumerable — reactive compass, quizzes,
trainer, glossary, timeline, identity widget — plus plain-JS
pieces (search, stepper, ORCID) that already behave as islands
under the hydration-complete contract (SKILL.md §8). Under full
hydration, all embedded content (733 KB of page-component
source, 1.6 MB under `content/`, build-generated data modules)
compiles into the bundle every visitor downloads. Islands mode
inverts exactly that cost.

## Consequences to plan for

- **Navigation**: `<A>` client-side routing becomes full-page
  loads between routes. For a prerendered SSG this is arguably
  the correct shape, but it is a visible behaviour change; on
  the live site it rides the S2 adoption ruling, not a lane's
  call.
- **Island boundaries are serialization boundaries**: an island
  is hydrated independently from its props, so what crosses
  into an island must be renderable from the server side.
  Design the island's inputs as data, not as closures over
  server state.
- **The hydration-complete contract changes semantics**:
  `hydrate_islands` does not complete the way `hydrate_body`
  does. Plain-JS subtree owners (orcid.js) are fenced by the
  `lib.rs` contract written against `hydrate_body`; under
  islands that contract is re-proven by the e2e suite, never
  assumed.
- **CSP bootstrap hashes change** when the hydration mode
  changes: the re-pin procedure in SKILL.md §4 is part of any
  islands switch, and the per-route CSP sweep is its proof.

## When islands is the wrong answer

A surface where most of the tree is reactive — a real app, not
a document — gains nothing and pays the boundary costs. That
judgement is made per surface with the count in SKILL.md §2,
and the exception is stated in the work's record.
