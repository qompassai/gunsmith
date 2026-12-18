# skill-card: local-bunker

Work with bunker, the estate's Nix binary cache with post-quantum hybrid signing, from its landing state: the triple-sign law (Ed25519 compatibility arm, advertised hybrid Ed25519+ML-DSA identity, SPHINCS+ third arm), the classical_public_key rule for stock-Nix consumers, file-based key custody, and the /opt install (INSTALLED 2026-12-08: the four binaries from b21a678 plus bunker-mcp, 7 tools, from bb83388; an 8th tool, artifact_prune, is built and gated on its branch with its /opt refresh following). Use when a lane touches bunker caches, signing, custody, the bunker MCP face, or the /opt install. Trigger keywords: bunker, bunkerd, bunkeradm, bunker-proxy, triple-sign, classical_public_key, narinfo, hybrid signing, SPHINCS.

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
    "skill_md_sha256": "c92018a3c24f3ccfbc3182f31878d4bf91d8f470e2f88a62c0c9d821afb6f6c5"
  },
  "files": [
    {
      "digest": "sha256:c92018a3c24f3ccfbc3182f31878d4bf91d8f470e2f88a62c0c9d821afb6f6c5",
      "size": 2975,
      "uri": "skill://local-bunker/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-bunker/flake.lock"
    },
    {
      "digest": "sha256:a1d4beb5ed61b7355279d9315541b3e2e0e2cd2383bf33650ec1a8faa3795edf",
      "size": 896,
      "uri": "skill://local-bunker/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Work with bunker, the estate's Nix binary cache with post-quantum hybrid signing, from its landing state: the triple-sign law (Ed25519 compatibility arm, advertised hybrid Ed25519+ML-DSA identity, SPHINCS+ third arm), the classical_public_key rule for stock-Nix consumers, file-based key custody, and the /opt install (INSTALLED 2026-12-08: the four binaries from b21a678 plus bunker-mcp, 7 tools, from bb83388; an 8th tool, artifact_prune, is built and gated on its branch with its /opt refresh following). Use when a lane touches bunker caches, signing, custody, the bunker MCP face, or the /opt install. Trigger keywords: bunker, bunkerd, bunkeradm, bunker-proxy, triple-sign, classical_public_key, narinfo, hybrid signing, SPHINCS.",
    "name": "local-bunker"
  },
  "uri": "skill://local-bunker/SKILL.md"
}
```
