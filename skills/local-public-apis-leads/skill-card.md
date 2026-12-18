# skill-card: local-public-apis-leads

Amendment to the custom_connector_setup skill: when sourcing a service to connect, query the marcelscruz/public-apis index live (db/resources.json) as a lead source via scripts/public_apis_leads.py. Results are UNVERIFIED leads only — the index validates format and link reachability, and records no licence, pricing, rate limits, or terms; verify all of those from the provider's own pages before building anything. The index is never ingested or vendored.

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
    "skill_md_sha256": "4d7afd69bbda51311c43654d10b5929643f1ca96ad9349848d3eba55920fe6e4"
  },
  "files": [
    {
      "digest": "sha256:4d7afd69bbda51311c43654d10b5929643f1ca96ad9349848d3eba55920fe6e4",
      "size": 4129,
      "uri": "skill://local-public-apis-leads/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-public-apis-leads/flake.lock"
    },
    {
      "digest": "sha256:a57fd0f135b3c7815924b974fa6b989842474585ed92d00e63d707d0d29d27ae",
      "size": 961,
      "uri": "skill://local-public-apis-leads/flake.nix"
    },
    {
      "digest": "sha256:f6a3d1f6481ebace336bc89e07c7636122eb472cda9f230ff4607556ef58b185",
      "size": 5755,
      "uri": "skill://local-public-apis-leads/scripts/__pycache__/public_apis_leads.cpython-312.pyc"
    },
    {
      "digest": "sha256:e130a21c5f8b1cc30b1563d7daef7dc798037a7e339b2de976cc0c54f86bcade",
      "size": 3904,
      "uri": "skill://local-public-apis-leads/scripts/public_apis_leads.py"
    },
    {
      "digest": "sha256:9445401e15f210d3f08b88f43aec74d600bdf82872e38c7e0b25c32c6361718d",
      "size": 770,
      "uri": "skill://local-public-apis-leads/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Amendment to the custom_connector_setup skill: when sourcing a service to connect, query the marcelscruz/public-apis index live (db/resources.json) as a lead source via scripts/public_apis_leads.py. Results are UNVERIFIED leads only — the index validates format and link reachability, and records no licence, pricing, rate limits, or terms; verify all of those from the provider's own pages before building anything. The index is never ingested or vendored.",
    "name": "local-public-apis-leads"
  },
  "uri": "skill://local-public-apis-leads/SKILL.md"
}
```
