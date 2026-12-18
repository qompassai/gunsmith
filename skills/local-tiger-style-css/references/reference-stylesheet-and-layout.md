# Tiger Style CSS — Reference Stylesheet and Repository Layout

Detail for `TIGER_STYLE_CSS.md`. Open when starting a stylesheet tree or
when a worked example of the layer, token, state, container, motion, and
print rules is needed.

## Reference stylesheet

A deliberately small architecture extract: one entry sheet, tokens,
base, and one component. Budgets: three layers in play beyond reset, one container
breakpoint in the component, zero `!important`, maximum specificity
(0,2,0).

```css
/* main.css — entry sheet. Declares the constitution, then imports
   each file into its layer. Nothing unlayered lives here. */
@layer reset, tokens, base, layout, components, utilities;

@import "reset.css" layer(reset);
@import "tokens.css" layer(tokens);
@import "base.css" layer(base);
@import "components/card.css" layer(components);
```

```css
/* tokens.css — primitives, then the semantic mapping rules use. */
@layer tokens {
  :root {
    --abyss: #04070f;
    --chart: #0a1220;
    --cherenkov: #5b8cff;
    --brass: #c9a227;

    --surface: var(--chart);
    --surface-raised: #0e1930;
    --text: #e8eefc;
    --accent: var(--cherenkov);

    --space-2: 0.5rem;
    --space-4: 1rem;
    --duration-fast: 120ms;
    --z-card: 1;
    --z-overlay: 2;

    color-scheme: light dark;
  }
  @media (prefers-color-scheme: dark) {
    :root { --surface: var(--abyss); }
  }
}
```

```css
/* card.css — one component: base, states, container response,
   motion policy, print lane. */
@layer components {
  .card {
    background: var(--surface-raised, #0e1930);
    border: 1px solid var(--accent, #5b8cff);
    padding: var(--space-4, 1rem);
    container-type: inline-size;
  }
  .card__title { margin-block: 0 var(--space-2, 0.5rem); }
  .card:has(> .card__media) {
    display: grid;
    gap: var(--space-4, 1rem);
  }
  @container (min-inline-size: 28rem) {
    .card:has(> .card__media) {
      grid-template-columns: 10rem 1fr;
    }
  }
  .card__action {
    transition: opacity var(--duration-fast, 120ms) ease-out;
  }
  .card__action:focus-visible {
    outline: 2px solid var(--accent, #5b8cff);
    outline-offset: 2px;
  }
  .card__action:disabled { opacity: 0.5; }
  @media (prefers-reduced-motion: reduce) {
    .card__action { transition: none; }
  }
  @media print {
    .card { border-color: #000; background: none; }
  }
}
```

This is a teaching extract, not a claim to implement the delivery,
build, or testing policies; a production tree adds the layout and
utilities layers and the small element-named reset.

## Suggested repository layout

```text
styles/
  main.css          # layer order statement + layered imports only
  reset.css
  tokens.css
  base.css
  layout.css
  components/
    card.css
    field-note.css
  utilities.css
stylelint.config.*  # committed, project root
```

Tool configuration, dependency pins, and CI checks live under version
control alongside the styles. Tests sit beside the styles they verify.
Keep generated bundles, caches, credentials, and test scratch
directories out of version control, and record tool versions in CI logs
with environment values redacted.
