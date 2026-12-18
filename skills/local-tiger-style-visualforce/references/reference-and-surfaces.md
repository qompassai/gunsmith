# Tiger Style Visualforce — Reference Page, Media Surfaces, and Sources

Detail for `TIGER_STYLE_VISUALFORCE.md` §31–§37 and §39–§41. Open when adapting the reference page/controller pair, styling or scripting a page, targeting PDF/email/Lightning renderers, laying out the SFDX tree, or checking a source. The reference pair is a teaching sketch, not deployed code: validate in a scratch org before adapting.

## 31. Reference Page and Controller

A deliberately small teaching pair: a paginated, read-only page over
one object. It demonstrates the header contract (§24), the single form
(§5), transient results (§11), component-escaped output (§18.1), a
remoting read with an explicit configuration (§21), and state computed
in the constructor and actions, never in a getter (§26). The controller
sketch shows page-side shape only - its full contract, sharing, and
tests belong to the Apex guide. Validate in a scratch org before
adapting; this reference is not deployed code.

```xml
<%--
  Page: ReadingList
  Audience: authenticated internal users (Cases read via sharing).
  Parameters: none. Record scope: Cases owned by or shared to the user.
  View state budget: 24 KB (page number only;
  the rendered rows are transient and re-queried per request).
--%>
<apex:page controller="ReadingListController" docType="html-5.0">
  <apex:form id="listForm">
    <apex:pageMessages id="msgs"/>

    <apex:pageBlock title="Open cases">
      <apex:pageBlockTable id="rows" value="{!pageRows}" var="row">
        <apex:column headerValue="Subject">
          <%-- Rendered through a component: escaped by default (§18.1). --%>
          <apex:outputText value="{!row.Subject}"/>
        </apex:column>
        <apex:column headerValue="Status">
          <apex:outputField value="{!row.Status}"/>
        </apex:column>
      </apex:pageBlockTable>

      <apex:commandButton id="prevBtn" value="Previous"
                          action="{!previousPage}" reRender="listForm"/>
      <apex:commandButton id="nextBtn" value="Next"
                          action="{!nextPage}" reRender="listForm"/>
    </apex:pageBlock>
  </apex:form>

  <script>
    // Small glue only; application script ships as a static resource (§37).
    function refreshCount() {
      Visualforce.remoting.Manager.invokeAction(
        '{!$RemoteAction.ReadingListController.openCount}',
        function(result, event) {
          if (event.status) {
            document.getElementById(
              '{!$Component.listForm.msgs}').textContent =
              'Open cases: ' + result;
          }
        },
        { buffer: true, escape: true, timeout: 15000 }
      );
    }
  </script>
</apex:page>
```

```apex
// Sketch only: full contracts, CRUD/FLS checks, and tests per the
// Tiger Style Apex guide. Note what is durable (one small value) and
// what is transient (the data being rendered).
public with sharing class ReadingListController {
    private static final Integer PAGE_SIZE_RECORDS = 25;

    // Durable view state: deliberately tiny (§11).
    public Integer pageNumber { get; private set; }
    // Transient: re-derived per request, never serialized (§11, §26).
    private transient List<Case> queriedRows;

    public ReadingListController() {
        pageNumber = 0;
        queriedRows = queryPage();
    }

    // A getter that only exposes computed state: no SOQL here (§26).
    // After a postback restore queriedRows is null (transient), so each
    // action re-derives it via queryPage() before render.
    public List<Case> getPageRows() {
        return queriedRows;
    }
    // queryPage(), nextPage(), previousPage(): bounded OFFSET/LIMIT
    // reads, page-number updates, and queriedRows re-derivation only -
    // no DML on any path (§18.5).
}
```

The remote method `openCount` is an `@RemoteAction` returning a single
integer: the remoting lane used at its proper scale (§21) - an id-free,
aggregate read with nothing to leak and nothing to encode by hand.

---

## 32. Images

Images ship as static resources (§19) and are referenced with
`URLFOR($Resource...)`; images in a PDF render count against the PDF
lane's verified budgets (§5: images in a rendered PDF total at most
30 MB, and the pre-render HTML stays under 15 MB). Every content image
carries alternative text via the component's accessibility attributes -
an image whose meaning vanishes for a screen-reader user is a rendering
defect. Images supplied by users or records are data (§19): their URLs
and file names are encoded for context (§18.2) before they appear in an
`src` attribute, and a record field containing an arbitrary external URL
is a link decision governed by §20, not a convenience.

---

## 33. HTML

Raw HTML in a page is a deliberate descent from the component model, and
it changes the safety posture: inside raw HTML, merge fields are
unescaped (§18.1) and the platform's component-level protections stop
applying. Use raw HTML for static structure (landmarks, headings, layout
containers) whose content is literal, and return to `apex:` components
the moment a value is dynamic. Semantic structure is not optional
decoration: heading order, form labels (bound inputs generate them
correctly, §10), and landmarks are how the page works for assistive
technology in both Classic and Lightning shells (§39). Never assemble
HTML strings in the controller - a controller that returns markup has
moved rendering somewhere with no escaping model at all (§18.4).

---

## 34. CSS

Styling follows the hosting surface. Pages destined for Lightning
Experience use the Salesforce Lightning Design System: include it with
`apex:slds` and build from SLDS-scoped markup rather than importing a
private copy of the framework or fighting the shell's own styles. Rules:

- Scope page styles to the page or component (SLDS scoping, or a
  namespaced class prefix per component). A component that ships a
  global reset or element-level rules restyles every other component on
  every page that includes it - the CSS analogue of shared mutable
  state (§11).
- Styles ship as static resources (§19), versioned with the rest of the
  bundle; inline `<style>` blocks are for the smallest page-specific
  rules only.
- No merge fields in style bodies without §18.2's encoding analysis -
  a value in a CSS context is an output context, and "it is only a
  color" is a claim about validation done in the controller, stated
  there.
- The PDF renderer reads a subset of CSS (§39); print/PDF styling is a
  separate, tested stylesheet concern, not the screen stylesheet hoped
  over.

---

## 35. SVG Diagrams

Inline SVG in a page is markup, with markup's rules: merge fields inside
SVG text or attributes are output contexts (§18.2), and SVG loaded from
an uploaded or external source is active content until sanitized - it
does not inherit trust from being "an image" (§32). Prefer SVG built
from literal markup with encoded dynamic labels, given a `<title>` for
accessibility, sized by the stylesheet (§34). Diagrams that carry
meaning must also exist as prose or data nearby (§33's rule for all
non-text content): a status diagram a screen reader cannot reach is a
status some users do not get.

---

## 36. Video

Video is delivered from static resources or a reviewed media service,
referenced like any other asset (§19), with controls, captions where
the content carries information, and no autoplay. A page does not embed
a media player library from a CDN (main guide §3) to show one clip. In the PDF
lane video does not exist (§39): any information a video carries in a
page that also renders to PDF is duplicated in text or image form.

---

## 37. JavaScript in Pages

JavaScript has exactly three legitimate homes in a Visualforce page, in
descending order of preference:

1. **A versioned static resource** (§19): the application script -
   reviewable, cacheable, testable, and free of merge fields entirely.
   Data reaches it through remoting (§21) and the DOM.
2. **Remoting and the `apex:` AJAX components** for server interaction:
   configured explicitly, error paths handled (§21).
3. **Small inline glue** - a few lines wiring page elements to the
   static-resource code, like §31's example: no logic worth naming, no
   data beyond `JSENCODE`-protected literals and `$Component` lookups.

What is prohibited is the fourth home: logic assembled in the controller
or interpolated from record data into script text (§18.4). Other standing
rules: scripts are placed per §16's loading discipline (the platform's
`apex:includeScript` positions content in the head; deferred loading is
a deliberate, tested choice, not an accident of tag placement); a page
remains usable in its essentials with script disabled or failed, because
the form postback lane (§18.5) never depended on it; and library code is
never edited in place inside the resource bundle - a patched library is
a new version (main guide §3).

---

## 39. Renderer Compatibility

The same markup meets at least four renderers. Design and test against
the ones your page targets; "it looked right in my browser" covers one.

| Surface | What changes | Design consequence |
| --- | --- | --- |
| Salesforce Classic | Standard header/sidebar present unless suppressed | Pages own their content region; chrome is the platform's. |
| Lightning Experience | Page served inside the Lightning shell; SLDS is the visual language | Use `apex:slds` and SLDS markup (§34); do not assume Classic chrome, tab styles, or parent-frame DOM access. |
| Experience Cloud / Sites | Guest or member audience; site branding wraps the page | §18.7 governs; test in the site's own URL and as the guest user. |
| PDF (`renderAs="pdf"`) | The platform's separate PDF renderer: a CSS subset (CSS 2.1-era feature set per the Visualforce Developer Guide's PDF considerations), no JavaScript execution, no AJAX components | Self-contained pages: static resources and absolute URLs for assets, table-based-friendly layout, fonts limited to what the renderer carries. Verify the artifact (§28); confirm current specifics in the Developer Guide's PDF rendering topic for your release. |
| Email clients (templates) | The least capable renderer of all | §26's template rules; plain-text alternative always. |

Lightning Out is the bridge in the other direction: a Lightning
component hosted inside a Visualforce page via the platform's Lightning
Out machinery (`apex:includeLightning` and the `$Lightning` client API).
Use it to retire a page section by section toward LWC (TypeScript
guide) rather than as a permanent collage: every boundary crossing is
an iframe-grade seam with its own loading, sizing, and session
behavior, and §21's async discipline applies to it in full.

---

## 40. Suggested Repository Layout

Visualforce lives inside the SFDX project it ships from (§27). The part
of the tree this guide governs:

```text
force-app/main/default/
  pages/
    ReadingList.page
    ReadingList.page-meta.xml      <- API version + page settings live here
  components/
    CaseRowCard.component
    CaseRowCard.component-meta.xml
  classes/
    ReadingListController.cls      <- contracts per the Apex guide
    ReadingListController.cls-meta.xml
    ReadingListControllerTest.cls
  staticresources/
    billing_ui_v3.resource         <- zipped bundle (js/, css/, img/)
    billing_ui_v3.resource-meta.xml
  lwc/                             <- sibling UI layer (TypeScript guide)
```

Keep generated artifacts, org exports, and scratch-org credentials out
of version control. The `-meta.xml` files are source, not build output:
they are diffed and reviewed with the markup they describe (§3).

---

## 41. Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities, via the Tiger Style Python guide's
adaptation of it. Its language-specific rules are adapted, not mechanically
renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Platform references (reviewed 2026-10-14; use the documentation matching
your org's release and your pages' pinned API version):

- **[V1]** [Salesforce Secure Coding Guide](http://resources.docs.salesforce.com/latest/latest/en-us/sfdc/pdf/secure_coding.pdf) - the canonical XSS worked examples (unescaped `{!$Request.*}`), the four encoding functions and their contexts, and the CSRF treatment (no DML on page load; user-triggered actions; Require CSRF protection on GET requests).
- **[V2]** [Salesforce Developer Limits and Allocations Quick Reference](https://resources.docs.salesforce.com/latest/latest/en-us/sfdc/pdf/salesforce_app_limits_cheatsheet.pdf) - every platform figure in §5: view state 170 KB; response under 15 MB; 50,000 rows per request (1,000,000 read-only); 1,000 iterated items (10,000 read-only); remoting 4 MB request / 15 MB response / 30 s default and 120 s maximum timeout; upload 10 MB; PDF 60 MB with images 30 MB; header 8,192 bytes; StandardSetController 10,000 records.
- **[V3]** [Salesforce Code Analyzer - Architecture](https://developer.salesforce.com/docs/platform/salesforce-code-analyzer/guide/architecture.html) - Code Analyzer's engine model; its PMD engine is what runs the Visualforce security rules.
- **[V4]** PMD project documentation and rulesets - the Visualforce security category (`category/visualforce/security.xml`) defining **VfUnescapeEl** (expression-language values printed unescaped: §18.1) and **VfCsrf** (`apex:page` performing an action on load: §18.5). Rule names and categories verified against PMD's published ruleset references.
- The **Visualforce Developer Guide** (Salesforce developer documentation, current release) is the canonical reference for the component library, the page lifecycle, read-only mode (§16), and the PDF rendering considerations (§39); where this guide states a route rather than a fact, that guide is the route's destination.

The numeric budgets, naming choices, function-size review threshold, and
example page are this guide's policy choices, not claims that the platform
mandates them. Platform ceilings cited in §5 are Salesforce's published
values as reviewed above; org-specific postures (guest-user defaults,
session security settings) are stated as verify-in-your-org routes rather
than figures, deliberately.
