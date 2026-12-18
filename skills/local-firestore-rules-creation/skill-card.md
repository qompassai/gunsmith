# skill-card: local-firestore-rules-creation

Designs, authors, refactors, and hardens production-grade Cloud Firestore Security Rules (firestore.rules). IMPORTANT: If subagent delegation AND the firestore-rules-author subagent are available in your environment, delegate authoring firestore.rules to the firestore-rules-author subagent. If subagent delegation is unavailable (e.g. not enabled in the IDE), firestore-rules-author is not installed, or you are running inside firestore-rules-author, follow this skill directly.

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
    "skill_md_sha256": "e155cf01970c7b1f842d85a93b548ff086b57e9ab626d18568be3a14477c3387"
  },
  "files": [
    {
      "digest": "sha256:cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
      "size": 11358,
      "uri": "skill://local-firestore-rules-creation/LICENSE"
    },
    {
      "digest": "sha256:e155cf01970c7b1f842d85a93b548ff086b57e9ab626d18568be3a14477c3387",
      "size": 31500,
      "uri": "skill://local-firestore-rules-creation/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-firestore-rules-creation/flake.lock"
    },
    {
      "digest": "sha256:318ea8d521a0065e9af398087cbb33886c653847e460c308580daba2e03afd4a",
      "size": 990,
      "uri": "skill://local-firestore-rules-creation/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Designs, authors, refactors, and hardens production-grade Cloud Firestore Security Rules (firestore.rules). IMPORTANT: If subagent delegation AND the firestore-rules-author subagent are available in your environment, delegate authoring firestore.rules to the firestore-rules-author subagent. If subagent delegation is unavailable (e.g. not enabled in the IDE), firestore-rules-author is not installed, or you are running inside firestore-rules-author, follow this skill directly.",
    "name": "local-firestore-rules-creation"
  },
  "uri": "skill://local-firestore-rules-creation/SKILL.md"
}
```
