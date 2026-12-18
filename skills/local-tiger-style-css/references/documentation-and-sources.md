# Tiger Style CSS — Documentation Rendering and Sources

Detail for `TIGER_STYLE_CSS.md`. Open when publishing this guide (or a
guide like it) with images, HTML, CSS, SVG, video, JavaScript, or
mathematics, and when checking a claim against its source.

## Images

Use images only when they explain a relationship better than text.
Give each image descriptive alternative text and ship the asset in the
same repository. Prefer a static SVG for precise diagrams and WebP/PNG
for screenshots. Strip private metadata and credentials from
screenshots before publication. A linked image must exist; this guide
contains no placeholder image links, and the contract stays available
as prose so an image failure cannot hide a rule.

## HTML

Use semantic Markdown first. Native disclosure widgets provide
progressive enhancement without scripts:

<details>
<summary><strong>Failure contract</strong></summary>

A stylesheet failure identifies which layer lost and why. The reader's
page must remain usable with any single layer removed; the base layer
alone still delivers readable, navigable content.

</details>

Do not embed unsanitised user HTML. A trusted documentation renderer
is a separate execution environment from the application documented.

## CSS in documentation

Styling must not carry meaning that disappears when CSS is removed.
Use a local stylesheet in a controlled documentation site; hosted
renderers may strip it. Maintain readable contrast, keyboard focus
visibility, and a printable view, the rules of this guide applied to
the guide's own presentation:

```css
.tiger-note {
  border-inline-start: 0.25rem solid var(--accent, #087ea4);
  padding-inline-start: 1rem;
}
@media print {
  .tiger-interactive { display: none; }
}
```

This is an illustrative stylesheet, not active content required by
this guide. Avoid remote fonts, trackers, and styles used merely to
present a coding standard.

## SVG diagrams

For architecture drawings, the cascade-tier diagram is the canonical
one for this guide, use static SVG with a title, description, explicit
view box, and no scripts or external resource loads. Treat an
untrusted SVG as active document content until sanitised. Store actual
assets alongside the guide. A straight sequence of labels is better
expressed in prose than in a large decorative diagram.

## Video

Video can demonstrate a DevTools cascade inspection or a lint-fix
workflow; it must not be the only source of a rule. Provide a
transcript or accompanying steps, playback controls, and captions
where practical, and a link fallback. Do not autoplay. Verify any
referenced file exists before enabling such markup in a published
page; no media files are bundled with this guide.

## JavaScript in documentation

Documentation does not require JavaScript. Prefer `<details>` for
disclosure and plain links for navigation. The full standard must
remain readable with scripts disabled, and no executable scripts are
embedded in this guide. Where a trusted documentation site adds
interactivity, scripts stay local under an appropriate Content
Security Policy.

## Renderer compatibility

| Feature | Plain Markdown reader | GitHub-style host | Controlled docs site |
| --- | --- | --- | --- |
| Text, tables, fenced code | Text remains useful | Supported with GFM tables | Supported |
| Relative links/images | Host-dependent | Supported when assets exist | Supported |
| `<details>` | May display markup | Usually supported | Supported |
| SVG, video | Link/text fallback | Sanitised or restricted | Policy-dependent |
| CSS and JavaScript | Not needed | Often removed | Optional, trusted only |
| Mathematics | Source remains readable | Host extension | Math renderer needed |

The shared contract and language examples remain understandable
without rich rendering. No renderer is instructed to enable untrusted
scripts.

## Sources

The family structure and engineering priorities come from the Tiger
Style guide family itself (Lua guide as structural template; this
volume's language adaptation). Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language and platform references (feature status verified against MDN
on 2026-10-15; re-verify at adoption time):

- **[C1]** [MDN: `@layer`](https://developer.mozilla.org/en-US/docs/Web/CSS/@layer) — layer mechanics, unlayered precedence, `!important` reversal.
- **[C2]** [CSS Cascading and Inheritance Level 5](https://www.w3.org/TR/css-cascade-5/) — the normative cascade order.
- **[C3]** [MDN: Container queries](https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_containment/Container_queries) and [`@container`](https://developer.mozilla.org/en-US/docs/Web/CSS/@container) — size, style, and scroll-state queries and their availability tiers.
- **[C4]** [MDN: `:has()`](https://developer.mozilla.org/en-US/docs/Web/CSS/:has) — relational selection, specificity of the argument, and invalidation guidance.
- **[C5]** [MDN: CSS nesting](https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_nesting) — nesting syntax and availability.
- **[C6]** [MDN: CSS logical properties and values](https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_logical_properties_and_values) — the flow-relative vocabulary.
- **[C7]** [MDN: `@scope`](https://developer.mozilla.org/en-US/docs/Web/CSS/@scope) — the scoping at-rule.
- **[C8]** [Can I use](https://caniuse.com) — the standing per-version verification route; this guide cites Baseline tiers rather than reproducing version matrices.
- **[C9]** [stylelint](https://stylelint.io/) and its user guide — the lint engine and configuration model.
- **[C10]** The estate's own configuration: diver `lsp/css_ls.lua`
  (`vscode-css-language-server`), `lua/linters/stylelint.lua`, the
  formatter catalog's prettier entries, and `lua/config/lang/css.lua`
  (save-time format/fix-all/import stages, project-local stylelint).

The numeric limits, naming choices, layer order, and budget defaults
in this guide are policy choices of the Owner's house standard, not
claims that the CSS specifications mandate them.
