# skill-card: local-firebase-security-rules-auditor

Audits Firebase (Firestore, Cloud Storage) security rules for vulnerabilities, privilege escalation, role bypasses, create vs update inconsistencies, resource exhaustion, type safety, size limits, and hasOnly ownership checks. Use when auditing/reviewing rules, running red-team rule assessments, or scoring against auditor checklists. Don't use for Firebase CLI (login, deploy), Auth, Crashlytics, Remote Config, or database queries.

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
    "skill_md_sha256": "08b0ae117650e324d8ca6f9d44ebcd201e02cdb101d2cf55dec82c58a182e7d6"
  },
  "files": [
    {
      "digest": "sha256:cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
      "size": 11358,
      "uri": "skill://local-firebase-security-rules-auditor/LICENSE"
    },
    {
      "digest": "sha256:08b0ae117650e324d8ca6f9d44ebcd201e02cdb101d2cf55dec82c58a182e7d6",
      "size": 4774,
      "uri": "skill://local-firebase-security-rules-auditor/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-firebase-security-rules-auditor/flake.lock"
    },
    {
      "digest": "sha256:d24b8621642f3b869b16f9a221c24ae44c0e8187c3119fb80cae5ad7a2827fcf",
      "size": 870,
      "uri": "skill://local-firebase-security-rules-auditor/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Audits Firebase (Firestore, Cloud Storage) security rules for vulnerabilities, privilege escalation, role bypasses, create vs update inconsistencies, resource exhaustion, type safety, size limits, and hasOnly ownership checks. Use when auditing/reviewing rules, running red-team rule assessments, or scoring against auditor checklists. Don't use for Firebase CLI (login, deploy), Auth, Crashlytics, Remote Config, or database queries.",
    "name": "local-firebase-security-rules-auditor"
  },
  "uri": "skill://local-firebase-security-rules-auditor/SKILL.md"
}
```
