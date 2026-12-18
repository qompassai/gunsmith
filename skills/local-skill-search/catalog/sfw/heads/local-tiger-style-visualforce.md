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
content_label: sfw
metadata:
    language: visualforce
    lsp: visualforce_ls
    formatter: none
    dap: none
    scip_indexer: not-configured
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-visualforce/SKILL.md (~2334 est. tokens)
- references/TIGER_STYLE_VISUALFORCE.md — 79332 bytes
- skill.yaml — 1407 bytes
