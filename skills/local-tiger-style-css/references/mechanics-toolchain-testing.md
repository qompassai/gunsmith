# Tiger Style CSS — Mechanics, Toolchain, and Testing Detail

Detail for `TIGER_STYLE_CSS.md`. Open when adopting a newer CSS feature,
working through layer/token/container mechanics, configuring the estate
toolchain, running the full test split, or checking anti-patterns and the
resource models.

## Feature status at verification (2026-10-15)

Verified against MDN and the web-features Baseline data; Baseline is a
moving line, so re-verify at adoption time. caniuse.com is the standing
route for per-version matrices, which this guide does not reproduce.

| Feature | Status at 2026-10-15 | House position |
| --- | --- | --- |
| Cascade layers (`@layer`) | Widely Available (Newly Available Mar 2022; Widely Available Sep 2024) | The architecture |
| Custom properties (`var()`) | Widely Available | The token layer |
| Container size queries (`@container`) | Widely Available | Default component responsiveness |
| `:has()` | Widely Available (cross-engine Dec 2023) | Relational state, scoped for invalidation |
| Native nesting | Widely Available (cross-engine Aug 2023) | Allowed within depth budget |
| `color-mix()`, `oklch()` | Widely Available | Token derivation |
| Logical properties | Widely Available | Default |
| Container *style* queries | Newly Available (May 2026) | Gate with `@supports` |
| `@scope` | Newly Available (Dec 2025) | Not the scoping mechanism of record |
| Container scroll-state queries | Limited (Chromium) | Enhancement only |
| `@property` | Cross-engine since 2024; check Baseline before relying | Optional token typing |

## Cascade layers

Layer order is set by the *first* statement that names the layers;
re-declaring a layer later appends rules without changing its rank.

1. For normal declarations, **unlayered styles beat every layer**. A
   third-party sheet loaded without `layer()`, or a stray unlayered
   block, outranks the entire architecture.
2. **Specificity is compared only within a layer.** A (0,1,0) rule in a
   later layer beats a (0,5,0) rule in an earlier one, which is what
   lets components stay at low specificity without losing to base styles.
3. **`!important` reverses layer order.** Among important declarations
   the *earliest* layer wins, and layered important beats unlayered
   important. An `!important` in the reset layer is therefore nearly
   absolute; its power depends on where it sits.

## Custom properties and tokens

Custom properties inherit, cascade, can be set by any layer, and cross
shadow boundaries: they are the stylesheet's public API. Two tiers:
primitives (`--cherenkov: #5b8cff`) defined once, and semantics
(`--link: var(--cherenkov)`) that rules consume; a theme re-maps the
semantic tier. `var()` outside the token layer always has a fallback.

`@property` registers a token with a syntax, an inheritance flag, and an
initial value, making it animatable and immune to the
invalid-at-computed-value-time failure. Registration is cross-engine
since 2024; verify its current Baseline status before depending on it,
and keep unregistered behaviour correct anyway.

## Container queries, `:has()`, nesting

Declare a container with `container-type: inline-size` (plus a
`container-name` when nesting makes the target ambiguous); descendants
answer with `@container (min-inline-size: …)`; container units (`cqi`,
`cqw`) size relative to that context. Size queries are the default
responsive mechanism for components; viewport media queries remain for
page-level structure. Style queries
(`@container style(--theme: dark)`) are Newly Available (May 2026) and
are gated. `container-type: size` imposes full size containment and
costs layout flexibility; `inline-size` is the default because it is
almost always what is meant.

`:has()` selects a parent or earlier sibling by what follows it, making
content-driven components declarative (a card that knows whether it has
media). Anchor it to a specific component root, never `body`, `:root`,
or `*`, and constrain the inner selector with child or sibling
combinators (`:has(> .card__media)`, not `:has(.card__media)`).

Nesting keeps a component's states adjacent to its base rule. Write `&`
explicitly for pseudo-classes, pseudo-elements, and combinator-led
selectors; bare descendant nesting is for element children only.

## Logical properties, colour, dark mode, forced colours, print

Logical properties are the default vocabulary of direction:
`margin-inline`, `padding-block`, `inset-inline-start`,
`border-start-start-radius`, `inline-size`/`block-size`. Physical
properties (`left`, `width`, `margin-top`) only where the meaning is
genuinely physical, such as a fixed-position overlay against the
viewport, so RTL locales and vertical writing modes are correct by
construction.

Author new colour tokens in `oklch()` (perceptually uniform steps);
derive interaction states with `color-mix()` from tokens at a stated
percentage instead of adding palette entries, so the system has one
colour decision per step of meaning.

Dark mode is a token re-mapping under
`@media (prefers-color-scheme: dark)`, plus `color-scheme: light dark`
on the root so built-in UI (scrollbars, form controls) follows.
`light-dark()` is the newer single-declaration convenience; adopt it per
the Baseline policy, not by default yet. A manual theme toggle sets the
same tokens from an attribute on the root; component rules never know
which path chose their colours.

Forced colours is a designed mode: under
`@media (forced-colors: active)` the system owns the palette. Convey
state with borders, outlines, and text; use system colour keywords
where a colour must be named; `forced-color-adjust: none` only for
elements whose colours *are* the information (a chart), with the reason
commented.

Print is a lane in every layer it touches: backgrounds off, ink colours
to black-on-white, page-break control on headings and figures, link
destinations exposed where the medium needs them. A site whose
printout is an accident has not finished its CSS.

## Arch Linux development (diver Neovim)

- **LSP:** `vscode-css-language-server` (diver's `lsp/css_ls.lua`,
  covering css/scss/less, validation on). The language module
  (`lua/config/lang/css.lua`) layers save-time stages on top: LSP
  formatting, `source.fixAll`, and import organisation.
- **Lint:** stylelint from the *project's own* `node_modules`; both
  diver's native `linters/stylelint` adapter and the css language
  module resolve the project-local binary. Every project carries a
  committed stylelint configuration at its root; the floor is
  stylelint-config-standard, extended with this guide's enforceable
  rules (specificity and nesting budgets such as `max-nesting-depth`,
  declaration-block limits, selector-specificity limits, declaration
  order, unknown-property rejection). Zero warnings is the gate, in the editor
  and in CI alike.
- **Format:** prettier (prettierd preferred), project-local,
  version-pinned.
- **Debugging:** no CSS DAP adapter exists in the estate. Interactive
  debugging is browser DevTools: computed-style inspection, layer
  visualisation in the cascade view, and the rendering-performance
  panel. A claim such as "this rule wins" or "this is what repaints"
  is verified there, not argued from the source.

Working loop: edit in Neovim with the LSP attached; save (format and
fix-all stages run); stylelint reports zero; serve the built site
locally; inspect the computed result in DevTools for the states the
change touches, not just the resting state.

## Testing: half validation, half adversarial

Validation — the contracts hold:

- Computed-style assertions on the load-bearing promises: token values
  resolve as documented, the layered override wins its designed
  contest, the focus indicator computes to a visible outline in every
  interactive component.
- Visual regression snapshots at the project's canonical viewports,
  including one narrow (360px) and one wide viewport, reviewed as
  diffs; a snapshot nobody looks at is not a test.
- stylelint at zero and prettier's check in CI.

Adversarial — the contracts are attacked:

- **Specificity war drill:** inject a hostile unlayered rule and a
  high-specificity rule. The architecture should contain both without
  edits to component files; if winning requires raising component
  specificity, the architecture failed, not the drill.
- **320px and 200% zoom:** no horizontal scrolling, no clipped
  controls, no overlapping text at the WCAG reflow width.
- **Forced-colors pass:** every state distinguishable, every control
  bounded, with the system palette in charge.
- **Reduced-motion pass:** with the system preference set, nothing
  animates that was not explicitly preserved.
- **Content attacks:** the longest word the language offers, an
  unbroken URL, empty content, ten times the expected items, RTL
  direction, and a missing image; layout must degrade, not break.
- **Print pass:** the print lane produces a legible document.

## Anti-patterns

| Avoid | Prefer |
| --- | --- |
| ID selectors to win a conflict | A layer decision; specificity is budgeted |
| `!important` as a debugging tool | Find the tier that should decide; audit the exception |
| `z-index: 9999` and the arms race it starts | The named stacking scale |
| Magic numbers (`margin-top: 13px`) | A scale step or a named computation |
| Float-based layout, clearfix archaeology | Flex/grid with intrinsic sizing |
| Global `* { margin: 0; padding: 0 }` reset | A small, read, element-named reset |
| Rules that win because their file loads later | The declared layer order |
| Deep nesting to manufacture specificity | Shallow nesting for locality |
| Presentational names (`.red`, `.left-col`, `.big`) | Semantic BEM names |
| `var(--token)` with no fallback outside the token file | A fallback at every use |
| Animating `top`, `width`, `box-shadow` | `transform`/`opacity` on the compositor |
| `outline: none` for aesthetics | A designed `:focus-visible` indicator |
| `@import` chains in the production entry | Layered imports at build, one bundled sheet |
| Defeating forced colors with `forced-color-adjust: none` everywhere | Designing for the system palette |
| Viewport breakpoints inside components | Container queries |

## Mathematics and resource models

Specificity is a vector compared lexicographically, not a number summed
across tiers:

$$
(a_1, b_1, c_1) > (a_2, b_2, c_2) \iff a_1 > a_2,\ \text{or}\ a_1 = a_2
\ \text{and}\ b_1 > b_2,\ \text{or}\ a_1{=}a_2,\, b_1{=}b_2
\ \text{and}\ c_1 > c_2
$$

where $a$ counts ID selectors (always zero under the budget), $b$
counts class, attribute, and pseudo-class selectors, and $c$ counts
element and pseudo-element selectors. Comparison happens only *within*
a cascade layer; layers outrank the vector entirely. Prose fallback:
compare IDs first, then classes/attributes/pseudo-classes, then
elements/pseudo-elements, and only inside one layer.

A first-order model of restyle cost when one node changes:

$$
C_{restyle} \;\le\; R \times D_{watched}
$$

with $R$ the number of rules whose selectors the change can invalidate
and $D_{watched}$ the size of the document subtree those rules observe.
The model explains the two performance levers (narrow rules shrink $R$;
constrained `:has()` and containment shrink $D_{watched}$); it is not a
benchmark claim or a hard-real-time guarantee.
