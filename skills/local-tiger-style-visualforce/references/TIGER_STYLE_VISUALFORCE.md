<!-- TIGER_STYLE_VISUALFORCE.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Visualforce

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0 · **Target:** Visualforce pages, components, and email templates in an SFDX project, run by the org at each page's pinned API version · **Line width:** 100 columns · **Controller function threshold:** 70 lines (Apex guide) · **Emphasis:** org-side rendering only (no local runtime); Lightning coexistence and guest Sites/Experience pages are first-class.

Siblings: Apex (`tiger-style-apex`) owns controller contracts/sharing/CRUD-FLS/errors/tests, SOQL (`tiger-style-soql`) query shape/selectivity/bulk, TypeScript (`tiger-style-typescript`) LWC. This guide owns page contract, view-state budget, composition, and output encoding, stating page-side consequences of sibling rules. Detail files (end) carry full reasoning; rules here bind regardless.

## 1. Contract

An independent adaptation of TigerBeetle's Tiger Style and the supplied Tiger Style for Lua v1.0; not an official TigerBeetle standard. Hierarchy: (1) correctness, invariants, bounds, authority; (2) predictable resources; (3) readability and maintainability. **MUST** = safety requirement; **SHOULD** = default changeable with a documented reason. The 70-line/100-column targets are review aids — never damage formatter output for a metric.

A page contracts with the running user (sharing/FLS), controller, browser (parses output in context), and platform (hard limits), revealing inputs, audience, budget, failure rendering, and postconditions without reconstruction. Per action: **input → validation → bounded computation → validated change → commit → cleanup**; failure leaves records unchanged (validate before DML), or the exception is stated.

## 2. Runtime and Authority

Declare per page and project: pinned API version (behavior/components/some escaping are versioned; raising it is a tested change), enabled audiences (profiles, permission sets, guest user), and contexts — Classic, Lightning, Experience Cloud, `renderAs="pdf"`, email are different renderers (§39 detail).

No local runtime, tests, or limit enforcement exist: verify in a scratch org, sandbox, or Trailhead Playground via the `sf` loop (§27). A local "run" is a markup preview, not evidence.

Controllers run in system mode by default: object permissions, FLS, and sharing are **not** auto-enforced for hand-queried, hand-rendered data. The platform enforces FLS through `apex:inputField` and the standard controller (§10), sharing only under `with sharing`. Raw merge fields take on all three duties (§18.6).

## 3. Layout, Naming, Dependencies

`pages/`, `components/`, `classes/`, `staticresources/`; each `-meta.xml` is part of the artifact (API version, page settings incl. CSRF-on-GET) and is reviewed with the markup. Generated artifacts, org exports, and scratch credentials stay out of version control.

Top-to-bottom: `apex:page` deliberate attributes (controller/`standardController`, `extensions`, `showHeader`/`sidebar`, `docType`; no side effects in attributes); single `apex:form` if posting back; components (§12), `apex:pageMessages` where failures are seen; static includes per §16. Form-less is often preferable — read-only pages don't pay for state they never mutate.

Names are public interface: `PascalCase` business nouns (`InvoiceReview`) — page names are URLs; renaming breaks bookmarks/buttons/integrations. Page/controller share a stem (`InvoiceReviewController`). Component `id`s stable/meaningful (`invoiceForm`) — they segment `$Component`/`reRender` paths. Resources content-named/versioned (`billing_ui_v3`); parameters meaning-named, header-documented.

Dependencies pinned/reviewed: third-party JS/CSS **inside** static resources at recorded version/source/license, never CDN hot-linked. Upgrades = reviewed diff, retest, version bump ("same URL, new bytes" is the prevented failure). Managed packages: publisher cadence + regression planned together.

## 4. Preconditions, Lifecycle, Errors, Absence

Validate parameters before use (presence/type/existence); invalid = defined error render, never half-built over a null dereference. **Markup never assumes a getter succeeded** — failable values have fallbacks. State action postconditions (saved + confirmation; failed: unchanged, field errors); unstateable = undesigned. Data-protecting checks (ownership, edit rights, CSRF) MUST run server-side in the action, not only `rendered` — hidden button ≠ check.

Lifecycle: GET = constructor → page `action` (read-only prep) → getters at render; postback = restore state → setters/bindings → action → render/`reRender`, getters again. **Getter count is not yours**: pure cheap reads of computed state. **Branch in controller, render in markup** (`rendered` = presentation; business rules there are untestable). `apex:actionRegion` scopes postback inputs/work.

Failures render, never leak: `pageMessages`/`addMessage` + field errors, fixable facts only (no exceptions/stack/foreign ids — guest "users" may inventory schema). Invalid parameter, missing, and not-visible records render **identically** (existence is disclosure). DML failures: caught, rolled back, translated; raw platform errors for expected failures = unfinished. Failed components render local errors in `reRender` regions where design allows.

Three "nothings" differ — parameter **not supplied**, supplied **empty** (`?id=`), field **null**; test separately. Missing required parameter = error, never a default/"first" record. Checkbox/empty-text/cleared-date submit differently; `inputField` keeps conversion semantics. `rendered` flags: booleans with defaults. Selects carry explicit "none" when absence is valid.

## 5. Bounds

Platform ceilings (Limits Quick Reference, reviewed 2026-10-14; full table in detail): **view state 170 KB; response <15 MB; 50,000 rows/request (1,000,000 read-only); 1,000 iterated items/component (10,000 read-only); remoting 4 MB request / 15 MB response, timeout 30 s default, 120 s max; upload 10 MB; header 8,192 bytes; StandardSetController 10,000 records; PDF 60 MB, its images ≤30 MB; email template 1 MB.**

Ceilings aren't budgets: derive view-state number from data, header it (§24), investigate at half. Page at UI scale (tens of rows); near-megabyte HTML = design error; remoting sends ids, returns rendered fields, explicit timeout; validate uploads first; no cookie/header state; StandardSetController over hand-rolled pagination. Polling/retries: interval, max duration, stop condition.

## 9–10. Numbers, Collections, Binding

Units in names (`pageSizeRecords`); markup counts bounded by pagination, not query size. Currency/dates/numbers via locale components (`outputField`, `param` formats), not controller concatenation (locale/escaping duties). Heap/CPU/rows are Apex/SOQL governors; markup spends them.

Iterated lists bounded by 1,000 and human scale: paginate, one page. Bind `apex:inputField`/`outputField` — right editor/format, FLS honored; bypass owes §18.6. Wrappers lean (non-transient = view state). Field sets/dynamic bindings: bounded reviewable shapes (admin edits change exposure; FLS applies). Required/help/picklists from metadata via binding — no drift from object contract.

## 11. State and Mutation

With `apex:form`, non-transient non-static properties serialize (encrypted, tamper-checked) and round-trip every postback — not cache/session/"just in case"; over 170 KB fails. Per-form copy: one form, scoped regions.

Prefer: **(1) no state**; **(2) reconstructable** (keep key, re-derive); **(3) `transient`** single-request data — **derived transient by default, non-transient needs a reason**; **(4) durable** small/bounded/budget-listed (step, selected ids, form values). Statics per-request. Transient absent after restore: re-derive in actions, don't drop the keyword.

Mutate only in actions, after validation; render the committed result or the failure, never an optimistic fiction. Redirect after mutation (post/redirect/get) so refresh re-reads. Secrets the user types (credentials, tokens, one-time codes) are `transient` and re-rendered empty — encrypted round-trip to the browser is still the wrong place.

## 12–14. Components, Scope, Lifetime

Components are functions: `apex:attribute`s = named/typed/required-or-defaulted parameters, contract covering empty/null/no-permission. One job: cards don't query — components receive data, controller owns access (own-controller widgets obey this whole guide). Compose chrome (`composition`/`define`/`insert`) and repeated structures; copies keep bugs. Attributes are validated like any input; URL/style/raw-HTML attributes inherit §18 encoding. Shallow countable tree (count = state + render cost). Actions: intent-named (`saveDraft`), bound properties only, return `PageReference`/nothing.

Reach small/visible: page→controller/extensions, component→attributes/own controller; cross only via attributes, not statics/session/conventions. Namespaced ids → `$Component` lookup. Extensions divide by concern, no hidden collaboration. Scope ends at request; longer-lived data in records/settings/metadata/session.

Request = lifetime unit. Started work finishes, hands to async Apex, or doesn't start. Uploads processed/stored/rejected in-request, `transient`, bounded, never in view state. Near-15 MB response = resource failure; paginate or PDF/batch.

## 15–17. Memory, Performance, Determinism

Non-transient state is serialized/encrypted/transmitted/DOM-stored/posted back — paid ≥4× per interaction. Wide records, kept lists, record-carrying wrappers hit the ceiling. One iteration component over hand-unrolling; `repeat` over controller markup. Footer/View State tab measures; budget estimates.

Measure in-org, representative volumes, slowest legitimate profile. Levers: **(1) view-state size**; **(2) postback scope** (`reRender`/`actionRegion`); **(3) remoting reads vs postback writes**; **(4) lazy assembly**; **(5) read-only mode** (1M/10k, strict no-DML — headroom, not rendering license; confirm enablement in VF Developer Guide, record per page); **(6) static-resource caching**. Fix budget before trivia.

Same inputs, same page: explicit `ORDER BY`/component order; time taken once in controller; inconsistent getters guarantee inconsistency; navigation deterministic on validated state.

## 18. Security

The dominant section: Visualforce's classic failure is output — each value encoded, or not, for the context it lands in. Full text: `security-full.md`.

**18.1 Escaping.** `apex:` components HTML-escape by default; stay inside. Merge fields in raw HTML (text/attributes/`<script>`/`<style>`/hand tags) emit **unescaped** — `{!$Request.title}` in `<title>` is the canonical XSS. PMD **VfUnescapeEl** hunts it; clean scan required, findings aren't warnings.

**18.2 Encode per context.** `HTMLENCODE` HTML/attributes; `JSENCODE` JS quoted strings; `JSINHTMLENCODE` JS strings destined for HTML; `URLENCODE` URL parameters. Wrong-context encoding fails (HTMLENCODE won't stop script quote-breakout; JSENCODE leaves HTML markup live); cross-context encodes per layer in decode order. `$Request`/`$CurrentPage.parameters` are attacker-controlled everywhere, internal included. Record data = stored attacker data. Ids/numbers safe only by validated shape.

**18.3 `escape="false"`** only constants or sanitizer-policy rich text (policy reviewed). Never record/parameter/user/system values — no admin exception. Survivors carry provenance comments; reviewers count; grep-clean is the goal.

**18.4 Script.** No merge interpolation into script: data via remoting/DOM-from-escaped-components, script as static resource. Unavoidable: JSENCODE-family in quoted string, never code position/identifier/controller concatenation. Event handlers are script contexts.

**18.5 No state change on GET.** Load code precedes user intent, indistinguishable from an attacker's `<img src>` GET: constructors/initializers/page `action`/getters MUST NOT DML/change state (PMD **VfCsrf**). Mutations only from user POST in `apex:form`; destructive = two-step (GET confirms, POST acts). Genuine load-change: **Require CSRF protection on GET requests** + header justification. No hand-rolled tokens.

**18.6 Sharing/FLS.** `with sharing` everywhere, CRUD before DML, FLS before hand-rendered output (Apex guide). Bound fields discharge FLS; raw merges/`outputText`/remoting are yours — check accessibility every time. No-access profiles get the defined render. Navigation ≠ authorization; assume direct URLs.

**18.7 Guest pages.** Anonymous = hostile. Guest grants (object/field/class/page) are publication decisions; verify current private-by-default posture, grant nothing indefensible. Public data only — broad query + filter already lost (errors/timing/remoting); narrow parameterized queries. Guest input hostile, ids are claims. Test as guest; admin view differs.

**18.8 URLs/identity.** `URLFOR` everything (`$Action`/`$Page`/`$Resource`) — correct across surfaces; hand-built `/apex/...` breaks/mislands. Parameter redirects (`retURL`) allow-listed internal or ignored. Full `{!$Component.path}` lookup only.

## 19–21. Files, Navigation, Async, JavaScript

Static resources via `$Resource`/`URLFOR`, never `/resource/<timestamp>/`; one zipped bundle by member path; library change bumps version against stale caches. Uploads ≤10 MB: validate size/name/type first (declared type is a claim), store ContentVersion/Attachment, §18 on later rendering.

Redirects computed/allow-listed, never echoed (`retURL` = phishing trust); validate in consuming action. External links from reviewed config/validated fields, encoded, visibly external. Callouts controller-side (named credentials); markup never assembles/prints endpoints or secrets.

Remoting/AJAX: `buffer`/`escape`/`timeout` per call; escaping on unless strictly data (ends at `innerHTML`). Error paths reach truthful states, never eternal spinners; unknown success = failed until re-read. Polling bounded. Interleavings assumed: version expectations on mutations, re-render committed state after conflict.

JS homes: static resource; remoting/AJAX; small glue (JSENCODE literals, `$Component`). Never controller-assembled/record-interpolated script. `includeScript` head-loading; deferral deliberate/tested. Essentials work scriptless. Patched library = new version.

## 23–24. Formatting and Comments

No VF formatter wired here (diver checked 2026-10-15): `.page` LSP-only, `.component` maps to `html`/HTML route, no VF Prettier plugin. **Hand-format**: tree-mirroring indent, 100 cols, consistent attribute order, reindents separate from changes. Wire a real one → record tool/version/date.

`<%-- --%>` stripped server-side; `<!-- -->` ships and its merge fields still evaluate. VF comments always. Header: contract, budget/contributors, exceptions with reason/review date.

## 26. Traps

- **Getter trap:** SOQL/DML in a getter runs unbounded times per render (DML on GET) — the signature defect. Compute in constructor/action; getters return it.
- **`$Component`/`reRender` ids** are full naming-container paths, not inspector-generated ids; verify in-org.
- **Merge fields evaluate almost everywhere** — attributes, raw HTML, HTML comments, script/style, hidden fields, data attributes, JSON blobs — each an encoding context.
- **View state exists only with a form**, per form; many small forms multiply state and split postbacks.
- **Standard/StandardSet controllers are contracts** (FLS-aware rendering, pagination); reimplementing re-opens their questions, duties accepted knowingly.
- **Email templates:** mail-client rendering, related-object merges, 1 MB ceiling, plain-text alternative — designed, not discovered.

## 27–28. Tooling and Testing

Pinned `sf` + Code Analyzer from SFDX root (diver `visualforce_ls`). Edit → scan (`sf code-analyzer run -w force-app --rule-selector "pmd:Recommended"`; warm-up slowness normal, selectors via `sf code-analyzer rules`), no VfUnescapeEl/VfCsrf on touched pages → deploy scratch/sandbox, Apex tests, verify incl. guest → promote green artifact only. Save-to-production editing is an incident.

Half validation, half adversarial. Validation: defined states, budget measured at scale fixtures, pagination boundaries, PDF artifact checked as file. Adversarial: XSS payload sweeps per context (survival blocks release), bare-GET probes, guest probes (URLs/tampered ids/widened queries), view-state abuse inside budget, redirect probes. Fixtures reviewed — dropped "unrealistic" payloads are attacker's.

## 29. Review Checklist

- [ ] Contract declared: audience, parameters, record scope, API version (§1, §24).
- [ ] Every merge field's context identified, encoding matches; `$Request`/parameters never unencoded (§18.1–18.2).
- [ ] `escape="false"` zero or provenance-justified (§18.3); no script concatenation (§18.4).
- [ ] No DML/state change in constructors, load actions, getters; POST-only mutations, destructive two-step (§18.5).
- [ ] `with sharing`; CRUD/FLS per Apex guide; hand-rendered fields accessibility-checked (§18.6).
- [ ] Guest pages: minimal grants, narrow queries, guest-test evidence (§18.7, §28).
- [ ] `URLFOR` URLs; allow-listed redirects; full `$Component` paths (§18.8).
- [ ] Budget written/measured; derived data `transient`; one form; iteration paginated ≤1,000 (§5, §11).
- [ ] Getters free of SOQL/DML/mutation/expense (§4, §26); fields bound via `inputField`/`outputField` (§10).
- [ ] Versioned static resources; no CDN, no `/resource/<timestamp>` (§19); remoting configured, bounded, error-handled (§21).
- [ ] Analyzer clean, Apex tests green, adversarial sweep run (§27–28); exceptions owned, reasoned, evidenced, review-dated (§24).

**Final rule:** a reviewer identifies audience, limits, budget, output contexts, and failure behavior without reverse-engineering — and an attacker finds every merge field already encoded for its context.

## Detail Files

- `security-full.md` (same directory) — §18–§20, §26 in full. Open for output encoding, `escape="false"`, load-time actions, hand-rendered fields, guest exposure, URLs/redirects, uploads, traps.
- `state-performance-limits.md` — §5 ceiling table, §15–§16, §38 budget arithmetic. Open when sizing view state or choosing postback/remoting/read-only.
- `testing-tooling-formatting.md` — §23 estate formatting, §27 `sf` loop, §28 test lists, §30 anti-patterns. Open when setting up tooling/tests or reviewing.
- `reference-and-surfaces.md` — §31 reference page/controller, §32–§37 media/HTML/CSS/SVG/video/JS, §39 renderers, §40 layout, §41 sources. Open when adapting the example or targeting PDF/email/Lightning.
