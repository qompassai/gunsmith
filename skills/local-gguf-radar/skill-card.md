# skill-card: local-gguf-radar

Run gguf-radar, the estate's GGUF intake scanner, from its /opt install: scan/compare-template/sanitize, the exit-code contract (0 pass, 2 block, 1 unreadable-block), and the intake law (every GGUF is scanned BEFORE first load; FAIL blocks loading, serving, and agent use; quarantine by MOVE, never delete on scan authority). Use when a GGUF artefact enters the estate, when a scan verdict needs citing, or when checking the scanner's own version and control hashes. Trigger keywords: gguf-radar, GGUF scan, intake gate, quarantine, sanitize, scan --no-color.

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
    "skill_md_sha256": "e97c575646d5c56e84725cad68dc1f3e2e6ac65527ec42858e704e866568986a"
  },
  "files": [
    {
      "digest": "sha256:e97c575646d5c56e84725cad68dc1f3e2e6ac65527ec42858e704e866568986a",
      "size": 2040,
      "uri": "skill://local-gguf-radar/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-gguf-radar/flake.lock"
    },
    {
      "digest": "sha256:a323a1f774283a3c43e67585d4972469a27ce77da15d191f05d27d5399ef839d",
      "size": 923,
      "uri": "skill://local-gguf-radar/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Run gguf-radar, the estate's GGUF intake scanner, from its /opt install: scan/compare-template/sanitize, the exit-code contract (0 pass, 2 block, 1 unreadable-block), and the intake law (every GGUF is scanned BEFORE first load; FAIL blocks loading, serving, and agent use; quarantine by MOVE, never delete on scan authority). Use when a GGUF artefact enters the estate, when a scan verdict needs citing, or when checking the scanner's own version and control hashes. Trigger keywords: gguf-radar, GGUF scan, intake gate, quarantine, sanitize, scan --no-color.",
    "name": "local-gguf-radar"
  },
  "uri": "skill://local-gguf-radar/SKILL.md"
}
```
