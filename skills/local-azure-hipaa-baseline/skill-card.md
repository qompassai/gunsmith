# skill-card: local-azure-hipaa-baseline

Verify an Azure tenant against the HIPAA baseline, service by service: BAA in-scope verification, Azure SQL (Serverless), Blob Storage, Functions (Flex Consumption), VPN Gateway, Key Vault, resource-group governance with Azure Policy and Defender for Cloud, and the web front end (App Service / Static Web Apps). Use when baselining a tenant, preparing SRA evidence, reviewing a new Azure service before it touches ePHI, or running the monthly monitoring report. Companion to bacchetta curriculum Module 05.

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
    "skill_md_sha256": "cafd3d95db833771c7fca6a0a1d00a833cbf0a5b72a423ca09a7b98818ac1127"
  },
  "files": [
    {
      "digest": "sha256:cafd3d95db833771c7fca6a0a1d00a833cbf0a5b72a423ca09a7b98818ac1127",
      "size": 5823,
      "uri": "skill://local-azure-hipaa-baseline/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-azure-hipaa-baseline/flake.lock"
    },
    {
      "digest": "sha256:d7c8840ba80d56a4d8a560d20717258781fc433055c6586ac9ba1b38969ddb8c",
      "size": 827,
      "uri": "skill://local-azure-hipaa-baseline/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Verify an Azure tenant against the HIPAA baseline, service by service: BAA in-scope verification, Azure SQL (Serverless), Blob Storage, Functions (Flex Consumption), VPN Gateway, Key Vault, resource-group governance with Azure Policy and Defender for Cloud, and the web front end (App Service / Static Web Apps). Use when baselining a tenant, preparing SRA evidence, reviewing a new Azure service before it touches ePHI, or running the monthly monitoring report. Companion to bacchetta curriculum Module 05.",
    "name": "local-azure-hipaa-baseline"
  },
  "uri": "skill://local-azure-hipaa-baseline/SKILL.md"
}
```
