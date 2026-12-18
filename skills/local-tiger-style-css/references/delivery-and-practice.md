# Tiger Style CSS — Delivery and Practice Detail

Detail for `TIGER_STYLE_CSS.md`. Open for the full text behind the main
guide's numbers/scales/state/scope, lifetime/memory/determinism,
security/assets/build/loading, and naming/formatting/comments/
dependencies sections.

## Numbers, scales, state, rules, and scope in full

Every number answers *in what unit, relative to what*. `rem` for type
and page-level spacing (it respects the reader's root font-size
preference, an accessibility contract). `em` where a measurement scales
with the component's own font size (padding inside a badge, an icon
offset). `px` only where genuinely physical and exact, a hairline
border or one-pixel divider; a layout in `px` ignores the reader's
settings. `%`, `fr`, `ch`, `vi/vb` for intrinsic sizing
(`max-inline-size: 65ch` is a readability rule). Unitless where the
specification defines a pure number: `line-height` always (a multiplier
scaling with each element's font size), `z-index`, `font-weight`,
`opacity`, flex factors, and `0` for any length. Time is a token
(`--duration-fast`), never a scattered literal, so motion has one dial.
Magic numbers are defects: a value off a scale, or not derived by a
named `calc()`/`clamp()`/`minmax()` with a comment saying what it
computes, does not merge.

A stylesheet's data is its scales. Spacing: a finite named progression
(`--space-1` … `--space-8`), roughly geometric, adjacent steps visibly
different or the scale has a redundant member. Type: a finite
progression of size/line-height pairs; free-form sizes produce eleven
nearly identical headings. Colour: a small palette of primitives
(`--cherenkov`, `--brass`) mapped to semantics (`--link`,
`--surface-raised`, `--danger`); rules consume the semantic layer and
re-theming edits the mapping. Selector lists group selectors sharing a
contract, ordered like the file, never mixing layers of concern.
Shorthands (`margin`, `background`, `font`, `border`) reset every
longhand they cover; use one only when resetting the rest is the intent,
otherwise write the longhands meant.

CSS does not mutate state; it describes it. The state list is part of
the component contract, and a state with no designed style is a bug
filed against the future. Pointer/keyboard: `:hover`, `:focus-visible`,
`:active`; `:focus-visible` is the law, a designed visible outline with
offset in a token colour, `outline: none` only alongside its
replacement (markup, focusable elements and tab order, belongs to the
HTML guide; the stylesheet's half is that focus is seen). Form:
`:disabled`, `:enabled`, `:checked`, `:user-valid` / `:user-invalid`
(validate after interaction, not on first paint), `:placeholder-shown`.
Structural: `:empty`, `:only-child`, `:has(> …)` for content that
varies. Application: attributes the document already owns,
`[aria-expanded="true"]`, `[aria-current]`, `[data-state]`, in
preference to parallel state classes, so accessible and visual state
cannot disagree. State changes that move are transitions between named
states, token durations, compositor properties only.

A rule is the unit of review. One responsibility: one coherent property
group for one component part in one state; past ~30 declarations split
by concern (base, state, media/container). The selector is the
signature: `.card__media` says what is matched and costs less fragility
than `.card div:first-child`; selectors encoding DOM accidents break on
unrelated refactors. No side effects at a distance: a `components` rule
does not reach into another component's internals, and nothing styles
"all `img`" outside base. Reach is declared by the layer.

Scope is managed by construction. Component scope comes from the class
root; descendants are reached through named elements, not generic
element selectors. Nesting is allowed, shallow, explicit (`&` written
out for pseudo-classes and combinators; bare descendant nesting for
element children only), depth ≤ 3, showing locality, never rebuilding
the DOM tree or accumulating specificity. `@scope` (Newly Available Dec
2025) is not the mechanism of record; experiment behind `@supports`,
but layers plus naming remain the guarantee until it is Widely
Available. Shadow DOM is a real boundary: document styles stop at the
shadow root except inherited and custom properties, one more reason
tokens are the public API: they are the part that crosses.

## Lifetime, memory, and determinism in full

Stylesheets are render-blocking by default, a contract, not an accident:
the blocking sheet is small, singular where practical, and free of
`@import` chains, each of which serialises a fetch the reader waits on.
Layered `@import` is build-time organisation; production concatenates or
bundles it away. Fonts state their policy, `font-display: swap` or
`optional`, since an unstated policy is invisible text; self-host shipped
fonts. CSS-referenced images (backgrounds, masks) load on the engine's
schedule: decoration
only, never content whose absence breaks meaning, sized like any asset.

Every rule is a standing query against the document, re-evaluated as it
changes; cost is roughly document size times selector breadth. Broad
rules live in reset/base, component rules stay narrow. `contain: layout
paint` bounds what the engine reconsiders on self-contained components;
`content-visibility: auto` with a stated `contain-intrinsic-size` defers
off-screen cost without reflowing when content arrives. `will-change` is
an allocation request promoting an element to its own layer at real
memory cost: sparingly, shortly before the change, removed afterwards,
never left standing as a charm.

Determinism: one declaration order in every block (custom-property
definitions; positioning and stacking; display and box model; sizing;
typography; visual; motion), fallback pairs adjacent by design, stylelint
order rules enforcing where they can. No cross-file source-order reliance
outside the layer order; if reordering two files changes the page, the
stylesheet has an undocumented dependency. The formatter's output is
canonical; a sheet prettier would rewrite is not finished. Token values
are single-sourced; a colour defined in two files is two colours waiting
to diverge.

## Security, assets, build, and loading in full

CSS is code that runs on other people's machines.

Attribute selectors can test a sensitive input's value character by
character while a remote `url()` reports each hit: never match user data
with attribute selectors, and never load remote resources from origins
the project does not control. Third-party CSS has full page access (it
can restyle, overlay, or phish): pinned, reviewed, imported into a low
layer, or not used; a CDN stylesheet without integrity protection on a
page that matters is an unaudited script by another name. Generated CSS
is an injection boundary: data assembled into stylesheet text (theme
builders, user preferences) is hostile, validated against the property's
grammar with `url()` values scheme-checked; string interpolation into
CSS is the same sin as into SQL. Legacy vectors stay dead: no
`expression()`, `behavior:`, or `javascript:` URLs, for any browser
excuse.

`url()` is relative to the containing stylesheet; write references so
the file can move within the project, never baking in absolute developer
or build-server paths. Cache-busting is the build's job (fingerprinted
names), not hand-maintained `?v=3`. `data:` URIs are for genuinely tiny
assets under a project size cap: uncacheable separately, inflating every
sheet that carries them, defeating parallel loading. Fonts, images, and
stylesheets the site depends on are self-hosted, versioned with the
site, never hot-linked.

The build must not reorder the cascade: concatenation follows the
declared layer order exactly, and a step that sorts, deduplicates, or
merges rules across layers changes semantics and must justify itself or
be removed. One established minifier, pinned; one that restructures
selectors or merges declarations across rules gets the review of a
compiler flag that changes codegen. PostCSS-class plugins (autoprefixer
and kin) are pinned dependencies whose output is inspected when they
change; prefix policy follows the Baseline floor, not plugin defaults.
No runtime CSS-in-JS for estate web work: styles are static, cacheable,
reviewable files in the repository. Source maps in development;
shipping one in production ships the sources, so decide deliberately per
project.

Stylesheets load in parallel and apply in a defined order; loading
races are at the seams. The async-CSS pattern (load as
`media="print"`, flip on load) trades blocking for a flash of unstyled
or wrongly-styled content and known accessibility hazards: banned unless
a measured performance case justifies it and the flash is designed. Font
loading races layout: `font-display` states the policy and metric
overrides (`size-adjust` and friends) bound the shift; unbounded layout
shift is a defect with a number (CLS), not a vibe. Compositor animation
runs off the main thread; anything driven per-frame from script is
JavaScript's budget under the TypeScript guide, and CSS remains
responsible for its reduced-motion answer.

## Naming, formatting, comments, and dependencies in full

BEM examples: blocks `.field-note`, `.compass-card`, `.quiz-result`;
elements `.field-note__title`, `.compass-card__needle`; modifiers
`.field-note--pinned`, `.quiz-result--failed`.

Names encode what a class governs and what it may vary, so reach is
predictable from the name and a refactor renames markup and styles in
one vocabulary. Element selectors are reserved to reset and base, where
styling elements as elements is the job. Names are semantic, never
presentational: `.danger-text`, not `.red-text` (the day danger turns
amber the class lies) and not `.left-col` (wrong at the first
breakpoint). A small final `utilities` layer may hold genuinely
cross-component helpers (`.flow > * + *` rhythm, visually-hidden, text
truncation); utility-first authoring, composing appearance from class
soup in the document, is rejected: it moves the cascade into markup
where it cannot be layered, budgeted, or reviewed as a system.
ARIA-carried state is selected from the attribute; `is-`/`has-` classes
are the fallback for state no attribute owns, named as states, not
styles.

One formatter: prettier (prettierd where available, same binary and
version, project-local); its output is canonical, no second formatter
runs after it. Two-space indentation, one declaration per line, a blank
line between rules, the declaration order above within blocks. The
100-column target governs what the formatter leaves free: tokenise or
function-wrap (`clamp()`, `min()`) long values rather than leaving
unreadable literals. Selector lists break one per line past the target,
so diffs read per member.

Comments explain why: this layer, this value, this exception; a comment
restating the declaration is deleted in review. Every file opens with a
header (its layer, what belongs, what does not); the token file
documents each token's intent, not its value. A workaround carries its
evidence: the engine behaviour or bug, a link, an owner, and the removal
condition; an undated hack is a permanent hack. Commented-out rules are
deleted; git is the history, and stylelint's unused-variable checks
(via plugins where used) keep tokens honest.

A reset is adopted code, small and read line by line: `box-sizing:
border-box` on all elements, margins removed from the specific elements
carrying them by default, media elements block-level and fluid. The
global `* { margin: 0; padding: 0 }` reset is rejected: it flattens
semantics base must rebuild and reaches elements its author never
considered. A framework is a dependency, not a default, reviewed for
size, layer behaviour (named low layer, or unlayered and therefore
unbeatable), token compatibility, and exit cost; estate content sites
ship hand-authored CSS with no framework, and departing is a recorded
decision. Pins are exact: toolchain (stylelint, prettier, language server) and
any third-party stylesheet are
project-local and version-pinned; a floating "latest" is an unreviewed
upgrade scheduled by someone else.

