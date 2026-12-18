---
name: local-tiger-style-visualforce
description: >
  Write or review Visualforce in the Owner's Tiger Style: safety-first Visualforce
  standard with explicit page contracts, a budgeted view state, and
  disciplined output encoding. Use when writing, regenerating, refactoring,
  reviewing, or debugging Visualforce pages, components, and email templates -
  especially pages exposed to guest users, PDF output, and pages coexisting
  with Lightning. Toolchain pairing: the Salesforce CLI (sf) for deploy and
  test, Salesforce Code Analyzer (PMD carries the VfUnescapeEl and VfCsrf
  security rules) for static checks, and visualforce_ls in the Owner's diver
  config. Covers context-correct escaping (HTMLENCODE, JSENCODE,
  JSINHTMLENCODE, URLENCODE), the escape="false" hazard, no-DML-on-GET CSRF
  discipline, view-state minimization with transient state, apex:inputField
  field-level-security binding, and half-adversarial test splits. Apex, SOQL,
  and sharing rules live in the sibling Tiger Style Apex and SOQL guides; LWC
  work belongs to the Tiger Style TypeScript guide.
license: Apache-2.0
compatibility: >
  Requires an SFDX project (sfdx-project.json) with the Salesforce CLI (sf) and Salesforce Code Analyzer for scanning, deploying, and running org-side tests; there is no local Visualforce runtime - execution, limits, and tests are all org-side. Editor support via the Owner's diver config (lsp/visualforce_ls, filetype visualforce, embedded CSS/JavaScript enabled) with the server supplied by the Salesforce editor tooling; usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: visualforce
    lsp: visualforce_ls
    formatter: none
    dap: none
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Visualforce

## Purpose

Apply the Owner's Tiger Style standard to Visualforce pages, components, and the
markup half of their controllers. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_VISUALFORCE.md](references/TIGER_STYLE_VISUALFORCE.md);
this file is the operational core. When the two disagree, the full guide wins.
Controller logic, sharing, CRUD/FLS enforcement in Apex, and SOQL shape are
governed by the Tiger Style Apex and SOQL guides; this guide owns the page:
its contract, its state budget, and every byte it emits.

## Workflow

1. Declare the page contract before markup: audience (named users, or the
   site guest user), inputs (page parameters, form fields), the record scope
   the controller may touch, and the page's API version. A page that cannot
   state its audience does not ship.
2. Lay the page out top-to-bottom: `apex:page` with deliberate attributes,
   one `apex:form` when the page posts back, composition from components
   (`apex:component`, `apex:composition`) instead of copied blocks, static
   resources for scripts and styles, merge fields only inside escaping
   components or behind an explicit encoding function.
3. Budget the view state on paper before building: list every non-transient
   controller property, estimate its serialized size, and keep the total
   far under the 170 KB platform ceiling. Derived data is `transient`;
   durable state is ids, page numbers, and step indexes.
4. Bind every sObject field through `apex:inputField` so rendering honors
   field-level security, and trigger every mutation from a user-initiated
   POST action - never from a constructor, a getter, or the page `action`.
5. Review against the checklist below, scan with Code Analyzer, and test
   per the guide's 50/50 split before calling the page done.

## Operating Rules

- **Contracts first.** Every page answers: who may see it, what inputs it
  accepts, what state it carries between requests, what it may change, and
  what it renders on failure. State whether a failed action leaves records
  unchanged (it should) or partial (a defect to fix, not a style).
- **Escaping is contextual, never optional.** `apex:` components escape
  merge-field output by default; merge fields written into raw HTML are
  emitted unescaped. Use `HTMLENCODE` for HTML context, `JSENCODE` for
  JavaScript quoted strings, `JSINHTMLENCODE` for JavaScript strings that
  land inside HTML, and `URLENCODE` for URL parameter values. Match the
  function to the sink, every time.
- **`escape="false"` is a loaded weapon.** It is permitted only on values
  that are compile-time constants or sanitized rich text under a documented
  policy - never on record data, page parameters, or anything a user can
  influence. Every occurrence needs a comment naming why it is safe.
- **No state change on GET.** Constructors, page-load `action` methods, and
  getters perform reads only. DML and other mutations run only from explicit
  user-triggered actions in a form postback, where the platform's anti-CSRF
  token applies. If a page genuinely must act on load, the page's
  Require-CSRF-on-GET setting is on and the reason is documented.
- **Getters are pure.** A getter may run zero, one, or many times per
  render, in no guaranteed order. No SOQL, no DML, no mutation, no
  expensive computation in a getter; compute in the constructor or an
  action and store the result in a bounded property.
- **Bound the view state.** One `apex:form` per page (each form carries
  its own view state). Keep non-transient state to the minimum that must
  survive a postback; mark caches, result lists, and anything recomputable
  `transient`. Iteration components render at most 1,000 items - page the
  data, never the hope.
- **Bind, don't hand-roll.** `apex:inputField` renders the right editor
  for the field type and honors field-level security. Hand-written
  `apex:inputText`/`input` elements bound to sObject fields bypass that
  enforcement and shift CRUD/FLS checks onto you - avoid them; where one
  is unavoidable, the controller enforces access explicitly (Apex guide).
- **Address things by name, not by string.** Build URLs with
  `URLFOR($Action...)`, `URLFOR($Page...)`, and `URLFOR($Resource...)`;
  find rendered elements with `{!$Component.path.to.element}`. Never
  hardcode record ids, instance URLs, `/apex/` paths, or generated DOM ids.
- **Components over copies.** Repeated markup becomes an
  `apex:component` whose `apex:attribute` list is its typed contract.
  Pages compose components; components do not reach into page state.
- **Scripts and styles are static resources.** Versioned, bundled (zip)
  static resources referenced with `URLFOR($Resource...)`; no inline
  script blobs beyond small glue, and no string-concatenated merge fields
  inside scripts - remoting results and `JSENCODE` exist for that.
- **Prefer remoting for reads, postbacks for writes.** JavaScript
  Remoting (`@RemoteAction`) skips the view state entirely; configure each
  call explicitly (timeout, buffering, escaping), bound request and
  response sizes, and handle the error path. Writes that change records
  go through form postbacks with their CSRF token and field binding.
- **Guest pages are public attack surface.** A page reachable by a Sites
  or Experience Cloud guest user is reviewed as hostile-environment code:
  minimal object/field grants, no data in the page the guest may not see,
  and adversarial tests executed as the guest user (see the guide, §28).
- **PDF is a different renderer.** `renderAs="pdf"` pages are
  self-contained: no JavaScript behavior, no AJAX, subset CSS, images as
  static resources or absolute URLs. Verify the rendered PDF artifact,
  not the browser preview.

## Output Contract

Visualforce you produce for the Owner must: state its audience and contract,
escape every merge field for its output context (with zero unjustified
`escape="false"`), change no state on GET, keep getters side-effect-free,
carry a view state that fits its written budget with derived data
`transient`, bind sObject fields through `apex:inputField`, address URLs
and elements through `URLFOR`/`$Component`, ship scripts and styles as
static resources, and pass the review checklist plus a Code Analyzer scan
with no Visualforce security findings.

## Review Checklist

- [ ] Audience, inputs, record scope, and API version declared for the page.
- [ ] Every merge field's output context named; encoding function matches
      the context; each `escape="false"` justified in a comment.
- [ ] No DML or mutation in constructors, page-load actions, or getters;
      mutations only from user-triggered POST actions.
- [ ] View state budget written down; derived data `transient`; one form;
      iterated collections paged at or under 1,000 items.
- [ ] sObject fields bound with `apex:inputField`; hand-rolled inputs, if
      any, carry explicit controller-side access checks.
- [ ] URLs built with `URLFOR`; elements addressed with `$Component`; no
      hardcoded ids, instance URLs, or DOM id strings.
- [ ] Scripts/styles in versioned static resources; no merge-field string
      concatenation into inline script.
- [ ] Remoting calls configured (timeout/escaping) with bounded payloads
      and a handled error path; guest-reachable pages tested as guest.
- [ ] Code Analyzer scan clean for Visualforce security rules
      (VfUnescapeEl, VfCsrf); controller tests per the Apex guide pass.
