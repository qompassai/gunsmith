# skill-card: local-qxet

Qxet — the fleet's content-addressed store for large binary artifacts (model weights, datasets, checkpoints): FastCDC chunking, SHA-256-addressed deduplicated chunks, canonical-JSON manifests, hash-verified fail-closed reads. Faces: the qxet CLI (qxet-cli) and qxet-serve (MCP modern era 2026-07-28 + A2A on 127.0.0.1:8735 + CLI verbs over one shared dispatch). Use when storing, fetching, listing, verifying, or garbage-collecting large artifacts with content IDs, or wiring qxet into a pipeline.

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
    "skill_md_sha256": "bb7f4e83c45093cbb77a50e44b6c83dffd8d71c4cd9b15a146a230a60b678765"
  },
  "files": [
    {
      "digest": "sha256:bb7f4e83c45093cbb77a50e44b6c83dffd8d71c4cd9b15a146a230a60b678765",
      "size": 4065,
      "uri": "skill://local-qxet/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-qxet/flake.lock"
    },
    {
      "digest": "sha256:be028673858c801e86c97a5daf464ab19eb13eccbf62d5b7ad8d6d409ca61ba1",
      "size": 905,
      "uri": "skill://local-qxet/flake.nix"
    },
    {
      "digest": "sha256:5e5672e049a53cbc59d51b176782b1f3700b442fed0098a9628b1bbe4523697c",
      "size": 755,
      "uri": "skill://local-qxet/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Qxet — the fleet's content-addressed store for large binary artifacts (model weights, datasets, checkpoints): FastCDC chunking, SHA-256-addressed deduplicated chunks, canonical-JSON manifests, hash-verified fail-closed reads. Faces: the qxet CLI (qxet-cli) and qxet-serve (MCP modern era 2026-07-28 + A2A on 127.0.0.1:8735 + CLI verbs over one shared dispatch). Use when storing, fetching, listing, verifying, or garbage-collecting large artifacts with content IDs, or wiring qxet into a pipeline.",
    "name": "local-qxet"
  },
  "uri": "skill://local-qxet/SKILL.md"
}
```
