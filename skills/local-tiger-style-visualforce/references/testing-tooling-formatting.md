# Tiger Style Visualforce — Testing, Tooling, and Formatting in Full

Detail for `TIGER_STYLE_VISUALFORCE.md` §23, §27, §28, and §30. Open when setting up the edit/scan/deploy/test loop, writing the adversarial half of a page's tests, formatting markup in this estate, or scanning the anti-pattern table during review.

## 23. Formatting

No formatter is wired for Visualforce markup in this estate.
Salesforce's Prettier
documentation does not name Visualforce `.page`/`.component` files
among its supported surfaces, and the estate's own editor
configuration — checked against the live diver config on 2026-10-15 —
confirms that no route fills the gap:

- `.page` files take the `visualforce` filetype, and that filetype has
  no formatter: the formatter registry carries no `visualforce` entry,
  and the language-coverage table records an empty formatter list for
  it. The filetype receives language-server support only.
- `.component` files do not take the `visualforce` filetype at all:
  the filetype rules map the `component` extension, and
  `components/*.component` paths, to `html`. A component edited in this
  estate is therefore formatted, if at all, by the HTML route
  (`prettierd` / `prettier` / `superhtml`, in that order) acting as an
  HTML formatter — not by any Visualforce-aware tool, and with no
  Salesforce or Visualforce Prettier plugin configured anywhere in the
  configuration tree.

So the recorded practice is: **Visualforce pages are hand-formatted**,
under the discipline below, and component files that pass through the
HTML route are reviewed as HTML-formatter output, not as evidence of a
Visualforce formatter. If a project later wires a real formatter for
the `visualforce` filetype, record the tool, its version, and its
parser/plugin here with the date — until then, do not name one.

- Indentation mirrors the component tree: a reader scanning the left
  edge sees the page's structure (form → block → section → fields)
  without reading attributes.
- Keep lines at the 100-column review target; long merge expressions
  and URLs are the accepted exceptions.
- Attribute order is consistent within a project (identity attributes -
  `id`, `value`/`action` - before presentation attributes), so diffs
  show semantic changes instead of attribute shuffles.
- Markup diffs are reviewed like code diffs. A change that reindents a
  page is a separate commit from a change that alters it; the two mixed
  together are unreviewable, which in this guide means unreviewed work
  shipping.

---

## 27. Development Environment

The workstation is the Owner's Arch Linux machine; the runtime is the org.
The toolchain is the Salesforce CLI and its analyzer, both pinned and
invoked from the SFDX project root (`sfdx-project.json` is the root
marker the Owner's editor configuration keys on).

The working loop:

1. Edit markup and controllers in the editor (diver's `visualforce_ls`
   spec supplies markup language support with embedded CSS/JavaScript;
   Apex editing follows the Apex guide's tooling).
2. Scan before deploying - the analyzer is the cheapest org you own:

```sh
# From the SFDX project root. Engine warm-up (PMD/JVM) makes the first
# run slow; that is normal, not a hang.
sf code-analyzer run -w force-app --rule-selector "pmd:Recommended"
```

   The scan MUST report no Visualforce security findings (`VfUnescapeEl`,
   `VfCsrf`) on pages you touched. Confirm the exact rule-selector names
   your installed CLI version exposes with `sf code-analyzer rules` -
   selectors are CLI-versioned surface, and this guide does not pretend
   otherwise.
3. Deploy to a scratch org or sandbox and run the Apex test suite; page
   behavior is verified there (§2), including as the guest user where
   applicable (§28):

```sh
sf project deploy start --target-org <scratch-or-sandbox>
sf apex run test --test-level RunLocalTests --target-org <scratch-or-sandbox> --result-format human
```

4. Promote through the project's normal deployment path only after the
   scan and tests are green on the same artifact that will ship.

No step in this loop runs "on save to production". A page edited in a
production org's built-in editor bypasses the scan, the tests, the code
review, and this guide; it is treated as an incident, not a shortcut.

---

## 28. Testing

Half validation, half adversarial - the estate's standing split, applied
to pages. Controller unit tests (bulk behavior, sharing, CRUD/FLS,
error paths) are specified in the Apex guide's testing section and are
prerequisites here. This section owns what only page-level testing sees.

**Validation half** - the page as designed:

- Each page renders its defined states: populated, empty (no records),
  no-access (main guide §4), and error (action failure leaves records unchanged and
  messages attached to fields).
- The view state budget holds under fixtures at the page's stated scale:
  build the page over data at its budget's row counts and measure the
  view state in the rendered output / development footer (§15). A budget
  that only holds for three test records is not a budget.
- Pagination walks its boundaries: first page, last partial page, empty
  result, and a filter change mid-walk.
- The PDF lane (§31, §39) renders its artifact: the produced PDF is
  opened and checked - page count, no missing images, no browser-only
  layout assumptions - as a file, not as a browser tab.

**Adversarial half** - the page as attacked:

- **Stored-XSS sweep.** Every merge field the page emits is fed payload
  fixtures (tag closers, quote-breakouts, event-handler strings,
  script-in-attribute shapes) through the records and parameters that
  reach it, and the rendered output is inspected for unencoded survival
  - per output context (§18.2), because a field safe in a text node may
  be live in an attribute or a script string on the same page. Any
  payload that survives unencoded is a release-blocking defect.
- **Reflected-XSS sweep.** Page parameters (`{!$Request.*}`,
  `{!$CurrentPage.parameters.*}` consumers) get the same fixtures
  directly in URLs, including the Secure Coding Guide's `<title>`
  shape [V1].
- **CSRF probes.** Every state-changing path is requested by bare GET -
  the page URL with parameters, no form, no token - and must change
  nothing. Every page-load action and constructor is audited for DML by
  test and by the VfCsrf scan (§18.5).
- **Guest exposure checks.** Every guest-reachable page is exercised as
  the site guest user: direct URL access to pages and records outside
  the intended set, remoting calls with tampered ids, and queries
  widened by parameter manipulation. Expected result: the defined
  no-access render and no data - verified from the guest session, not
  inferred from the profile settings.
- **View-state abuse.** Fixtures engineered to bloat state (max-width
  records, deep wrapper graphs, the iteration ceiling approached) must
  fail inside the page's budget - a graceful message or hard design
  bound - not at the platform's 170 KB exception in production.
- **Open-redirect probes.** Every parameter the page accepts that smells
  like a destination (`retURL`, `returnTo`, `next`) is given external
  and protocol-relative targets; the page must ignore or reject them
  (§20).

Adversarial fixtures are data files in the test tree, reviewed like
code: a payload removed because it was "unrealistic" is a payload an
attacker gets to keep.

---

## 30. Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| SOQL or DML inside a getter | Compute once in the constructor/action into a bounded property (§26). |
| `{!$Request.q}` dropped into raw HTML | `apex:outputText`, or `HTMLENCODE` matched to the context (§18.2). |
| `escape="false"` on a record field "to show the formatting" | A documented rich-text sanitizer policy, or plain escaped text (§18.3). |
| Building a script string in the controller | Static-resource script + remoting data (§18.4, §37). |
| Page `action="{!init}"` that updates or deletes | User-triggered POST action; two-step confirmation for destructive work (§18.5). |
| Whole query results kept in non-transient properties | `transient` results re-derived from durable keys (§11). |
| Several `apex:form` elements composed onto one page | One form, `apex:actionRegion` scoping (§5, main guide §4). |
| `apex:inputText` hand-bound to an sObject field | `apex:inputField` and its FLS-aware rendering (§10). |
| Hardcoded `/apex/Page?id=001...` links | `URLFOR($Page...)` / `URLFOR($Action...)` (§18.8). |
| `document.getElementById('saveBtn')` | `{!$Component.form.block.saveBtn}` (§26). |
| Business rules encoded in `rendered` conditions | Decisions in the controller; markup renders outcomes (main guide §4). |
| Library loaded from a public CDN | Versioned static resource with recorded provenance (main guide §3). |
| Commenting out markup with `<!-- -->` | Visualforce comments `<%-- --%>` (§24). |
| Rendering "the first record" when `id` is missing | The defined error render (main guide §4). |
| Logic in an email template that belongs in a class | Thin template over a tested controller (Apex guide). |

