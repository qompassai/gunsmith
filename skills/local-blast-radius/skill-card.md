# skill-card: local-blast-radius

Find what a change could break somewhere else before it lands, then prove the one fact its safety rests on by running real code. Use when asked what a change could break, when reviewing a small diff that feels too easy, or before changing something other repos, generated files, or installed binaries consume: a card, schema, wire format, generator, shared crate, or file path baked in elsewhere.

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
    "skill_md_sha256": "24f9d5782fae719d973b07c6820a99086e9cc31efcc8fa70cfefaa4086b7b4c3"
  },
  "files": [
    {
      "digest": "sha256:24f9d5782fae719d973b07c6820a99086e9cc31efcc8fa70cfefaa4086b7b4c3",
      "size": 4113,
      "uri": "skill://local-blast-radius/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-blast-radius/flake.lock"
    },
    {
      "digest": "sha256:cab8bbf28eb601e47bcc972f3f1bc75b6d40cecc55dc3edc91af8de1f8e868b9",
      "size": 803,
      "uri": "skill://local-blast-radius/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Find what a change could break somewhere else before it lands, then prove the one fact its safety rests on by running real code. Use when asked what a change could break, when reviewing a small diff that feels too easy, or before changing something other repos, generated files, or installed binaries consume: a card, schema, wire format, generator, shared crate, or file path baked in elsewhere.",
    "license": "MIT",
    "name": "local-blast-radius"
  },
  "uri": "skill://local-blast-radius/SKILL.md"
}
```
