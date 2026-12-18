# skill-card: local-file-hosting

Put a file where the right people can open it and return a safe link, with or without a storage account. Use for sharing a file, choosing a host, public or named-person links, expiry, large one-time transfers, and verifying that a shared link actually opens for its recipients.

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
      "flake": "absent",
      "lock": "absent",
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
    "skill_md_sha256": "8d75509ceb00eee587f63c29a3549550233a3b8f54a9d56dcb5166ad17091e10"
  },
  "files": [
    {
      "digest": "sha256:8d75509ceb00eee587f63c29a3549550233a3b8f54a9d56dcb5166ad17091e10",
      "size": 6215,
      "uri": "skill://local-file-hosting/SKILL.md"
    }
  ],
  "frontmatter": {
    "description": "Put a file where the right people can open it and return a safe link, with or without a storage account. Use for sharing a file, choosing a host, public or named-person links, expiry, large one-time transfers, and verifying that a shared link actually opens for its recipients.",
    "name": "local-file-hosting"
  },
  "uri": "skill://local-file-hosting/SKILL.md"
}
```
