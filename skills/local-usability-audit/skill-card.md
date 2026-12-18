# skill-card: local-usability-audit

Structured usability + accessibility audit for estate interfaces (Slint apps, qompass.ai web, editor surfaces): Nielsen's ten heuristics with severity ratings, plus a WCAG-anchored accessibility pass (semantics, keyboard, focus, contrast computed from tokens, zoom, reduced motion). Use when auditing a screen or flow for usability problems, before shipping UI, or as the validation step after generating UI. Adapted clean-room from Uxcel's heuristics audit and MAX-DESIGN's accessibility audit (design-skills review, 2026-12-09).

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
    "skill_md_sha256": "71ce7b239c49520ba82a9378c48a6b6a3e94fa08fc4194447a952dd5aa579713"
  },
  "files": [
    {
      "digest": "sha256:71ce7b239c49520ba82a9378c48a6b6a3e94fa08fc4194447a952dd5aa579713",
      "size": 5264,
      "uri": "skill://local-usability-audit/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-usability-audit/flake.lock"
    },
    {
      "digest": "sha256:36cf38ea51fd411a51caf226c99b6432b3e69571b1698b9a6bb2f039bfe309ad",
      "size": 812,
      "uri": "skill://local-usability-audit/flake.nix"
    },
    {
      "digest": "sha256:51b51df03a39bc1e084a8010494daf2990c0b670c66a982fd484d31d0118bbcc",
      "size": 2423,
      "uri": "skill://local-usability-audit/references/accessibility-pass.md"
    },
    {
      "digest": "sha256:925106483260b47f38a6ffb22d0f42ad55ee43802897080c07248bf6b40caa27",
      "size": 2239,
      "uri": "skill://local-usability-audit/references/heuristics.md"
    }
  ],
  "frontmatter": {
    "description": "Structured usability + accessibility audit for estate interfaces (Slint apps, qompass.ai web, editor surfaces): Nielsen's ten heuristics with severity ratings, plus a WCAG-anchored accessibility pass (semantics, keyboard, focus, contrast computed from tokens, zoom, reduced motion). Use when auditing a screen or flow for usability problems, before shipping UI, or as the validation step after generating UI. Adapted clean-room from Uxcel's heuristics audit and MAX-DESIGN's accessibility audit (design-skills review, 2026-12-09).",
    "name": "local-usability-audit"
  },
  "uri": "skill://local-usability-audit/SKILL.md"
}
```
