<!-- TIGER_STYLE_CSS.md — Independent language adaptation; no active scripts. -->
# Tiger Style for CSS

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0
**Primary target:** CSS at Baseline *Widely Available* on evergreen engines
(Chromium, Firefox, Safari); newer features gated below
**Line-width review target:** 100 columns, subject to the formatter
**Ordinary rule-block review threshold:** 30 declarations
**Platform:** Arch Linux (Neovim + diver); runtime is the reader's browser

For hand-authored CSS a person owns line by line, not framework output.
Plain Markdown; no required remote assets or scripts.

## 1. The contract

Every rule is a contract among the author, the engine that resolves it, and
the reader whose device renders it: which elements it governs, in which
states, under which conditions. A stylesheet is predictable exactly when a
reviewer can answer, for any element: *which rule won, and why, and which
tier of the cascade decided it.*

**Safety** is rendering that cannot silently fail a class of users: text
readable under forced colors, controls operable by keyboard, motion that
respects a system request for calm. **Performance** is honest pipeline
accounting: a small stylesheet, no avoidable blocking, no layout redone for
an animation. **Developer experience** is last: preprocessors, utility
soup, and clever selectors never outrank the first two.

Declare architecture (layers, tokens, specificity budget) before rules;
name shared values as tokens; design every state, including empty,
disabled, loading, and no-JavaScript; know which declarations an older
engine may drop and what the page then looks like.

## 2. Language and runtime: the Baseline policy

CSS is a living set of modules implemented incrementally, so "the language"
for a project is a policy: a browser floor plus a rule for admitting newer
features, in MDN **Baseline** terms. A feature is *Newly Available* when it
works across Chrome, Edge, Firefox, and Safari, and *Widely Available*
after holding that status for thirty months.

- **Widely Available** — use freely, no guard.
- **Newly Available** — behind `@supports`, or as pure enhancement over a
  working base; record the decision.
- **Limited availability** — enhancement only; the page is complete
  without it.

Status verified against MDN/web-features on 2026-10-15 (dated table in the
mechanics file); re-verify at adoption, caniuse.com for per-version
matrices, which this guide does not reproduce. Assume spec-conforming
Baseline behaviour, not one vendor's build; exceptions carry an owner and
review date.

## 3. Architecture: layers first

1. **The layer order statement**, one line in the entry stylesheet before
   anything else: `@layer reset, tokens, base, layout, components, utilities;`
   Layers named later win over layers named earlier; that fact replaces
   most specificity negotiation.
2. **Files map to layers:** `reset.css`, `tokens.css`, `base.css`,
   `layout.css`, one file (or a small set) per component family,
   `utilities.css`. Knowing the layer order tells a reader where any rule
   lives and what it may do.
3. **Imports carry their layer:** `@import "…" layer(name);`, so no import
   smuggles rules into a stronger position than its layer.
4. **Print is a lane:** print rules live in the layer they amend, inside
   `@media print`, reviewed beside the screen behaviour.

This is ITCSS (specificity rising as layers descend) in the native
mechanism: enforced by the engine, not convention.

Three mechanics drive everything (detail file expands): for normal
declarations **unlayered styles beat every layer**, so a stray unlayered
rule outranks the architecture; **specificity is compared only within a
layer**, so a (0,1,0) rule in a later layer beats (0,5,0) in an earlier
one; and **`!important` reverses layer order** (earliest layer wins,
layered beats unlayered), so an `!important` in reset is nearly absolute
and every use is audited, commented with its reason.

## 4. Assertions, bounds, and control flow

CSS has no `assert` and its parser never throws, so assertions split three
ways. **Static:** stylelint; unknown properties and invalid values fail
the build, committed project-local config, zero warnings. **Preconditions:**
`@supports (display: grid)` / `@supports selector(:has(*))`, always over a
working unguarded base, else a defect. **Postconditions:** computed-style
tests (token resolves, focus outline visible, layered override wins).
State non-obvious assumptions (tokens, DOM shape, layer relied on); prefer
enforcement over comments. Budgets are named in project style docs and
enforced by lint where lint can see them; a budget only here is a wish.

| Quantity | Bound |
| --- | --- |
| Specificity, any rule | ≤ (0,2,0); IDs forbidden |
| Selector length / nesting depth | ≤ 3 compound selectors / ≤ 3 levels |
| `z-index` | Named scale of ≤ 7 steps |
| Breakpoints per component | 0 preferred; container queries first |
| Declarations per rule block | ~30, then split by concern |
| Animation properties | `transform`, `opacity` only |
| `will-change` | Temporary, counted, removed after use |
| Custom properties per component | Only its real inputs |

Cascade order: origin and importance (user-agent, user, author;
`!important` inverts within its origin), layer order, specificity lexicographically, source order last and
only within one layer. Decide at the earliest tier that can express the
decision: components overriding base is what their layer order means.
Specificity fixing a layer design, and cross-file source order, are tier
misuse; source order is tolerated only in one block's fallback pairs.
Conditional flow is mobile-first (`min-width`/`min-inline-size` ascending):
the base case is the constrained case.

## 5. Errors and absence

Failure is silence: unknown properties and invalid values drop at parse
time, the rule survives, nothing logs; one invalid selector kills its list
unless inside `:is()`/`:where()`. Make failures loud in development
(stylelint rejects unknown/invalid/duplicate/dead declarations in CI at
zero tolerance) and harmless in production. **Fallback first, enhancement
second**, same block (`color: #1b2a44; color: oklch(…);`), deliberately.
**Guard blocks, not lines:** feature rules in `@supports`, skipped whole
when unparseable. **`var()` failure is computed-value failure:** unresolved
means invalid at computed-value time, silently inherited or initial, so
outside the token layer `var()` always carries a fallback; a missing token
is not a zero.

Absence terms are distinct: `inherit` (parent's computed), `initial`
(specification's), `unset` (inherit if inherited, else initial), `revert`
(previous origin), `revert-layer` (undo one layer). No declaration is
itself a default. Design empty states (`:empty` excludes whitespace text
nodes, so a newline-formatted container is not empty); empty, loading, and
no-results are specified in the component, not discovered in QA.

## 6. Numbers, scales, and data shapes

Every number answers *in what unit, relative to what*: `rem` for type and
page spacing (respects the reader's root font-size preference), `em`
where a measurement scales with the component's font size, `px` only for
the genuinely physical (a hairline border), `%`/`fr`/`ch`/`vi/vb` for
intrinsic sizing (`max-inline-size: 65ch`), unitless `line-height`
(always), `z-index`, `font-weight`, `opacity`, flex factors, and `0`.
Time is a token (`--duration-fast`), never a scattered literal. Magic
numbers are defects: use a scale step, or a named `calc()`/`clamp()`/
`minmax()` with a comment saying what it computes.

The data model is the scales: finite named spacing (`--space-1` …
`--space-8`, roughly geometric, adjacent steps visibly different), finite
type size/line-height pairs, and primitive colour tokens (`--cherenkov`,
`--brass`) mapped to semantics (`--link`, `--surface-raised`, `--danger`)
that rules consume, so re-theming edits the mapping. Selector lists group
one shared contract, never mixed layers of concern. Shorthands reset every
longhand they cover: use one only when that reset is intended, else write
the longhands meant. Full text in the practice file.

## 7. State, rules, and scope

CSS describes state, it does not mutate it; every state a component can
be in has a designed answer, or it is a bug filed against the future.
Pointer/keyboard: `:hover`, `:focus-visible`, `:active`, with a designed
visible focus outline and offset in a token colour (`outline: none` only
with its replacement; focusable markup and tab order are the HTML guide's
half). Form: `:disabled`, `:enabled`, `:checked`, `:user-valid` /
`:user-invalid` (after interaction, not first paint),
`:placeholder-shown`. Structural: `:empty`, `:only-child`, `:has(> …)`.
Application state rides attributes the document owns
(`[aria-expanded="true"]`, `[aria-current]`, `[data-state]`), not parallel
classes, so accessible and visual state cannot disagree. Moving state
changes are transitions between named states, token durations, compositor
properties only.

A rule has one responsibility (one property group, one part, one state);
past ~30 declarations, split by concern. The selector is the signature:
`.card__media`, not `.card div:first-child`; DOM-accident selectors break
on unrelated refactors. No reach into another component's internals, no
"all `img`" outside base; reach is declared by the layer.

Scope by construction: class root plus named elements, not generic
element selectors. Nesting shallow and explicit (`&` for pseudo-classes
and combinators, bare descendants for element children only), depth ≤ 3,
for locality, never DOM-rebuilding or specificity. `@scope` (Newly
Available Dec 2025) is not the mechanism of record; layers plus naming
hold until it is Widely Available. Shadow DOM stops document styles
except inherited and custom properties, so tokens are the public API that
crosses. Full text in the practice file.

## 8. Lifetime, memory, performance, determinism

Stylesheets render-block: keep the blocking sheet small, singular where
practical, free of `@import` chains (layered imports are build-time
organisation, bundled away). Fonts state `font-display: swap`/`optional`
and are self-hosted; CSS images are decoration only. Every rule is a
standing query (cost ~ document size × selector breadth): broad rules in
reset/base, components narrow; `contain: layout paint` bounds
reconsideration, `content-visibility: auto` needs a stated
`contain-intrinsic-size`, and `will-change` (a real layer allocation) is
temporary and removed after use.

Pipeline: style recalculation, layout, paint, composite; cost follows the
earliest stage invalidated. Selector matching is rarely the bottleneck;
invalidation breadth, layout, and paint area are. `:has()` watches a
subtree: anchor to a component root, never `body`/`:root`/`*`, constrain
the inner selector (`:has(> .card__media)`). Animate `transform`/`opacity`
only; effects needing layout or paint properties are redesigned, shortened,
or cut. Reduced motion is hard law: non-essential motion off under
`prefers-reduced-motion: reduce`, decorative motion only under
`no-preference`, smooth scrolling and parallax included. Measure style-recalculation and long-task data in a real profile before
optimising.

One declaration order per block (custom properties; positioning/stacking;
display/box; sizing; typography; visual; motion), fallback pairs adjacent,
no cross-file source-order reliance, formatter output canonical, tokens
single-sourced. Full detail in the practice file.

## 9. Security, assets, build, and loading

Attribute selectors plus remote `url()` exfiltrate character by character:
never match user data in selectors, never load from origins the project
does not control. Third-party CSS has full page access: pinned, reviewed,
low layer, or unused; an unprotected CDN sheet is an unaudited script.
Generated CSS is an injection boundary: validate data against the property
grammar, scheme-check `url()`; interpolating into CSS is interpolating
into SQL. No `expression()`, `behavior:`, `javascript:` URLs.

`url()` is stylesheet-relative and must survive the file moving; no
absolute developer/build paths. Cache-busting is build fingerprints, not
`?v=3`. `data:` URIs only for tiny assets under a project cap. Fonts,
images, and sheets self-hosted, versioned, never hot-linked. The build
must not reorder the cascade (no sorting/deduping/merging across layers
without justification); one pinned minifier; PostCSS-class plugins pinned
with output inspected and prefix policy from the Baseline floor; no
runtime CSS-in-JS; production source maps decided deliberately, since they
ship the sources. Async-CSS (`media="print"` flip) is banned absent a
measured case and a designed flash. Font shift is bounded by
`font-display` and metric overrides; CLS is a number, not a vibe. Full
detail in the practice file.

## 10. Naming, formatting, comments, dependencies

One methodology: **BEM** — block (`.field-note`), element
(`.field-note__title`), modifier (`.field-note--pinned`); reach predictable
from the name, element selectors only in reset/base, names semantic never
presentational (`.danger-text`, not `.red-text`/`.left-col`). A small
`utilities` layer holds cross-component helpers (`.flow > * + *`,
visually-hidden, truncation); utility-first class soup is rejected, moving
the cascade into unlayerable markup. ARIA state from the attribute;
`is-`/`has-` only as fallback.

One formatter, prettier (prettierd where available, same version,
project-local), output canonical: two-space indent, one declaration per
line, blank line between rules, §8 order, 100 columns for what the
formatter leaves free, selector lists one per line past the target.
Comments say why, never restate; file headers state layer and contents;
tokens document intent; workarounds carry evidence, link, owner, and
removal condition; commented-out rules are deleted.

Reset is small and read line by line (`border-box`, specific default
margins removed, media block/fluid); `* { margin: 0; padding: 0 }` is
rejected. Frameworks are dependencies reviewed for size, layer behaviour,
tokens, and exit cost; estate content sites are hand-authored, departing
only by recorded decision. Exact project-local pins; no floating "latest".
Full detail in the practice file.

## 11. Language mechanics in brief

**Tokens** inherit, cascade, are settable by any layer, and cross shadow
boundaries. `@property` registration (syntax, inheritance, initial value)
makes a token animatable and immune to invalid-at-computed-value-time;
cross-engine since 2024, verify Baseline before depending on it, keep
unregistered behaviour correct.

**Container queries:** `container-type: inline-size` (plus
`container-name` when ambiguous), `@container (min-inline-size: …)`,
units `cqi`/`cqw`. Size queries (Widely Available) are the component
default; viewport queries serve page structure; style queries
(`@container style(--theme: dark)`, Newly Available May 2026) are gated;
`container-type: size` imposes full containment, so `inline-size` is the
default. Layout is flex (one dimension), grid (two), intrinsic sizing
(`minmax()`, `auto-fit`, `clamp()`) before breakpoints; floats are not
layout.

**Logical properties** by default (`margin-inline`, `padding-block`,
`inset-inline-start`, `border-start-start-radius`,
`inline-size`/`block-size`); physical only where genuinely physical, so
RTL and vertical modes are correct by construction.

**Colour and modes:** new tokens in `oklch()`, states derived by
`color-mix()` at a stated percentage. Dark mode re-maps tokens under
`prefers-color-scheme: dark` with `color-scheme: light dark` on the root;
`light-dark()` per Baseline policy, not by default yet; a manual toggle
sets the same tokens from a root attribute. Forced colours is designed:
system palette in charge, state by borders/outlines/text and system
keywords, `forced-color-adjust: none` only where colour is the
information (a chart), reason commented. Print: backgrounds off,
black-on-white, break control on headings/figures, link destinations
where needed.

## 12. Toolchain and testing

Estate toolchain (diver Neovim; full configuration and loop in the
mechanics file): `vscode-css-language-server` (`lsp/css_ls.lua`,
css/scss/less, validation on, save-time format/`source.fixAll`/import
organisation); stylelint from the project's own `node_modules`, committed
root config (stylelint-config-standard floor plus the budgets, order, and
unknown-property rules above), zero warnings in editor and CI;
prettier/prettierd project-local and pinned. No CSS DAP adapter exists:
debugging is DevTools (computed styles, cascade layers, performance
panel), and "this rule wins" is verified there. Loop: edit, save,
stylelint zero, serve locally, inspect every state touched.

Testing is half validation (computed-style assertions on tokens, layered
overrides, and visible focus; visual snapshots at canonical viewports
including 360px and one wide, reviewed as diffs; stylelint and prettier
in CI) and half adversarial (specificity-war drill with hostile unlayered
and high-specificity rules; 320px and 200% zoom without horizontal
scrolling, clipping, or overlap; forced-colors and reduced-motion passes;
content attacks from longest word and unbroken URL to empty, 10× items,
RTL, and missing images; legible print).

## 13. Review checklist

- [ ] Browser floor and feature policy recorded; every feature newer than
      Widely Available gated with a working fallback.
- [ ] Layer order declared once, up front; files map to layers; no
      cross-file source-order dependencies outside the layers.
- [ ] No ID selectors; specificity within budget; every `!important`
      commented with its reason and its layer understood.
- [ ] Components consume semantic tokens; every `var()` outside the token
      layer has a fallback.
- [ ] Layout is flex/grid with intrinsic sizing; components answer their
      container, pages answer the viewport; no float layout.
- [ ] All interactive states designed, including `:focus-visible` with a
      visible indicator and a designed disabled state.
- [ ] Animation is `transform`/`opacity` only and removed or gated under
      `prefers-reduced-motion`.
- [ ] Logical properties by default; the design survives forced-colors
      mode and 200% zoom without loss.
- [ ] stylelint zero warnings; prettier check clean; exceptions name an
      owner, a reason, and a review date.
- [ ] Print lane reviewed for every page type the change touches.

**Final rule:** a reviewer should be able to identify, for any element on
the page, which rule won, at which cascade tier, spending which tokens,
without reverse-engineering hidden conventions.

## Detail Files

- `~/workspace/custom-skills/local-tiger-style-css/references/mechanics-toolchain-testing.md`
  — feature-status table (2026-10-15), expanded mechanics, diver
  toolchain, full test split, anti-patterns, resource models. Open when
  adopting a newer feature, configuring tooling, or running full tests.
- `~/workspace/custom-skills/local-tiger-style-css/references/delivery-and-practice.md`
  — full numbers/scales/state/scope, lifetime/memory/determinism,
  security/assets/build/loading, and naming/formatting/comments/
  dependencies text. Open when a main-guide summary is not enough.
- `~/workspace/custom-skills/local-tiger-style-css/references/reference-stylesheet-and-layout.md`
  — worked reference stylesheet and repository layout. Open when starting
  a stylesheet tree.
- `~/workspace/custom-skills/local-tiger-style-css/references/documentation-and-sources.md`
  — documentation rendering rules and sources C1–C10; limits, naming,
  layer order, and budgets are Owner policy, not specification mandates.
  Open when publishing a guide or checking a source.
