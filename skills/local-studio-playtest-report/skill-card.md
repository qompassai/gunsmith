# skill-card: local-studio-playtest-report

Turn a playtest session into a structured findings report for a studio game project. Normalizes raw session notes into findings — each an observation with reproduction steps, frequency, evidence, affected system, and an observed-impact severity — and keeps verdicts out of the findings: impressions go in a marked annex, and readiness judgments belong to gates and the Owner. Use after any playtest session, when the Owner says \"write up the playtest\", \"playtest report\", or during the polish phase when a build needs structured findings to feed the phase gate. Do NOT use for automated test results (those are checks, reported by the skills that run them) or for a ship/no-ship recommendation.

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
    "skill_md_sha256": "eb3bee1cf1d3296289c982a4eb9eedc36ea972423a3deb343f009e279957a6a8"
  },
  "files": [
    {
      "digest": "sha256:eb3bee1cf1d3296289c982a4eb9eedc36ea972423a3deb343f009e279957a6a8",
      "size": 4966,
      "uri": "skill://local-studio-playtest-report/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-studio-playtest-report/flake.lock"
    },
    {
      "digest": "sha256:c492e79bf8db687b3d1ca3dae64b8c037c521503696a5d5086462bfc72d43a9d",
      "size": 833,
      "uri": "skill://local-studio-playtest-report/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Turn a playtest session into a structured findings report for a studio game project. Normalizes raw session notes into findings — each an observation with reproduction steps, frequency, evidence, affected system, and an observed-impact severity — and keeps verdicts out of the findings: impressions go in a marked annex, and readiness judgments belong to gates and the Owner. Use after any playtest session, when the Owner says \\\"write up the playtest\\\", \\\"playtest report\\\", or during the polish phase when a build needs structured findings to feed the phase gate. Do NOT use for automated test results (those are checks, reported by the skills that run them) or for a ship/no-ship recommendation.",
    "name": "local-studio-playtest-report"
  },
  "uri": "skill://local-studio-playtest-report/SKILL.md"
}
```
