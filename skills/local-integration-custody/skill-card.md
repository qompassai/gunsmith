# skill-card: local-integration-custody

Custody third-party API integrations as standing credentials with a blast radius: inventory each integration, answer the five custody questions (what connects, what credential, what scope, where secrets live, who can revoke and how fast), apply business-associate analysis, and run per-integration baselines for QuickBooks Online (coarse OAuth scope, refresh-token custody), Online Check Writer (dual control over money movement), and Expensify (shared partner secret). Use when onboarding, auditing, or revoking a SaaS integration. Companion to bacchetta curriculum Module 07.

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
    "skill_md_sha256": "d8b15c1a83abd8d6fc0383cfaa8967e5caa3519a75a61d4d4663f82ffbf396e1"
  },
  "files": [
    {
      "digest": "sha256:d8b15c1a83abd8d6fc0383cfaa8967e5caa3519a75a61d4d4663f82ffbf396e1",
      "size": 5405,
      "uri": "skill://local-integration-custody/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-integration-custody/flake.lock"
    },
    {
      "digest": "sha256:80294ae371e391e4364cdaf000f67bf4dc597affb321d9b7355f175fa681b210",
      "size": 824,
      "uri": "skill://local-integration-custody/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Custody third-party API integrations as standing credentials with a blast radius: inventory each integration, answer the five custody questions (what connects, what credential, what scope, where secrets live, who can revoke and how fast), apply business-associate analysis, and run per-integration baselines for QuickBooks Online (coarse OAuth scope, refresh-token custody), Online Check Writer (dual control over money movement), and Expensify (shared partner secret). Use when onboarding, auditing, or revoking a SaaS integration. Companion to bacchetta curriculum Module 07.",
    "name": "local-integration-custody"
  },
  "uri": "skill://local-integration-custody/SKILL.md"
}
```
