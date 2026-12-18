# skill-card: local-wstg-checklist

Run an application-security testing pass over the estate's own network-facing surfaces (phlow's MCP/A2A faces, rose's gRPC face, the MCP server fleet), scoped from a pinned OWASP WSTG ID index: estate applicability map, estate-authored RPC/tool-call procedure deltas for APIT + ATHZ, and versioned WSTG citations as finding labels (incl. the buccaneer/HackerOne reporting taxonomy). Use when scoping or running a WSTG-anchored pass, labelling an application-security finding, or checking whether a WSTG category applies to an estate surface. Upstream WSTG prose is CC BY-SA 4.0 and is never vendored here -- IDs, titles, and citations only; procedure text is estate-authored or linked.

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
    "skill_md_sha256": "45cafa991d9f8f918f22e543e875ad9ff55f589d4a3fb948ab170186dd687372"
  },
  "files": [
    {
      "digest": "sha256:45cafa991d9f8f918f22e543e875ad9ff55f589d4a3fb948ab170186dd687372",
      "size": 10727,
      "uri": "skill://local-wstg-checklist/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-wstg-checklist/flake.lock"
    },
    {
      "digest": "sha256:1e5ab2778a6ccd42300ee8c4a1ed490936c823a37a7f57230a4d109e9a135a68",
      "size": 977,
      "uri": "skill://local-wstg-checklist/flake.nix"
    },
    {
      "digest": "sha256:d040c003726e6b157582648d2cdcd23b6ec79d85d6f51f2b664cb44fd451a7f2",
      "size": 12450,
      "uri": "skill://local-wstg-checklist/references/applicability-map.md"
    },
    {
      "digest": "sha256:edef95e695e534fe2c8330deff59ad7c095fbc659ca0fce64b282f3c93aa3a11",
      "size": 46156,
      "uri": "skill://local-wstg-checklist/references/index.json"
    },
    {
      "digest": "sha256:8582bfa913b8e6eb372973dffc49cf7c12dc943f4cc7114aee22233fd6e82074",
      "size": 12249,
      "uri": "skill://local-wstg-checklist/references/index.md"
    },
    {
      "digest": "sha256:9d75351a2abbed041f77988f9bc8d4a3f26ea55edda19ecb35895da231b8d2cd",
      "size": 16719,
      "uri": "skill://local-wstg-checklist/references/rpc-deltas.md"
    },
    {
      "digest": "sha256:673ddf6a39221731d5c98cdc842b68a1e392f8069fefddb15ecc658b070e5872",
      "size": 8098,
      "uri": "skill://local-wstg-checklist/scripts/build_index.py"
    },
    {
      "digest": "sha256:edbde26853a78c31cf14a398a1735bfe765bc6f5029a70b5767fb060eabc3fa7",
      "size": 6088,
      "uri": "skill://local-wstg-checklist/scripts/prose_scan.py"
    }
  ],
  "frontmatter": {
    "description": "Run an application-security testing pass over the estate's own network-facing surfaces (phlow's MCP/A2A faces, rose's gRPC face, the MCP server fleet), scoped from a pinned OWASP WSTG ID index: estate applicability map, estate-authored RPC/tool-call procedure deltas for APIT + ATHZ, and versioned WSTG citations as finding labels (incl. the buccaneer/HackerOne reporting taxonomy). Use when scoping or running a WSTG-anchored pass, labelling an application-security finding, or checking whether a WSTG category applies to an estate surface. Upstream WSTG prose is CC BY-SA 4.0 and is never vendored here -- IDs, titles, and citations only; procedure text is estate-authored or linked.",
    "name": "local-wstg-checklist"
  },
  "uri": "skill://local-wstg-checklist/SKILL.md"
}
```
