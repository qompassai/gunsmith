# Tiger Style Visualforce — Security in Full

Detail for `TIGER_STYLE_VISUALFORCE.md` §18–§20 and §26. Open when a page emits merge fields outside `apex:` components, uses `escape="false"`, acts on load, renders hand-queried fields, is guest-reachable, builds URLs/redirects, handles uploads, or you need the Visualforce trap list. The main guide's §18 rules bind whether or not this file is open; this file carries the full reasoning and examples.

## 18. Security

This is the dominant section of this guide, because Visualforce's classic
failure class is not logic - it is output. A page takes values from
records, parameters, and users, and writes them into a browser document.
Whether each value is encoded for the context it lands in decides whether
the page is an application or an injection delivery mechanism.

### 18.1 The escaping model

Know precisely where the platform protects you and where it does not:

- Values rendered **through `apex:` components** (`apex:outputText`,
  `apex:outputField`, `apex:inputField`, and the rest) are escaped for
  HTML by default: markup-significant characters are converted to their
  literal form. This is the safe default - stay inside it.
- Merge fields written **directly into raw HTML** - in text nodes, in
  attribute values, in `<script>` or `<style>` bodies, in hand-built tags -
  are emitted **unescaped**, byte for byte. `{!$Request.title}` dropped
  into a `<title>` element is the Secure Coding Guide's canonical XSS
  example [V1]: a crafted parameter value closes the tag and injects
  script into a page served from your domain, to your users.
- The PMD rule **VfUnescapeEl** (shipped in Salesforce Code Analyzer's PMD
  engine) exists to hunt exactly this: expression-language occurrences
  printing unescaped values. A clean scan is a review requirement (§29),
  and a finding is never "just a warning" - it is this section, flagged
  by a machine.

### 18.2 Encode for the context

When a value must leave the component model - into raw HTML, an
attribute, a script, a URL - encode it with the function written for that
sink. The four server-side encoding functions (Secure Coding Guide [V1]):

| Function | Context | Use for |
| --- | --- | --- |
| `HTMLENCODE` | HTML content and attribute values | Record text, parameters, any user-influenced string rendered as markup text. |
| `JSENCODE` | Inside a JavaScript quoted string | Values interpolated into script string literals. |
| `JSINHTMLENCODE` | JavaScript string that will be used inside HTML | The composed case: JS-encoding applied over HTML-encoding, for strings that live in script but are destined for the DOM as markup. |
| `URLENCODE` | URL parameter values (RFC 3986) | Values placed into query strings and link targets you construct. |

Rules that follow from the table:

- **The context decides the function; habit does not.** `HTMLENCODE` on a
  value inside a `<script>` string does not stop a quote-breakout;
  `JSENCODE` on a value rendered as HTML text leaves markup live. When a
  value crosses contexts (a URL inside a script string inside HTML), it
  is encoded for each layer, in the order the browser will decode them.
- **Request data is the least trusted data on the page.** `{!$Request.*}`
  and `{!$CurrentPage.parameters.*}` are attacker-controlled on any page
  an attacker can link to - which is every page. They are encoded for
  their context without exception, including "internal" pages: a link in
  an email makes your internal page the payload's host.
- **Record data is stored attacker data.** A field one user saves is
  rendered to other users later. Stored XSS through a Name or a notes
  field is the same vulnerability with a time delay, and the encoding
  duty is identical. "Our users wouldn't do that" is not a control; on
  guest-reachable pages (§18.7) the saving user may be anonymous.
- **Numbers and ids are not exempt by type.** A value is safe in a script
  or URL context because it was validated to a shape (an id pattern, a
  parsed number - Apex guide), not because the developer believes the
  field "only ever contains numbers".

### 18.3 `escape="false"`

Setting `escape="false"` on an output component disables the platform's
escaping for that value. Its legitimate uses are narrow: rendering a
compile-time constant, or rendering rich text that a documented sanitizer
policy owns (and then the policy, not the attribute, is what gets
reviewed). Every other use converts §18.1's safe default into §18.1's
canonical vulnerability with one attribute. Rules:

- MUST NOT appear on any value influenced by a record field, a page
  parameter, a user, or another system. No exceptions for "admin-only"
  pages - admins are the highest-value XSS targets on the platform.
- Every surviving occurrence carries a Visualforce comment (`<%-- --%>`,
  §24) naming the value's provenance and why it cannot contain markup.
- A reviewer counts them. A page with more than zero needs the
  conversation; a codebase that greps clean is the goal.

### 18.4 JavaScript injection through construction

The script-context failure is usually built, not written: a controller or
page concatenates values into an inline script -
`var name = '{!accountName}';` - and a value containing a quote and a
semicolon walks out of the string. Discipline:

- Prefer not to interpolate merge fields into script at all. Pass data to
  scripts through JavaScript Remoting results (§21) or through DOM data
  the script reads from escaped components. The script lives in a static
  resource (§37); the data arrives as data.
- Where interpolation is unavoidable, the value goes through `JSENCODE`
  (or `JSINHTMLENCODE` per §18.2) and is placed inside a quoted string -
  never in code position, never as an identifier, never concatenated with
  `+` into a larger script fragment in the controller. Controller-built
  script strings are unreviewable by construction; generating JavaScript
  in Apex to avoid encoding discipline trades a known problem for an
  unbounded one.
- Event-handler attributes (`onclick="{!...}"` and friends) are script
  contexts wearing attribute clothing: same encoding, same suspicion.

### 18.5 CSRF: no state change on GET

The platform's anti-CSRF token protects the standard flow: pages carry a
token that is validated when form postbacks execute actions, so a forged
cross-site POST fails. The bypass is self-inflicted and specific:
**code that runs on page load runs before any user intent exists**, and
the platform cannot distinguish your `action="{!init}"` from an
attacker's `<img src>` that loads the same URL in a victim's browser.
The Secure Coding Guide's example is a page whose load action deletes the
record named by a parameter [V1]. Positions:

- Constructors, controller initializers, and the page `action` attribute
  MUST NOT perform DML or any state change. Neither may getters (main guide §4).
  The PMD rule **VfCsrf** flags `apex:page` tags performing an action on
  load; treat a finding as a defect, not a style note.
- Mutations are triggered only by explicit user action inside an
  `apex:form` postback (command button/link), where the token applies.
  A destructive action additionally gets a confirmation step: a GET
  renders the confirmation screen and changes nothing; the POST from
  that screen performs the action. The two-step shape is the fix the
  Secure Coding Guide itself demonstrates [V1].
- If a page genuinely must change state on load - the rare integration
  callback shape - enable the page's **Require CSRF protection on GET
  requests** setting (it lives with the page's settings/metadata, §3),
  and record why in the page's header comment. "Genuinely must" is
  reviewed like `escape="false"`: counted, justified, rare.
- Do not hand-roll replacement tokens or "referer checks" in controllers;
  the platform mechanism, used as designed, is the control.

### 18.6 Sharing, FLS, and the page's authority

The controller's authority decisions - `with sharing` on every page
controller and extension, CRUD checks before DML, FLS checks before
hand-rendered field output - are specified in the Apex guide's security
section and are prerequisites for this guide, not options within it. The
page-side duties that remain:

- Fields rendered through `apex:inputField`/`apex:outputField` inherit
  the platform's FLS rendering (§10): use the components and this duty is
  discharged. Fields rendered through raw merge fields, `apex:outputText`
  on queried values, or remoting responses are **your** enforcement:
  the controller checks field accessibility before the value reaches the
  page, every time, including fields added to a query "temporarily".
- A page enabled for profiles whose users lack access to the underlying
  object must still behave: render the defined no-access state (main guide §4), not
  a page of empty components over silently denied data.
- Navigation is not authorization. Hiding a link with `rendered` is
  presentation; the target page enforces its own access (§4). Assume
  every URL is typed directly by someone who should not be there.

### 18.7 Guest users: Sites and Experience pages

A page reachable without authentication - a Salesforce Sites page, an
Experience Cloud page open to the site's guest user - executes for the
most hostile audience on the platform: anonymous, unauthenticated,
unrate-limited by any relationship with you. This is the sharp edge, and
it gets its own positions:

- The guest user is a real profile with real grants that **you** chose.
  Every object permission, field permission, Apex class access, and
  Visualforce page access on that profile is a deliberate publication
  decision. The platform's guest-user security posture has tightened
  over releases (private-by-default sharing for guest-owned access
  patterns); verify the current defaults for your org in the Sites /
  Experience Cloud documentation rather than assuming the posture you
  remember - and grant nothing "to make it work" that you cannot defend
  field by field.
- Guest pages render only data the public may see. A guest page that
  queries broadly and filters in the controller has already lost: the
  query itself is the exposure (error messages, timing, remoting
  responses). Queries on guest pages are narrow, parameterized, and
  return only publishable fields (§18.6 applies with no slack).
- Guest input is hostile input: form submissions from guest pages are
  validated as if from an attacker (because they may be), bounded (§5),
  and never trusted to carry authority - a guest-submitted record id is
  a claim to be checked, not a key to be used.
- Test as the guest user (§28). "It works when I open it" tests the
  admin's view of a public page, which is a different page.

### 18.8 URLs, redirects, and element identity

- Build every URL with `URLFOR`: `URLFOR($Action.Object.View, recordId)`
  for record actions, `URLFOR($Page.target, parameters)` for page
  navigation, `URLFOR($Resource.name, path)` for static resource members.
  `URLFOR` produces the correct URL in Classic, Lightning, and Sites
  contexts; a hand-built `/apex/...` or instance URL silently breaks -
  or worse, keeps working - across those contexts while pointing at the
  wrong surface. It also keeps session and context parameters correct
  by construction.
- A redirect target taken from a parameter (`retURL` and friends) is an
  open-redirect vulnerability until validated: the target must resolve
  to an allow-listed internal destination, or the parameter is ignored
  (§20).
- Referencing rendered elements from script goes through
  `{!$Component.the.path.to.the.element}` - the full component path from
  the page root - which returns the platform-generated id. Hardcoded or
  partially-qualified ids break when the component tree changes, and a
  script that "finds" the wrong element in a page full of user data is a
  correctness bug with security manners.

---

## 19. Filesystem Safety

Visualforce has no filesystem; it has the two surfaces that play the
role: static resources (the page's shipped assets) and file uploads
(the user's bytes entering the org).

**Static resources.** JavaScript, CSS, images, and bundled libraries ship
as static resources, referenced via `$Resource`/`URLFOR($Resource...)`,
never via hardcoded `/resource/<timestamp>/` URLs (the timestamp changes
on re-upload; the broken page is discovered by users). Bundle related
assets as a single zipped static resource and address members through
`URLFOR($Resource.bundle, 'js/app.js')` - fewer round trips, one versioned
artifact, one thing to review. A static resource is a version: when the
library changes, the resource name or version note changes with it, so
cached copies in browsers and the CDN cannot silently serve yesterday's
script against today's page (main guide §3).

**Uploads.** `apex:inputFile` accepts up to 10 MB per file (§5); the
controller validates size, filename, and content type **before** the
content is stored or processed, treats the declared content type as a
claim rather than a fact, and stores uploads in the object designed for
them (ContentVersion/Attachment per the Apex guide's data rules). An
uploaded file that will later be rendered, downloaded, or emailed
inherits §18: its name is user data in every list that displays it, and
its content is untrusted in every context that interprets it.

---

## 20. Processes and Shells

The page's analogue of process execution is navigation: every link,
redirect, and outbound call the page causes is a decision about where the
user and their session go next.

- Redirect targets are computed or allow-listed, never echoed from
  parameters (§18.8). The classic Visualforce open redirect - a login or
  record page honoring an arbitrary `retURL` - hands your domain's trust
  to a phishing site; the fix is validation at the action that consumes
  the parameter, in the controller, every time.
- Links to external systems are data, not markup: the destination comes
  from a reviewed configuration or a validated field, is emitted through
  `URLFOR`/encoded output (§18.2), and is recognizable as external in the
  UI. A field an attacker can edit becoming a link a victim clicks is
  stored XSS's quieter sibling.
- Callouts and integrations belong to the controller and the Apex guide's
  rules (named credentials, no hardcoded endpoints or secrets). The
  page's duty is only this: it never assembles an endpoint, a credential,
  or a signed URL in markup, and it never receives one as a merge field
  to "just print".

---

## 26. Language-Specific Engineering

Traps that belong to Visualforce alone, collected in one place:

- **The getter trap.** Business logic - worst of all SOQL - inside a
  getter. It runs an unbounded number of times per render (main guide §4), so a
  query in a getter is a query loop wearing a property's clothes, and
  DML in a getter runs on GET (§18.5). This is the language's signature
  defect; §30 lists it first for a reason. Compute once, in the
  constructor or action, into a bounded property; getters return it.
- **`$Component` paths are absolute.** A script that names
  `{!$Component.saveButton}` when the button lives inside a form, a
  page block, and a component resolves nothing. The path walks the full
  naming-container chain from the page root, and it changes when the
  tree changes - which is the point: the lookup fails loudly instead of
  silently selecting a same-named element elsewhere.
- **Merge fields evaluate almost everywhere** - in attributes, in raw
  HTML, in HTML comments (§24), in script and style bodies - and each
  location is an output context with its own encoding duty (§18.2). The
  corollary trap: assuming a context is "not really output" (a hidden
  field, a data attribute, a JSON blob in a script tag) and skipping the
  encoding. The browser does not share the assumption.
- **View state exists only where a form does**, and each form carries
  its own copy (§5, §11). Pages built from several small forms - a
  common composition accident - multiply state and split the postback
  contract. One form, scoped regions (main guide §4).
- **Rerender targets are ids, and ids are namespaced.** A `reRender`
  that names a bare id the developer saw in the browser's inspector is
  naming a generated id that includes the naming-container path; target
  the component's declared id within its container, and expect to verify
  in the org (§2) rather than reason from the markup alone.
- **`transient` changes remoting and serialization behavior, not just
  size:** a transient property is absent after a postback restore, so
  code that assumes it survives (a "cached" query result consulted by an
  action) reads null and must re-derive it. That is the design working;
  write the re-derivation instead of removing the keyword.
- **Standard controller conveniences are real contracts.** The standard
  controller's save/cancel and the StandardSetController's pagination
  carry platform-maintained semantics (including FLS-aware rendering of
  bound fields, §10). Reimplementing them in a custom controller to
  "keep control" re-opens every question they answer - permitted, with
  the Apex guide's enforcement duties accepted knowingly.
- **Email templates are pages with worse tooling.** A Visualforce email
  template renders in mail clients, with `renderAs`-adjacent constraints
  and merge fields whose encoding contexts are the recipient's inbox.
  Related-object merge fields, the 1 MB template ceiling (§5), and
  plain-text alternatives are designed, not discovered after sending.

