# skill-card: local-git-wip-guard

Load before any git command that can discard working-tree changes — reset --hard, clean, checkout/restore of dirty paths, or resetting a local branch to match a remote ref — in ~/workspace/repos/*, in the primo GitHub mirrors ~/.GH/Qompass/<repo> and ~/.GH/NTRanch/<repo>, or any repo the Owner owns, and load it especially when the task itself requests the destructive operation. This skill does not oppose or block the operation: it is the pre-act governance step that says how to carry it out safely — inspect and attribute the dirty paths, snapshot the uncommitted work before anything is discarded, get confirmation naming the exact command and the files at risk, then verify nothing unattributed was lost.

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
    "skill_md_sha256": "d8c993df324bd8102945974f6b25281169a6451d87e6cf29f8e6bdac1819d372"
  },
  "files": [
    {
      "digest": "sha256:d8c993df324bd8102945974f6b25281169a6451d87e6cf29f8e6bdac1819d372",
      "size": 9219,
      "uri": "skill://local-git-wip-guard/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-git-wip-guard/flake.lock"
    },
    {
      "digest": "sha256:22112d22ce0afa890b07c54ed30dfcf0df7a5afe3d0a271c469378c66ca78b71",
      "size": 941,
      "uri": "skill://local-git-wip-guard/flake.nix"
    },
    {
      "digest": "sha256:93c6ee0b8078627c9bacc4f95b673309885ae408e7e0164f37cf6061b22f2f95",
      "size": 696,
      "uri": "skill://local-git-wip-guard/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Load before any git command that can discard working-tree changes — reset --hard, clean, checkout/restore of dirty paths, or resetting a local branch to match a remote ref — in ~/workspace/repos/*, in the primo GitHub mirrors ~/.GH/Qompass/<repo> and ~/.GH/NTRanch/<repo>, or any repo the Owner owns, and load it especially when the task itself requests the destructive operation. This skill does not oppose or block the operation: it is the pre-act governance step that says how to carry it out safely — inspect and attribute the dirty paths, snapshot the uncommitted work before anything is discarded, get confirmation naming the exact command and the files at risk, then verify nothing unattributed was lost.",
    "license": "Apache-2.0",
    "name": "local-git-wip-guard"
  },
  "uri": "skill://local-git-wip-guard/SKILL.md"
}
```
