# skill-card: local-eigenstyle

Operate the eigenstyle MCP server — the Owner's measured writing fingerprint as a tool: check_draft (CLOSE / DRIFTING / OFF-VOICE / UNRELIABLE verdicts with source number/URL accounting), get_exemplars, get_profile, ingest_sample, list_corpus, recompute_fingerprint. Use when scoring a draft against the server (not the Python reference), adding corpus samples with explicit attribution, or previewing a fingerprint recompute. Trigger keywords: eigenstyle, check_draft, ingest_sample, recompute_fingerprint, fingerprint bands, OFF-VOICE, exemplar bank.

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
    "skill_md_sha256": "70431be871c2994ee182a331212b941cc56a1d64264f24676c2877779ba51b4e"
  },
  "files": [
    {
      "digest": "sha256:70431be871c2994ee182a331212b941cc56a1d64264f24676c2877779ba51b4e",
      "size": 3218,
      "uri": "skill://local-eigenstyle/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-eigenstyle/flake.lock"
    },
    {
      "digest": "sha256:23cd28d30ec8c1dc36e233483cb52f2719d05c975eff8bc840a6a3fffdfc5bc9",
      "size": 929,
      "uri": "skill://local-eigenstyle/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Operate the eigenstyle MCP server — the Owner's measured writing fingerprint as a tool: check_draft (CLOSE / DRIFTING / OFF-VOICE / UNRELIABLE verdicts with source number/URL accounting), get_exemplars, get_profile, ingest_sample, list_corpus, recompute_fingerprint. Use when scoring a draft against the server (not the Python reference), adding corpus samples with explicit attribution, or previewing a fingerprint recompute. Trigger keywords: eigenstyle, check_draft, ingest_sample, recompute_fingerprint, fingerprint bands, OFF-VOICE, exemplar bank.",
    "name": "local-eigenstyle"
  },
  "uri": "skill://local-eigenstyle/SKILL.md"
}
```
