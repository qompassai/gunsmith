# skill-card: local-domain-checker

Check whether domain names are registered, in batches, using keyless public RDAP registry lookups (stdlib-only Python, no accounts, no API keys). Use when the user asks if a domain is taken or available, wants candidate names checked for a project (for example an NTRanch domain for the Ghost mail lane), or needs a registration snapshot before going to a registrar. Verdicts keep no-record separate from available — a registry with no record is reported as available-per-registry, never as confirmed purchasable.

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
    "skill_md_sha256": "10414644a817481c3b45445b7384441a5de1dd969c3a0ab036a9918544fe195c"
  },
  "files": [
    {
      "digest": "sha256:10414644a817481c3b45445b7384441a5de1dd969c3a0ab036a9918544fe195c",
      "size": 5260,
      "uri": "skill://local-domain-checker/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-domain-checker/flake.lock"
    },
    {
      "digest": "sha256:934b7f0a7d6aeb07c3329200350939213040f16655455a4688eae012b37905bf",
      "size": 967,
      "uri": "skill://local-domain-checker/flake.nix"
    },
    {
      "digest": "sha256:c59e2f36b5b68667aea65f94950e7150319a86b0fcb186baf85ef4cc3ba0a0e6",
      "size": 4470,
      "uri": "skill://local-domain-checker/references/RDAP-NOTES.md"
    },
    {
      "digest": "sha256:841dd7d46d069a80bde356432dbcff4c6a2ee31e1247033ba04ca062398131d0",
      "size": 14950,
      "uri": "skill://local-domain-checker/scripts/check_domains.py"
    },
    {
      "digest": "sha256:e27880536a385cce97b0f3af7e150d1543659fff0171e9496a79954491dcfc36",
      "size": 568,
      "uri": "skill://local-domain-checker/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Check whether domain names are registered, in batches, using keyless public RDAP registry lookups (stdlib-only Python, no accounts, no API keys). Use when the user asks if a domain is taken or available, wants candidate names checked for a project (for example an NTRanch domain for the Ghost mail lane), or needs a registration snapshot before going to a registrar. Verdicts keep no-record separate from available — a registry with no record is reported as available-per-registry, never as confirmed purchasable.",
    "name": "local-domain-checker"
  },
  "uri": "skill://local-domain-checker/SKILL.md"
}
```
