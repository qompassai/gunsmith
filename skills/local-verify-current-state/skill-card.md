# skill-card: local-verify-current-state

Verify current state before deciding: check the remote tip, the local checkout, and the live machine or service directly, rather than trusting an implementer log, a finish-up record, or an earlier session note. Use before calling a machine, tunnel or service down on a heartbeat or probe failure, and name the exact leg that failed.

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
    "skill_md_sha256": "c378774347d63c54b3b4f25c9f993a648d98bc92a4cc5d49918de9a3fe72f606"
  },
  "files": [
    {
      "digest": "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
      "size": 0,
      "uri": "skill://local-verify-current-state/.write-lock"
    },
    {
      "digest": "sha256:c378774347d63c54b3b4f25c9f993a648d98bc92a4cc5d49918de9a3fe72f606",
      "size": 6325,
      "uri": "skill://local-verify-current-state/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-verify-current-state/flake.lock"
    },
    {
      "digest": "sha256:aa809a77a7d7a29463e6a6162ff90fb92b6feef83d45074fed72736efa03980a",
      "size": 827,
      "uri": "skill://local-verify-current-state/flake.nix"
    },
    {
      "digest": "sha256:bcb1a7c3d06bb216cf69864c60b1406918fc8545f74c9af13eed5329295407ee",
      "size": 3079,
      "uri": "skill://local-verify-current-state/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Verify current state before deciding: check the remote tip, the local checkout, and the live machine or service directly, rather than trusting an implementer log, a finish-up record, or an earlier session note. Use before calling a machine, tunnel or service down on a heartbeat or probe failure, and name the exact leg that failed.",
    "name": "local-verify-current-state"
  },
  "uri": "skill://local-verify-current-state/SKILL.md"
}
```
