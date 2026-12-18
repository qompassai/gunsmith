# skill-card: local-tiger-style-visualforce

Write or review Visualforce in the Owner's Tiger Style: safety-first Visualforce standard with explicit page contracts, a budgeted view state, and disciplined output encoding. Use when writing, regenerating, refactoring, reviewing, or debugging Visualforce pages, components, and email templates - especially pages exposed to guest users, PDF output, and pages coexisting with Lightning. Toolchain pairing: the Salesforce CLI (sf) for deploy and test, Salesforce Code Analyzer (PMD carries the VfUnescapeEl and VfCsrf security rules) for static checks, and visualforce_ls in the Owner's diver config. Covers context-correct escaping (HTMLENCODE, JSENCODE, JSINHTMLENCODE, URLENCODE), the escape="false" hazard, no-DML-on-GET CSRF discipline, view-state minimization with transient state, apex:inputField field-level-security binding, and half-adversarial test splits. Apex, SOQL, and sharing rules live in the sibling Tiger Style Apex and SOQL guides; LWC work belongs to the Tiger Style TypeScript guide.

- content_label: sfw
- audit: unaudited
- eval: dataset=absent benchmark=none
- signature: oms=absent
- category_state: pre-spine

```json
{
  "estate": {
    "audit": {
      "date": "2026-12-18",
      "verdict": "unaudited"
    },
    "category_state": "pre-spine",
    "content_label": "sfw",
    "environment": {
      "flake": "present",
      "lock": "committed",
      "verification": "unverified"
    },
    "eval": {
      "benchmark": "none",
      "dataset": "absent"
    },
    "served_from": "qompass-skill-index/2",
    "signature": {
      "oms": "absent"
    },
    "skill_md_sha256": "b89b39f73d44505c52a46fdc426b06bb14c0fc420c94a5bd0b667f53b3ad3b90"
  },
  "files": [
    {
      "digest": "sha256:b89b39f73d44505c52a46fdc426b06bb14c0fc420c94a5bd0b667f53b3ad3b90",
      "size": 9339,
      "uri": "skill://local-tiger-style-visualforce/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-visualforce/flake.lock"
    },
    {
      "digest": "sha256:3ded67303ee064a37f0227445f6b4cea15466a1bbc1be83d017e910ceda1946c",
      "size": 971,
      "uri": "skill://local-tiger-style-visualforce/flake.nix"
    },
    {
      "digest": "sha256:3bfb07596ace19f7556f7e2e2f4a4e03e87f81edb32ca349e93a1f67e7936be7",
      "size": 18892,
      "uri": "skill://local-tiger-style-visualforce/references/TIGER_STYLE_VISUALFORCE.md"
    },
    {
      "digest": "sha256:82a268ae80f68ec85086aeca82b60c31c260b961cbc090b64a7779c9aa39db6a",
      "size": 14388,
      "uri": "skill://local-tiger-style-visualforce/references/reference-and-surfaces.md"
    },
    {
      "digest": "sha256:1e676732b6b788dd315c86b82ba8c3f4344cdd1c58f4fa676d7b54a5c5f5b372",
      "size": 17636,
      "uri": "skill://local-tiger-style-visualforce/references/security-full.md"
    },
    {
      "digest": "sha256:00c30caefb612778a8c593585af09baba9355acf247f0d67c9e368248fa5c317",
      "size": 7356,
      "uri": "skill://local-tiger-style-visualforce/references/state-performance-limits.md"
    },
    {
      "digest": "sha256:b499f807923c55270ac4238b2d53a99d64266c7e74152a6b78a3d410d494a3cf",
      "size": 9165,
      "uri": "skill://local-tiger-style-visualforce/references/testing-tooling-formatting.md"
    },
    {
      "digest": "sha256:78dd0ba8a071d1ce787d277ddfe6912caa53948cbfbb0f477e5c2228bdb77dad",
      "size": 1407,
      "uri": "skill://local-tiger-style-visualforce/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Visualforce in the Owner's Tiger Style: safety-first Visualforce standard with explicit page contracts, a budgeted view state, and disciplined output encoding. Use when writing, regenerating, refactoring, reviewing, or debugging Visualforce pages, components, and email templates - especially pages exposed to guest users, PDF output, and pages coexisting with Lightning. Toolchain pairing: the Salesforce CLI (sf) for deploy and test, Salesforce Code Analyzer (PMD carries the VfUnescapeEl and VfCsrf security rules) for static checks, and visualforce_ls in the Owner's diver config. Covers context-correct escaping (HTMLENCODE, JSENCODE, JSINHTMLENCODE, URLENCODE), the escape=\"false\" hazard, no-DML-on-GET CSRF discipline, view-state minimization with transient state, apex:inputField field-level-security binding, and half-adversarial test splits. Apex, SOQL, and sharing rules live in the sibling Tiger Style Apex and SOQL guides; LWC work belongs to the Tiger Style TypeScript guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-visualforce"
  },
  "uri": "skill://local-tiger-style-visualforce/SKILL.md"
}
```
