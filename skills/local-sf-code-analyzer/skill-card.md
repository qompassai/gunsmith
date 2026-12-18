# skill-card: local-sf-code-analyzer

Scan and fix Salesforce code with Salesforce Code Analyzer (v5) and the lightning-flow-scanner through the `sf` CLI: run scans over Apex, flows, and metadata from the terminal or from the Owner's Neovim (which wires the analyzer as a linter), read the results, triage violations by severity, and drive the fix-verify loop until the scan is clean or the remainder is consciously accepted. Use when the user asks to "run code analyzer", "scan this apex", "check this flow", "fix the analyzer violations", or mentions PMD, ESLint-for-LWC, RetireJS, DFA, or flow-scanner findings. Companion to apex-dev, which owns the edit/test/deploy loop this feeds.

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
    "skill_md_sha256": "8453d8b2f0ae24ce31e065e1d0ba43b768175dfeb9579b7f5a56076704b3d06f"
  },
  "files": [
    {
      "digest": "sha256:8453d8b2f0ae24ce31e065e1d0ba43b768175dfeb9579b7f5a56076704b3d06f",
      "size": 5229,
      "uri": "skill://local-sf-code-analyzer/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-sf-code-analyzer/flake.lock"
    },
    {
      "digest": "sha256:20ce31e4e8cb3cc438b9a11a854a213a2ef74ff7a7227590b53ad816f21c3682",
      "size": 985,
      "uri": "skill://local-sf-code-analyzer/flake.nix"
    },
    {
      "digest": "sha256:e22609d4f2f2f6824b6c8c10af1ddc1363c0dd6118f0479a7b1527aff10e162e",
      "size": 864,
      "uri": "skill://local-sf-code-analyzer/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Scan and fix Salesforce code with Salesforce Code Analyzer (v5) and the lightning-flow-scanner through the `sf` CLI: run scans over Apex, flows, and metadata from the terminal or from the Owner's Neovim (which wires the analyzer as a linter), read the results, triage violations by severity, and drive the fix-verify loop until the scan is clean or the remainder is consciously accepted. Use when the user asks to \"run code analyzer\", \"scan this apex\", \"check this flow\", \"fix the analyzer violations\", or mentions PMD, ESLint-for-LWC, RetireJS, DFA, or flow-scanner findings. Companion to apex-dev, which owns the edit/test/deploy loop this feeds.",
    "name": "local-sf-code-analyzer"
  },
  "uri": "skill://local-sf-code-analyzer/SKILL.md"
}
```
