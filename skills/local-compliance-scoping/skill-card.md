# skill-card: local-compliance-scoping

Work out which laws and standards apply to a product or service before doing any of them: GDPR, CCPA, the EU Cyber Resilience and AI Acts, NIS2, PCI DSS, SOC 2, ISO 27001 and 42001, NIST CSF and 800-171, CMMC, FedRAMP. Ships a dated question list with official sources and a checker for the answers. Use when a customer asks "are you compliant", when entering a market, or when planning an audit. Not for doing the HIPAA analysis (local-hipaa-risk-assessment), state health and sector laws (local-sector-overlays), audit dates (local-audit-calendar) or testing an app's security (local-asvs-review).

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
    "skill_md_sha256": "b186b80aaa2cf416c61e3a3f4744d005b995557120df4518618f040937cba78d"
  },
  "files": [
    {
      "digest": "sha256:b186b80aaa2cf416c61e3a3f4744d005b995557120df4518618f040937cba78d",
      "size": 4390,
      "uri": "skill://local-compliance-scoping/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-compliance-scoping/flake.lock"
    },
    {
      "digest": "sha256:43df99ec0ad94793d9e22c4384d206b8b06f7f445ab58c73e3f64484cc0e2301",
      "size": 990,
      "uri": "skill://local-compliance-scoping/flake.nix"
    },
    {
      "digest": "sha256:ab0791ae7d2ee004cc3ac23ce3b432af158b72906956063dd908b93eb000ca7e",
      "size": 3444,
      "uri": "skill://local-compliance-scoping/references/CENSUS.md"
    },
    {
      "digest": "sha256:2db28ddbddea68c6fe0cdb1cffabe7b46f295adf36777a8f1604ce44c326832f",
      "size": 10248,
      "uri": "skill://local-compliance-scoping/references/instruments.json"
    },
    {
      "digest": "sha256:d1a1b35207c2b95fb388e72693173b1e8c191fb97426e1f1a53cc3c0282b270f",
      "size": 4097,
      "uri": "skill://local-compliance-scoping/scripts/check_scope.py"
    },
    {
      "digest": "sha256:824db434dbf3a906e8a1644a98940a866aaedb12b41c760b713bff58228aa68b",
      "size": 4675,
      "uri": "skill://local-compliance-scoping/templates/scope.json"
    },
    {
      "digest": "sha256:e296f99823d0a13590f91d11a59ba1e92631408237e9660378a297235306e63b",
      "size": 3065,
      "uri": "skill://local-compliance-scoping/tests/test_check_scope.py"
    }
  ],
  "frontmatter": {
    "description": "Work out which laws and standards apply to a product or service before doing any of them: GDPR, CCPA, the EU Cyber Resilience and AI Acts, NIS2, PCI DSS, SOC 2, ISO 27001 and 42001, NIST CSF and 800-171, CMMC, FedRAMP. Ships a dated question list with official sources and a checker for the answers. Use when a customer asks \"are you compliant\", when entering a market, or when planning an audit. Not for doing the HIPAA analysis (local-hipaa-risk-assessment), state health and sector laws (local-sector-overlays), audit dates (local-audit-calendar) or testing an app's security (local-asvs-review).",
    "license": "Apache-2.0",
    "name": "local-compliance-scoping"
  },
  "uri": "skill://local-compliance-scoping/SKILL.md"
}
```
