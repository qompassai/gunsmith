# skill-card: local-receiving-code-review

Receive code review feedback — a Pax gate verdict on lane work, reviewer comments on a pull request (upstream projects, NUR, F-Droid/fdroiddata), or the Owner's corrections — without implementing any of it blind. Verify each finding against the code or artefact before acting, clarify everything unclear up front, push back with evidence when a finding is wrong, and answer reviewers factually: what was checked, what changed, what was verified. Use whenever review feedback, a gate verdict, or reviewer comments land on work in this estate.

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
    "skill_md_sha256": "b29a82cab2e1805c8d1ffb24fc569a9f01b9bfd6cd486369df20bc83f950374e"
  },
  "files": [
    {
      "digest": "sha256:b29a82cab2e1805c8d1ffb24fc569a9f01b9bfd6cd486369df20bc83f950374e",
      "size": 8868,
      "uri": "skill://local-receiving-code-review/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-receiving-code-review/flake.lock"
    },
    {
      "digest": "sha256:b590bb1eec5db4f1379175a2df6653805d6fc6fc3b129cf9f3ea6ca15f25b41b",
      "size": 969,
      "uri": "skill://local-receiving-code-review/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Receive code review feedback — a Pax gate verdict on lane work, reviewer comments on a pull request (upstream projects, NUR, F-Droid/fdroiddata), or the Owner's corrections — without implementing any of it blind. Verify each finding against the code or artefact before acting, clarify everything unclear up front, push back with evidence when a finding is wrong, and answer reviewers factually: what was checked, what changed, what was verified. Use whenever review feedback, a gate verdict, or reviewer comments land on work in this estate.",
    "license": "MIT",
    "name": "local-receiving-code-review"
  },
  "uri": "skill://local-receiving-code-review/SKILL.md"
}
```
