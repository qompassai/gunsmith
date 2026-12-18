# skill-card: local-entra-identity-baseline

Build and verify an Entra ID identity baseline for a small cloud-only healthcare nonprofit: the Conditional Access policy set (legacy-auth block, MFA for admins and all users, device trust, risk policies), break-glass discipline, privileged-access hygiene (separate admin accounts, PIM or compensating review), joiner/mover/leaver lifecycle, guest and service-principal inventories, and quarterly access reviews — all proven with reports, not impressions. Use when baselining a tenant, auditing MFA coverage, or preparing identity evidence for a risk assessment. Companion to bacchetta curriculum Module 06.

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
    "skill_md_sha256": "b12b587e43e87e106dcda23c4d9d2539cd4bf9302d0cb91ed690834e395d50bb"
  },
  "files": [
    {
      "digest": "sha256:b12b587e43e87e106dcda23c4d9d2539cd4bf9302d0cb91ed690834e395d50bb",
      "size": 4871,
      "uri": "skill://local-entra-identity-baseline/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-entra-identity-baseline/flake.lock"
    },
    {
      "digest": "sha256:663d0d439d93620f4948154bb9a26261ce8677a6777787d35c9533fc703f6699",
      "size": 836,
      "uri": "skill://local-entra-identity-baseline/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Build and verify an Entra ID identity baseline for a small cloud-only healthcare nonprofit: the Conditional Access policy set (legacy-auth block, MFA for admins and all users, device trust, risk policies), break-glass discipline, privileged-access hygiene (separate admin accounts, PIM or compensating review), joiner/mover/leaver lifecycle, guest and service-principal inventories, and quarterly access reviews — all proven with reports, not impressions. Use when baselining a tenant, auditing MFA coverage, or preparing identity evidence for a risk assessment. Companion to bacchetta curriculum Module 06.",
    "name": "local-entra-identity-baseline"
  },
  "uri": "skill://local-entra-identity-baseline/SKILL.md"
}
```
