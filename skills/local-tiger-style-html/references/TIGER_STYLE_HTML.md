<!-- TIGER_STYLE_HTML.md — Independent language adaptation; no active scripts. -->
# Tiger Style for HTML

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0 · **Target:** HTML Living Standard, evergreen browsers ·
**Line width:** 100 columns · **Platform:** documents neutral, tooling Arch

Independent adaptation of TigerBeetle's Tiger Style and Tiger Style for
Lua v1.0; not official TigerBeetle. No compiler, no author runtime, silent
parser recovery: rigor lives in gates, semantics, and budgets. Plain
Markdown; no required remote assets or scripts.
**MUST** = safety requirement; **SHOULD** = default changeable with a
documented reason. Spec facts and project policy are labeled: the standard
mandates little about authoring quality, so most of this guide is policy,
enforced by gates, never disguised as spec.

## 1. Contract and runtime

Hierarchy: (1) correctness, invariants, bounds, authority; (2) predictable
resources, measured costs; (3) readability, review, testing. The contract
is a **document outline declared up front**: purpose in
one sentence; landmarks (`header`, `nav`, `main`, `footer`, any
`aside`); heading order; forms and what each submits; subresources and
owners; budgets (§3). Check the finished document against it — structure
discovered by reading has no contract. Per document: **outline → author →
validate → repair → ship**; state what happens when each subresource fails
(legible without CSS, usable without scripts, unless the contract says
otherwise in writing).

No version to pin: "HTML5" is a historical snapshot, `<!DOCTYPE html>` a
parser mode switch — any other doctype is a defect in new work. Serve
`text/html` UTF-8, declare encoding in the document; a disagreeing
transport header is fixed at the boundary. **Parsing never fails:**
specified recovery always yields a DOM, often not the pictured one nor the
tree assistive technology builds, so correctness is observable only by
validating, never by opening the page. **Four readers** — parser,
accessibility tree, crawler, human — consume the same bytes; the browser is
most forgiving, so author for the strictest. **Support moves** on the
Baseline clock (newly available across core evergreen browsers, widely
available thirty months later): verify `dialog`, `popover`, `inert`,
`loading`, `fetchpriority` in MDN/web-features [H2][H3] the day you check,
not from memory including this guide's (§9 checked 2026-10-14).

## 2. Document layout

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Page purpose — Site name</title>
  <!-- description, styles, deferred scripts -->
</head>
<body>
  <!-- landmarks, reading order -->
</body>
</html>
```

- Encoding declaration within the first 1024 bytes; first in `head` is the
  only reliable place. `lang` on `html` required (pronunciation,
  hyphenation, translation); foreign-language subtrees carry their own.
- Exactly one `title`, purpose before brand. Body in reading order: skip
  link, `header`, `nav`, `main`, `footer`; source order is reading order is
  focus order (§4), layout is CSS's job.
- `head` minimal, ordered: encoding, viewport, title, description,
  stylesheets, deferred scripts, hints; anything else needs a findable
  reason. Metadata in `head`, flow content in `body` — misplaced content is
  parse-recovered into surprising places.
- Fragments declare the landmarks/sections they contribute; no smuggled
  second `main`, stray heading level, or duplicate `id` on assembly (§5).

## 3. Gates and budgets

Validators are assertions run as **gates**: fail, and the document does not
ship. (1) **Nu Html Checker (vnu)** [H4]: Living Standard conformance,
**zero errors on the assembled document**. Pin it — no numbered majors
after 20.6.30, so record the `latest` artifact, jar digest, or container
tag; upgrading it is a compiler upgrade, every gate re-run; warnings
triaged, not ignored. Hosted validator.w3.org/nu is for one-off looks; a
network-dependent gate is not a gate — run vnu locally, offline.
(2) **SuperHTML check** [H5]: stricter syntax/nesting/attribute reading,
flagging spec-legal obvious errors (omitted `</li>`); where it and vnu
disagree, stricter wins for hand-authored documents. (3) **Semantic lint**
(HTMLHint [H6], html-validate [H7]): labels, alt presence, heading order,
duplicate ids, accessible names; html-validate also checks fragments
offline. Invariants: one `main`; heading levels rise by at most one; ids
unique; every `img` alted; every control labeled; every `iframe` titled.
One `h1` is **policy**, keeping the outline human-auditable. Assertions
diagnose authoring; they never replace runtime boundaries (§7).

**Bound everything** — unbounded documents fail like unbounded loops,
gradually then on the largest input. Named constants in project docs,
checked in the pipeline; starting values (policy, tuned per project):

| Budget | Constant | Start |
| --- | --- | --- |
| Document weight (HTML, compressed) | `DOCUMENT_BYTES_MAX` | 100 KB |
| DOM nodes | `DOM_NODES_MAX` | 1,500 |
| Nesting depth | `ELEMENT_DEPTH_MAX` | 32 |
| Subresources | `SUBRESOURCE_COUNT_MAX` | 50 |
| Images | `IMAGE_COUNT_MAX` | 30 |
| Form controls per form | `FORM_CONTROLS_MAX` | 100 |
| Table cells per table | `TABLE_CELLS_MAX` | 10,000 |

Collections bounded at the producer (pagination is a markup contract).
Third-party embeds count double, each naming owner and failure appearance.
Measure in developer tools/Lighthouse; unmeasured budgets are wishes.

## 4. Order, failure, absence

**DOM order, visual order, and focus order agree.** CSS places things; a
layout needing `row-reverse`/absolute/grid placement to look right while
reading wrong is a defect. `tabindex` never positive: `0` only for a
genuinely interactive custom element (last resort, §9), `-1` only for
script-managed targets like a skip-link destination. Keyboard alone
completes every sequence, in visual order, focus always visible. Long
documents: contents list of fragment links whose targets exist — a missing
`id` target is a broken branch, link-checked as a test.

Design failure appearances in the contract. **Images:**
`width`/`height` reserve the box; alt is the error message; no inline
`onerror` over missing assets — fix the pipeline, keep failure visible in
testing. **No CSS:** legible and ordered; semantics survive. **No scripts:**
content, navigation, form submission, `details` disclosure all work;
script-only functions are named in the contract. **Error documents:** real
404/410 pages, landmarks, working search/navigation, correct status — a
soft-404 lies to every reader. Crawl the built site, fail internal 404s.
Never redirect failure home: state what happened, preserve input, offer the
next step.

**Alt is the null discipline of images:** *missing* always a defect;
*empty* (`alt=""`) deliberately decorative; *descriptive* conveys the
information in context, not "image of…", filename, or caption repeated. The
page author writes it. **Boolean attributes are presence:** `disabled`,
`hidden`, `required`, `checked`, `readonly`, `multiple`, `open` are true at
any literal value (`disabled="false"` disables); generators omit them for
false; bare beats `disabled="disabled"`. **Emptiness is designed:** empty
lists/tables/search results state they are empty and what would fill them;
no empty script scaffolding without that contract. `hidden` removes a
subtree from every reader and focus; `aria-hidden="true"` only on
decorative, non-focusable content.

## 5. Data, forms, components, scope

Native shape per data: `ul`/`ol`+`li` groups (navigation = list in `nav`);
`dl`/`dt`/`dd` name–value; `table` only when meaning needs row *and*
column; `blockquote`+`cite`, `q` (browser supplies quotes); `time
datetime` machine-readable; `code`/`kbd`/`samp`; `pre` exact, never
re-indented by generators. Headings are the table of contents, not sizes.

Numbers carry units/domains: `img`/`video` `width`/`height` are CSS-pixel
aspect-ratio contracts matching intrinsic ratio; `maxlength`/`min`/`max`/
`step`/`size`/`rows` are hints in stated units (characters, not bytes),
never enforcement; spans must match the table grid (spans everywhere = two
tables or a list); counts generated from the items' own source; no CMS
silently reformatting quantities, dates, units.

**Forms are the state boundary.** GET safe shareable queries, POST
mutation; state change behind GET MUST NOT exist. Submitting controls are
named or silently omitted — review what a form sends. Constraints are
hints; the server revalidates everything (client/server disagreement = two
bugs). `autocomplete` tokens on personal-data fields are contract and WCAG.
`fieldset`/`legend` group; required in text, not color/asterisk alone;
errors via `aria-describedby`, input preserved. Buttons: verb+object;
`type="button"` when not submitting (default submits). Multi-step state in
URL or server, never script variables alone.

Components are functions: contract of inputs, guaranteed structure, caller
invariants, required heading level/landmark/owned ids — duplicate `id` on
reuse is a component bug. `template` for inert markup, not `hidden` divs.
Custom elements lowercase-hyphenated and useful before their script runs,
else server-render. Compose small native parts; countable attributes.
Fragments inherit page obligations; assembled page is the final gate.
Shadow DOM only for `iframe`-like isolation. An `iframe` is a separate
origin/trust realm: a network boundary.

## 6. Resources, memory, performance, determinism

`loading="lazy"` below the fold, MUST NOT on the primary image. `preload`
only what this page needs now; unused preloads are pure cost. Many
`video`s hold decoders/buffers: `preload="none"` + poster. Dynamic regions
bounded, emptied deliberately. `beforeunload`/unsaved warnings sparingly,
only against losing user work.

The DOM is the memory model: nodes first, depth second. Flatten wrappers
with no semantics/styling/script hook. No inline `style`. Hidden content
is still parsed/styled/held — don't render, use `template`, or select
server-side instead of shipping three variants and hiding two. A nav block
generated per page is fine; three copies in one page is not.

Head stylesheets few/small (they block paint by design); head scripts
`defer`/`async`; synchronous third-party scripts forbidden in new work.
Largest contentful element `fetchpriority="high"`, never lazy, one per
page; below fold inverse. Images sized, `decoding="async"` offscreen,
`srcset`/`sizes` for the needed size. Preload ≤1 critical font file;
`font-display` is stylesheet policy. Measure real pages/networks against
budgets; untooled speed claims are marketing.

Same source, same bytes: stable attribute order preserved by hand edits;
no timestamps, random ids, "generated at" times, unordered-map iteration
(ids derived from content); formatting idempotent and gated; generator
upgrades reviewed over the whole-site diff.

## 7. Security, paths, pipelines, async

**Encode by context at the boundary, by the owning layer:** text,
attribute, URL, script escape differently (`javascript:`/`data:` are URL
payloads; `</script>` ends a script from inside). The templating layer
MUST know each interpolation's context; hand-rolled escaping confuses
them; double-encoding is corruption signing a double-encoding pipeline.

No inline handlers, no exception (CSP `unsafe-inline`, hidden behavior);
strict-CSP-breaking markup is wrong markup. No `javascript:` URLs.
`target="_blank"` rare + `rel="noopener"` (`noreferrer` to hide source);
implied-`noopener` verified on MDN, not trusted [H2]. `iframe`: `title` +
least `sandbox`, ideally none; `allow-scripts`+`allow-same-origin` on a
same-origin frame removes its sandbox; cross-origin `referrerpolicy`,
consider `credentialless`; named owner per embed. Non-self-hosted
scripts/styles: `integrity`+`crossorigin` or no load. Forms `https` to
controlled origins; no credentials/tokens in URLs/hidden fields, no
secrets in markup. User markup = text, or a reviewed sanitizer allowlist;
framework-escapes claims verified in writing per framework.

One URL policy per site (root-relative breaks under subpaths,
document-relative on depth moves, mixed worst), generator-enforced.
Case-sensitive paths on Linux; link-check where case matters. No `file://`,
machine paths, `localhost` outside dev fixtures, credentials in URLs.
Published paths append-only; redirect deliberate changes. Downloads declare
`download`, format/size in link text.

Pipelines: bounded inputs/include depth/recursion; exit codes checked,
validators/link-check on output, nonzero fails; no render-time fetches
without pinning/integrity; request-time generation gets the same encoding
review and fixture validation; intermediates out of the published tree —
ship the build log's reviewed artifact set.

`defer` in document order, `async` whenever it lands; order-dependent
`async` is a race; modules defer by default. Meaning/layout independent of
arrival order. Hints sparingly (`preconnect` few, `dns-prefetch`
plausible, none speculative). Third-party tags `async` or not at all, never
gating paint/submission. Late content reserves space — layout shift is a
concurrency bug.

## 8. Naming, formatting, comments, dependencies

Classes name what, not how it looks (`.alert`, not `.red-box`); lowercase
hyphen ASCII. Ids scarce/structural (fragment, label/ARIA, landmark),
never reusable styling hooks, never duplicated. `data-*`: stable,
namespaced, documented contract; state in `data-state`/`aria-expanded`,
not class names. Element choice is naming (`section` claims a heading,
`button` claims it acts).

One formatter per document class, wholesale, check in pipeline. House
formatter: **SuperHTML** [H5], unconfigurable by design, `superhtml fmt
--check` is the argument; diver falls back prettierd → prettier →
SuperHTML for heavily templated/embedded files; exactly one tool per file,
never two in sequence. 100 columns where permitted; source wrap is
review-only (`pre` exempt). Values double-quoted, booleans bare, void
elements slashless (`<br>`). **Close every element explicitly** — omitted
`</li>` is indistinguishable from a typo.

Comments are public: why, with spec/ticket reference, never narrating the
tag; no commented-out markup shipped; no `--` in comment bodies (leaks the
rest into the page); contracts/budgets beside templates, not atop outputs;
publish-on-purpose test.

**Vanilla first:** native modal/disclosure/popover/validation/lazy (§9)
means dependencies justify themselves against the native feature in
writing. Emitters own validity/escaping under the same gates; "the
framework handles it" is a finding, not a control. Pin with provenance;
unpinned CDN scripts forbidden (SRI minimum, self-host preferred). Count
runtime bytes, markup bloat, upgrade treadmill in budgets. Removing a
dependency is a feature.

## 9. Native elements and accessibility

Semantic elements over div-soup (`header`, `nav`, `main`, `article`,
`section`, `aside`, `footer`, `figure`/`figcaption`, `address`, `search`);
ask what each `div` pretends to be. Tables tabular only: `caption`, `th`,
`scope`/`headers`.

`<dialog>`+`showModal()` is the modal (top layer, inert background, focus
containment, Escape, restoration), Baseline widely available Sep 2024
[H3]; `form method="dialog"` closes script-free. `popover` non-modal
overlay (light-dismiss, top layer), newly available Jan 2025 [H3]: degrade
to `details`, never sole path to essential content until graduated or
audiences verified. `inert` disables a subtree at once; newly Apr 2023,
widely Oct 2025 [H3]. `details`/`summary` native disclosure; shared `name`
= exclusive accordion. Parser recovery/optional end tags are generosity,
not technique; `script`/`style`/`textarea`/`title` tokenize specially.
UTF-8 literal; references only where escape is required or characters are
invisible/ambiguous. (Statuses checked 2026-10-14; re-verify, §1.)

One `header`/`main`/`footer` ordinarily; repeated `nav`s named ("Primary",
"Breadcrumb"). Headings nest without skips, describe sections, never sized
by level choice. Every control labeled; placeholder is a hint, never the
label; icon buttons named. Focus visible, visual order; outline removed
only for equal-or-better; script focus only where implied; dialog close
restores opener focus. First rule of ARIA: native instead of roles; no
ARIA beats bad ARIA [H8]; ARIA only past native semantics (live regions,
`aria-expanded`/`controls`, `aria-describedby`). `track` captions,
transcripts, `iframe` titles. Link text meaningful out of context.
Automated checks + keyboard walk + screen-reader skim (automation catches
perhaps a third of barriers).
Target WCAG 2.2 AA [H9] unless a project states otherwise.

## 10. Testing and review

Half validation, half adversarial, on the **built assembled site** plus
fragment unit checks. Validation: gates clean in pipeline; internal
links/fragments resolve, zero internal 404s (external sampled); labels,
alt, headings by lint/axe; keyboard walk in order, focus visible;
screen-reader outline matches the contract; budgets pass; legible
CSS-off, functional scripts-off. Adversarial fixtures rejected or survived:
malformed nesting; injection per encoding context inert in output bytes;
missing labels, placeholder-labels, duplicate ids, smuggled second `main`;
keyboard traps; `target="_blank"` without `rel`; unsandboxed cross-origin
iframes; mutating GET; dimensionless layout-critical images; oversize
collections refused at the producer; fragments breaking the assembled page.
Fixed fixtures re-run on toolchain upgrades — a validator that stops
catching one has regressed. Exceptions name owner/reason/evidence/date.
**Final rule:** outline, invariants, form effects, owners,
failure behavior, and budgets are identifiable without reverse-engineering
hidden conventions.

## Sources

Reviewed 2026-10-14; match docs to pinned versions, re-verify Baseline.
Budgets, naming, one-`h1`, reference document: policy, not spec. No
`VALIDATION.md` in this skill as of 2026-12-13; projects record their own.

[H1] [HTML Living Standard](https://html.spec.whatwg.org/multipage/) ·
[H2] [MDN HTML](https://developer.mozilla.org/en-US/docs/Web/HTML)
(compatibility data = support record) ·
[H3] [Baseline](https://web.dev/baseline) + web-features (§9 statuses) ·
[H4] [vnu](https://github.com/validator/validator),
[hosted](https://validator.w3.org/nu/) ·
[H5] [SuperHTML](https://github.com/kristoff-it/superhtml) ·
[H6] [HTMLHint](https://htmlhint.com/),
[config](https://htmlhint.com/configuration/) ·
[H7] [html-validate](https://html-validate.org/) ·
[H8] [Using ARIA in HTML](https://www.w3.org/TR/using-aria/) ·
[H9] [WCAG 2.2](https://www.w3.org/TR/WCAG22/) ·
[H10] [Firefox Debug Adapter](https://github.com/firefox-devtools/vscode-firefox-debug),
[vscode-langservers-extracted](https://github.com/hrsh7th/vscode-langservers-extracted),
[markuplint](https://markuplint.dev/) (diver linter set) ·
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md)

## Detail Files

- `references/authoring-detail.md` — full §§5, 8, 9 (data/forms/components,
  naming/formatting/comments/dependencies, native elements/accessibility).
  Open with `muse.read` beyond the condensed rules.
- `references/delivery-detail.md` — full §§6–7 (resources, performance,
  determinism, security, paths, pipelines, async). Open with `muse.read`
  for loading, encoding, embedding, or pipeline work.
- `references/reference-document.md` — worked reference page and site
  layout. Open with `muse.read` to build from an example.
- `references/testing-and-toolchain.md` — Arch rules, gate commands, full
  fixtures. Open with `muse.read` when wiring gates or tests.
- `references/review-aids.md` — checklist and anti-patterns. Open with
  `muse.read` at review time.
