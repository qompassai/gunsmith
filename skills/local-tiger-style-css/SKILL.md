---
name: local-tiger-style-css
description: >
  Write or review CSS in the Owner's Tiger Style: safety-first CSS standard with explicit contracts, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging hand-authored CSS - especially production stylesheets for content sites and web applications, not framework-generated output. Toolchain pairing: vscode-css-language-server (css_ls) for LSP, stylelint for linting, prettier (prettierd) for formatting. Covers the cascade as a contract system with @layer architecture and specificity budgets, custom properties as the design-token layer, flex/grid layout with intrinsic sizing and container queries, state design including :focus-visible, compositor-only animation with reduced motion as law, and half-adversarial test splits. Trigger keywords: cascade, specificity, @layer, custom properties, container queries, :has(), stylelint, reduced motion, forced colors. See references/TIGER_STYLE_CSS.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires vscode-css-language-server, stylelint, and prettier for full LSP, lint, and formatting support. No CSS DAP adapter is configured in the estate; interactive debugging is browser DevTools against the same contracts. Built for Neovim with the Owner's diver config (lsp/css_ls, linters/stylelint, formatters/prettier, lua/config/lang/css); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: css
    lsp: vscode-css-language-server
    formatter: prettier
    dap: not-configured
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style CSS

## Purpose

Apply the Owner's Tiger Style standard to hand-authored CSS. Priority order,
always: **Safety > Performance > Developer Experience.** In CSS, safety
means the page renders predictably for every user — including keyboard
users, forced-colors users, and users who asked their system for reduced
motion — and that a stylesheet change cannot silently restyle a page it
was never aimed at. The full guide lives in
[references/TIGER_STYLE_CSS.md](references/TIGER_STYLE_CSS.md); this file
is the operational core. When the two disagree, the full guide wins.

## Workflow

1. Declare the project's browser floor and feature policy up front, in
   Baseline terms: Widely Available features are free to use, Newly
   Available features go behind `@supports` with a working fallback, and
   anything below that is an enhancement whose absence must not break
   layout. Record the floor in the repository, not in memory.
2. Lay the stylesheet out as architecture, not chronology: one
   `@layer` order statement first, then files that map to layers —
   reset, tokens, base, layout, components, utilities. The layer order
   is declared once, in one place, before any rule exists.
3. Write tokens before components. Every color, spacing step, type
   step, duration, and z-index step a component needs is a named
   custom property first; components consume tokens, never raw values.
4. Check every rule against the specificity budget and the state list
   before writing it: which layer, which specificity, which states
   (hover, focus-visible, disabled, empty, expanded) does it answer?
5. Review against the checklist below, run stylelint at zero
   warnings, and run prettier before calling the CSS done.

## Operating Rules

- **The cascade is the contract system.** Conflicts are resolved by
  architecture — origin and importance, then layer order, then
  specificity, then source order — and the decision should be made at
  the earliest tier that can express it. A fix that needs a later tier
  than its neighbours is a design smell, not a solution.
- **Specificity is budgeted.** IDs never appear in selectors. Component
  rules live at or below (0,2,0). `:where()` spends zero specificity
  where a rule must be easy to override; nothing buys its way out of a
  conflict with a longer selector chain.
- **`!important` is an audited exception**, reserved for utilities that
  must win by design and for defeating third-party inline styles. Each
  use carries a comment naming why. Remember that layers invert the
  `!important` order — see the full guide before reaching for it.
- **Custom properties are the token layer.** Components reference
  semantic tokens (`--surface-raised`, `--space-4`), never literals.
  Outside the token definitions themselves, every `var()` carries a
  fallback: an unresolvable `var()` is silently invalid at
  computed-value time and the declaration vanishes.
- **Layout is intrinsic first.** Flex for one-dimensional flow, grid
  for two-dimensional placement, `minmax()`/`auto-fit`/`clamp()` for
  sizes that adapt without breakpoints. Components respond to their
  container (`@container`, container units), pages respond to the
  viewport. Floats are not a layout mechanism.
- **State is designed, not discovered.** Every interactive component
  specifies its resting, hover, `:focus-visible`, active, disabled,
  and — where applicable — empty and expanded states. `:focus-visible`
  gets a visible indicator; `outline: none` without a replacement is
  a defect. Cross-reference the HTML guide for the markup half of
  focus law.
- **Animation runs on the compositor or not at all.** Animate
  `transform` and `opacity`; layout and paint properties are not
  animated. All non-essential motion is removed under
  `@media (prefers-reduced-motion: reduce)`, and decorative motion is
  gated behind `no-preference`. This is a hard rule, not a nicety.
- **Determinism:** one declaration order inside every block (§17 of
  the guide), one formatter (prettier), and no rule whose effect
  depends on which file happened to load later outside the declared
  layer order.
- **Naming:** BEM-structured component classes are the methodology of
  record (`block__element--modifier`); class names describe what a
  thing is, never how it looks. A small utilities layer is the single
  audited exception, not a second methodology.
- **Security:** third-party CSS is a dependency, pinned and reviewed;
  no remote stylesheets from untrusted origins; user data never
  appears in selectors or `url()` values (attribute selectors plus
  remote URLs are an exfiltration channel).

## Output Contract

CSS you produce for the Owner must: open with a declared `@layer` order;
keep IDs out of selectors and specificity at or below the budget;
consume named tokens with `var()` fallbacks outside the token layer;
design every interactive state including a visible `:focus-visible`;
animate only compositor properties and honour `prefers-reduced-motion`
unconditionally; use logical properties by default so RTL and vertical
writing modes are not afterthoughts; survive forced-colors mode; pass
stylelint at zero warnings and prettier's check; and pass the review
checklist below.

## Review Checklist

- [ ] Browser floor and feature policy recorded; every feature newer
      than Widely Available is gated with a working fallback.
- [ ] Layer order declared once, up front; files map to layers; no
      cross-file source-order dependencies outside the layers.
- [ ] No ID selectors; specificity within budget; every `!important`
      commented with its reason.
- [ ] Components consume semantic tokens; every `var()` outside the
      token layer has a fallback.
- [ ] Layout is flex/grid with intrinsic sizing; components answer
      their container, pages answer the viewport; no float layout.
- [ ] All interactive states designed, including `:focus-visible`
      with a visible indicator and a designed disabled state.
- [ ] Animation is `transform`/`opacity` only and is removed or
      gated under `prefers-reduced-motion`.
- [ ] Logical properties used by default; the design survives
      forced-colors mode and 200% zoom without loss.
- [ ] stylelint reports zero warnings; prettier check is clean;
      exceptions name an owner, a reason, and a review date.
