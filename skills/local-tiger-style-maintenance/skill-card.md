# skill-card: local-tiger-style-maintenance

Maintain the fleet's 73 local-tiger-style-* guides with a recurring audit loop: a driver gathers each guide, live upstream/toolchain probes, and landed-practice evidence from AGENTS.md/MEMORY.md/TOOLS.md, then a capable LOCAL model served by rose on primo ONLY (rose-only serving rule — no cloud models, no llama-server, no external model APIs) reviews it. Mechanical drift (stale review dates, superseded validation evidence, dead tool names) is caught by the driver's checks and corrected with before/after listed; substantive doctrine changes are proposals for the Owner, never self-applied. Use when auditing, refreshing, or expanding a tiger-style guide, when a language/tool releases a new version, or when a tranche record must state whether the model step ran. The model step is a single named call site (rose_review) in the driver; if rose is unreachable the step is recorded NOT RUN with its cause — a model run is never fabricated.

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
    "skill_md_sha256": "8b969c6d8fd44cbe3e760dbdde0b16a6c6ab6319144f4612a1fb129bf539b4ab"
  },
  "files": [
    {
      "digest": "sha256:8b969c6d8fd44cbe3e760dbdde0b16a6c6ab6319144f4612a1fb129bf539b4ab",
      "size": 5825,
      "uri": "skill://local-tiger-style-maintenance/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-maintenance/flake.lock"
    },
    {
      "digest": "sha256:b733cc8ff2e1b46430849ea1f47a8f7da9bd00c961c0d7f3f4184d9ae20e0510",
      "size": 1020,
      "uri": "skill://local-tiger-style-maintenance/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Maintain the fleet's 73 local-tiger-style-* guides with a recurring audit loop: a driver gathers each guide, live upstream/toolchain probes, and landed-practice evidence from AGENTS.md/MEMORY.md/TOOLS.md, then a capable LOCAL model served by rose on primo ONLY (rose-only serving rule — no cloud models, no llama-server, no external model APIs) reviews it. Mechanical drift (stale review dates, superseded validation evidence, dead tool names) is caught by the driver's checks and corrected with before/after listed; substantive doctrine changes are proposals for the Owner, never self-applied. Use when auditing, refreshing, or expanding a tiger-style guide, when a language/tool releases a new version, or when a tranche record must state whether the model step ran. The model step is a single named call site (rose_review) in the driver; if rose is unreachable the step is recorded NOT RUN with its cause — a model run is never fabricated.",
    "name": "local-tiger-style-maintenance"
  },
  "uri": "skill://local-tiger-style-maintenance/SKILL.md"
}
```
