# skill-card: local-re-evidence-labels

Label every reverse-engineering claim with how it is known — observed, measured, inferred, or unknown — and the evidence behind it, so RE findings entering estate records, bloch, and clean-room contracts never carry more certainty than they earned. Use whenever a lane states what a studied program does, writes a census or extraction finding, drafts a behaviour contract, or reviews another lane's RE claims. Trigger keywords: evidence label, observed, measured, inferred, unknown, how do we know, claim provenance, static reading, ground truth.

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
    "skill_md_sha256": "5b11d830bfc996e594566531379ca837dc8572804d52b9c2fafd68424511248c"
  },
  "files": [
    {
      "digest": "sha256:5b11d830bfc996e594566531379ca837dc8572804d52b9c2fafd68424511248c",
      "size": 4977,
      "uri": "skill://local-re-evidence-labels/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-re-evidence-labels/flake.lock"
    },
    {
      "digest": "sha256:e34f0051322d166d0ef26e6683e6525dfa56280a8077b2bb34d278c37c6e214b",
      "size": 821,
      "uri": "skill://local-re-evidence-labels/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Label every reverse-engineering claim with how it is known — observed, measured, inferred, or unknown — and the evidence behind it, so RE findings entering estate records, bloch, and clean-room contracts never carry more certainty than they earned. Use whenever a lane states what a studied program does, writes a census or extraction finding, drafts a behaviour contract, or reviews another lane's RE claims. Trigger keywords: evidence label, observed, measured, inferred, unknown, how do we know, claim provenance, static reading, ground truth.",
    "name": "local-re-evidence-labels"
  },
  "uri": "skill://local-re-evidence-labels/SKILL.md"
}
```
