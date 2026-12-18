# skill-card: github-personal

Call the GitHub REST API on the user's personal account: read and write repos, files, PRs, and issues.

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
    "skill_md_sha256": "f5f676c82c70345c584a9bb048f9588c9d72b07a21a295e8bb21fc42b69b7ca5"
  },
  "files": [
    {
      "digest": "sha256:f5f676c82c70345c584a9bb048f9588c9d72b07a21a295e8bb21fc42b69b7ca5",
      "size": 4472,
      "uri": "skill://github-personal/SKILL.md"
    },
    {
      "digest": "sha256:7b502ccd2a057972c24cf08469f81b9c27d23b15ab5da5dd625d7f379c2d9a60",
      "size": 5650,
      "uri": "skill://github-personal/bin/gh.py"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://github-personal/flake.lock"
    },
    {
      "digest": "sha256:8c5c4aeb1c56e0c7dbb7684581d22e82c9bee985b7e801d277ffffaa8c509e98",
      "size": 1078,
      "uri": "skill://github-personal/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Call the GitHub REST API on the user's personal account: read and write repos, files, PRs, and issues.",
    "name": "github-personal"
  },
  "uri": "skill://github-personal/SKILL.md"
}
```
