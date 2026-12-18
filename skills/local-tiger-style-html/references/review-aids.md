# Tiger Style HTML — Review Aids

Detail file for `TIGER_STYLE_HTML.md`. Open at review time. Every line
here restates a rule from the main guide in checklist or anti-pattern
form; the guide is the authority when wording differs.

## Review checklist

- [ ] The document contract is declared: purpose, outline, forms, owners,
      budgets.
- [ ] Runtime facts stated: Living Standard target, encoding, `lang`; feature
      support verified in compat data, not assumed.
- [ ] vnu reports zero errors on the assembled document; SuperHTML and lint
      are clean; checker versions are recorded.
- [ ] Assertions diagnose authoring; hostile input is still encoded and
      bounded at the boundaries.
- [ ] Budgets are named and measured: bytes, nodes, subresources, embeds.
- [ ] DOM order, visual order, and focus order agree; no positive `tabindex`.
- [ ] Every failure mode has a designed appearance: missing CSS, missing
      scripts, missing images, error documents with correct status.
- [ ] Alt's three states used deliberately; boolean attributes omitted when
      false; empty states say they are empty.
- [ ] Forms: honest `method`/`action`, named controls, `autocomplete` set,
      hints labeled as hints, server revalidates.
- [ ] No inline handlers, no `javascript:` URLs; iframes sandboxed and
      titled, CDN subresources pinned with SRI or self-hosted.
- [ ] Images sized, lazy only below the fold; one `fetchpriority="high"`;
      scripts deferred; no synchronous third-party code.
- [ ] Generated output is byte-reproducible; attribute order stable;
      formatting is one tool's, checked in the pipeline.
- [ ] Semantics: native elements everywhere they exist; tables only for
      tabular data; ARIA only past the native boundary.
- [ ] Headings nest without skips; landmarks named when repeated; every
      control labeled; focus visible and returns after dialogs.
- [ ] Dependencies justified against native features, pinned, and counted
      in the budgets.
- [ ] Exceptions to this guide name an owner, reason, evidence, review date.

## Anti-patterns

| Avoid | Prefer |
| --- | --- |
| A `div` with a click handler as a button | A real `button` (keyboard, focus, and announcement free). |
| Inline `onclick=` / `onerror=` attributes | Listeners attached from scripts; CSP stays strict. |
| Placeholder text as the only label | A `label` element; placeholder demoted to format hint. |
| A table used for page layout | CSS grid/flex; tables reserved for tabular data with `th`/`scope`. |
| `alt` missing, or the filename as alt | The three-state discipline: missing is a bug, empty is deliberate, text informs. |
| `target="_blank"` on every external link | Same-tab default; new context rarely, with `rel="noopener"`. |
| `<div class="heading-2">` styled big | An actual `h2` in an unbroken heading order. |
| A framework runtime for a static page | Vanilla HTML with native elements. |
| `disabled="false"` emitted by a template | Omitting boolean attributes entirely for the false case. |
| Commented-out markup shipped to production | Deletion; version control remembers. |
| A hand-rolled modal `div` with a focus trap | `<dialog>` + `showModal()`. |
| Validating fragments and shipping the page unchecked | Gates on the assembled document. |
