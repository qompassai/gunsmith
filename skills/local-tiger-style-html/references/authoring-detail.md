# Tiger Style HTML — Authoring Detail

Detail file for `TIGER_STYLE_HTML.md`. Open when writing data markup,
forms, components, names, formatting, comments, dependencies, native
elements, or accessibility structure. The main guide carries the
condensed rules; this file holds the full reasoning and edge cases.

## 5. Data, forms, components, scope

Each data shape has a native element. Groups are lists — `ul` unordered,
`ol` ordered (rankings, steps), `li` children only; navigation is a list
inside `nav`; a row of `div`s styled as a list announces itself as nothing.
Name–value pairs are `dl`/`dt`/`dd`. Tabular data — meaning from row *and*
column position — is `table`, and only tabular data earns one (§9).
`blockquote` for quoted passages with `cite` naming the source URL where
one exists; `q` inline (the browser supplies quotation marks; do not type
them too). `time` carries machine-readable `datetime`; a date only humans
can read is half-published. `code`/`kbd`/`samp` for code, input, output;
`pre` preserves whitespace exactly and generators must not re-indent it.
Headings are the table of contents, not font sizes; a list of links is not
a sitemap unless marked up as navigation.

Numbers in markup have units and domains a reviewer can state.
`img`/`video` `width`/`height` are CSS pixels defining the aspect ratio
that reserves space — layout contracts, not display sizes; CSS may scale
the box, but values must match the intrinsic ratio or the page distorts.
`maxlength`, `minlength`, `min`, `max`, `step`, `size`, `rows` are UI hints
in stated units (characters, not bytes) and never enforce a boundary.
`colspan`/`rowspan` declare table geometry; a span disagreeing with the
grid is a spec violation, and a table needing spans everywhere is usually
two tables or a list. Counts in content are generated from the same source
as the items they count — a hand-typed "12 results" over 11 generated items
is a number with no owner. Do not let a CMS silently reformat quantities,
dates, or units between data and markup.

**Forms are the state boundary**, the one place HTML mutates the world;
review each as a function signature with side effects. `method`/`action`
tell the truth: GET for safe, repeatable queries whose parameters belong in
a shareable URL, POST for any mutation; a state change behind GET (delete
link, "click to confirm" URL) MUST NOT exist — it is a prefetch, crawler,
or attacker away from firing uninvited. Every control that submits data has
a `name`, or the browser silently omits it; review a form by what it sends,
not what it shows. Constraint attributes (`required`, `pattern`,
`type="email"`, `min`/`max`) are hints that catch typos early; the server
revalidates everything, always, since the request may not have come from
this document — client/server validation disagreement is two bugs.
`autocomplete` tokens (`name`, `email`, `street-address`, `cc-number`, …)
on personal-data fields are contract: how browsers and password managers
type correctly, and a WCAG requirement. Group controls with `fieldset`,
name the group with `legend` (radio/checkbox sets are unanswerable without
it), mark required in text not color or asterisk alone, and point error
text at its control with `aria-describedby`, input preserved on redisplay.
Buttons say verb and object ("Save draft", "Place order"), never "Click
here" or bare "Submit" among several forms; `type="button"` for
non-submitting actions, since a `button` in a form defaults to submit and
that default has fired more accidental mutations than any attacker.
Multi-step state lives visibly in the URL or on the server; script-variable
state dies with the tab and cannot be linked, refreshed, or audited.

Reusable fragments are the functions of a document codebase, each with a
contract: inputs accepted (attributes, slots, data), structure guaranteed,
invariants owed by the caller. A component states its required context —
heading level (never a hardcoded `h2` dropped under an `h4`), landmark, ids
owned; a duplicate `id` from using it twice is a component contract bug.
`template` holds inert markup (not rendered, loaded, or announced) and is
the honest "markup we may need later", unlike a `hidden` div every reader
pays for. Custom elements: lowercase, hyphenated, progressively upgraded,
content useful before the script runs because it may not; one rendering
nothing without JavaScript is a script with extra steps — write the script
or server-render. Prefer composing small native parts (`details`, `dialog`,
a list) over one framework component with forty attributes; keep the
attribute contract surface countable.

Scope is real. A fragment validated alone inherits obligations from its
page — heading level, landmark, id namespace; the assembled page is the
final gate, fragment checks are unit tests, not integration tests. Shadow
DOM genuinely encapsulates style and tree, at the price of hiding content
from find-in-page, some assistive paths, and light-DOM tools: reach for it
for `iframe`-like isolation without the document, not as a styling trick.
An `iframe` is a separate realm with its own origin and trust (§7); treat
its boundary like a network boundary, because it is one.

## 8. Naming, formatting, comments, dependencies

Classes name what a thing is, not how it looks: `.alert`, `.invoice-total`,
`.author-byline` survive redesigns; `.red-box`, `.big-text`, `.left-col`
become lies at the first rebrand. Lowercase, hyphen-separated, ASCII. Ids
are scarce and structural — fragment targets, label/ARIA associations,
landmark identity — never reusable styling hooks (an id styles exactly one
thing; that is the point), never duplicated, generated ids derived from
content. `data-*` attributes are a script/test contract surface named like
API fields: stable, namespaced against collision (`data-lightbox-src`),
documented with the component; state goes in `data-state` or
`aria-expanded`, not smuggled into class names, and ARIA state attributes
are the channel for accessibility-relevant state. Element choice is naming:
`section` claims a heading, `button` claims it acts.

One formatter per document class, output accepted wholesale, check wired
into the pipeline; after adoption the formatter is right by definition. For
complete hand-authored documents the house formatter is **SuperHTML** [H5],
which accepts no configuration by upstream design — canonical or not, and
`superhtml fmt --check` is the whole argument. In the Owner's diver the
HTML chain runs prettierd, then prettier, then SuperHTML as fallbacks for
contexts SuperHTML's strict validation does not cover (heavily templated or
embedded-language files); exactly one tool formats a given file, never two
in sequence — ping-pong is diff noise and occasionally corruption. Line
width follows the 100-column target where the formatter permits; source
wrapping is a review affordance only (the browser reflows; `pre` exempt and
untouchable). Attribute values always double-quoted, boolean attributes
bare, void elements without the XHTML slash in `text/html` (`<br>`, not
`<br/>` — the slash is parser-ignored and implies an XML contract the
document does not have). **Close every element explicitly**, including
optional end tags (`li`, `p`, `td`, `option`): optional tags are a
compression feature, and in hand-written markup an omitted `</li>` is
indistinguishable from a typo, which is why SuperHTML flags it. Generators
emitting them must be provably correct; savings are never worth it below
budget.

Comments are public — view-source ships them — so held to published
writing: comment **why** (ordering, tolerated embed, looks-wrong-but-correct
with spec/ticket reference), never narrate the next tag. No commented-out
markup in shipped documents: unversioned, unvalidated, world-visible;
version control remembers, and build-time notes live in template source,
stripped by the pipeline. A comment body must not contain `--`, which ends
comment parsing early and leaks the remainder into the page. Structural
documentation (page contract, component contracts, budgets) lives beside
the templates, referenced from the skill, not repeated atop every output.
Required license/attribution notices are short and factual; everything else
passes one test: would we publish this sentence on purpose?

A framework emitting markup is a dependency owning unaudited behavior.
**Vanilla first:** the platform ships modals, disclosure, popovers, form
validation UX, and lazy loading natively (§9), so a dependency justifies
itself against the native feature it replaces, in writing, at adoption — a
framework for a static page, a library to open one dialog, a runtime to
render a list is a permanent cost against a one-time saving. Whoever emits
markup owns its validity and escaping: framework output passes the same
gates on the assembled page, escaping claims verified once and recorded;
"the framework handles it" is a finding, not a control. Pin generators and
frameworks, record versions with output provenance; an unpinned CDN script
updates itself and is forbidden (SRI is the minimum, self-hosting the
preference). Count full weight in the budgets: runtime bytes, markup bloat
(where wrapper `div`s breed), upgrade treadmill. Removing a dependency is a
feature.

## 9. Native elements and accessibility

Semantic elements over div-soup: `header`, `nav`, `main`, `article`,
`section`, `aside`, `footer`, `figure`/`figcaption`, `address`, `search`
carry landmark or structural meaning to every reader free; a `div` carries
none. Ask of every `div`: "what element is this pretending to be?" Tables
are tabular data only, with `caption` naming the table, `th` header cells,
and `scope` (or `headers`/`id` for irregular grids) stating what each header
governs; layout tables announce gibberish, and grid/flexbox ended the excuse
years ago.

- **`<dialog>` is the modal.** `showModal()` supplies top layer, inert
  background, focus containment, Escape, and focus restoration — the five
  behaviors hand-rolled `role="dialog"` got wrong. Baseline *widely
  available* September 2024 [H3], checked 2026-10-14; pair with
  `form method="dialog"` for the no-script close path.
- **`popover` is the non-modal overlay** (menus, tooltips, toasts) with
  light-dismiss and top-layer rendering. Baseline *newly available* January
  2025 [H3]: interoperable across evergreen browsers, but young on the
  thirty-month clock. Use where failure degrades gracefully to `details` or
  plain disclosure; never the only path to essential content until it
  graduates or the audience's browsers are verified.
- **`inert`** disables a subtree — focus, clicks, find-in-page, assistive
  exposure — in one attribute; newly available April 2023, widely since
  October 2025 [H3]. It replaces scripting `tabindex="-1"` onto every
  focusable descendant of a background region.
- **`details`/`summary` is native disclosure**, keyboard- and AT-operable
  with no script; exclusive accordions share a `name` across `details`.
  Reach for it before a scripted accordion.
- Optional end tags and parser recovery are spec generosity, not technique
  (§8). Know the specially-tokenized elements — `script`, `style`,
  `textarea`, `title` — where markup-looking text does not tokenize as
  surrounding markup does (the `</script>` problem, §7).
- Author in UTF-8, write characters literally; reserve character references
  for context-required escapes (`&`, `<`, `>` in text; quotes in attributes)
  and genuinely invisible or ambiguous characters. Numeric references
  through prose make source unreviewable.

Accessibility is what the semantic structure is *for*; a validating page
using native elements has done most of the work. Landmarks orient: one
`header`, `main`, `footer` in the ordinary case; repeated `nav`s each carry
an accessible name (`aria-label`/`aria-labelledby`) so a landmarks menu
reads "Primary", "Breadcrumb", "Footer", not "Navigation" thrice. Headings
nest without skips and describe their section, never chosen for font size;
screen-reader users navigate by headings as sighted users scan, so broken
order is a broken map. Every control has a programmatic label — `label` by
`for`/`id` or wrapping, also its visible label where possible; placeholder
is a format hint, never the label (it vanishes on input, fails contrast in
most themes); icon-only buttons take `aria-label` or visually hidden text
("button" is not a name). Focus is visible and follows visual order; never
remove an outline without an equal-or-better indicator, never script focus
where the user's action did not imply it; dialog close returns focus to the
opener natively. **First rule of ARIA:** use the native element or attribute
instead of re-purposing and adding roles; no ARIA is better than bad ARIA
[H8]. `role="button"` on a `div` buys an announcement and no keyboard
behavior; `aria-hidden` on focusable content strands keyboard users on
unnamed elements; a role disagreeing with behavior is worse than none.
Spend ARIA only where native semantics run out: live regions,
`aria-expanded`/`aria-controls` on scripted disclosure, `aria-describedby`
for error and help text. Media carries alternatives: `track` captions for
video with speech, transcripts for audio, alt discipline (§4), and an
`iframe` `title` stating what the embedded document *is* before it loads.
Link text makes sense out of context ("the 2026 rate table", never "click
here"); link lists are a navigation mode. Test with automated passes
(html-validate accessibility rules, axe-core) plus a manual keyboard walk
and screen-reader skim of heading/landmark lists; automation catches perhaps
a third of real barriers, so the walk is not garnish. Conformance target:
WCAG 2.2 AA [H9] unless a project states otherwise — a legal/procurement
reality in many jurisdictions and a useful floor for "done."
