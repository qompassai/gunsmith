# skill-card: local-agent-authority-record

Write down what an agent may do without asking: one act, one target, who approved it, until when, how often, on what evidence, and how it is taken back. Ships a record format and a checker that answers allow or refuse. Use when an agent needs a standing or one-time permission, when deciding whether it has earned more freedom, or when reviewing who may do what. Not for choosing the safety layers around agents (local-agent-guardrails), the visible boundary an agent shows (local-boundary-card) or past performance (local-skill-trust).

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
    "skill_md_sha256": "552c274d289bd0d3c7a72d3e72f7d88292e4a19a738beb334cd4653a1fd128f9"
  },
  "files": [
    {
      "digest": "sha256:552c274d289bd0d3c7a72d3e72f7d88292e4a19a738beb334cd4653a1fd128f9",
      "size": 4127,
      "uri": "skill://local-agent-authority-record/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-agent-authority-record/flake.lock"
    },
    {
      "digest": "sha256:090b9b293b275922065fb9e9856721d2922e353d61e4507d0c80037458efc864",
      "size": 1000,
      "uri": "skill://local-agent-authority-record/flake.nix"
    },
    {
      "digest": "sha256:53975fb6cb8e4a43c47ca4ab5b49af204eee908d4f12a9efc38c9b24a4d7c9d2",
      "size": 978,
      "uri": "skill://local-agent-authority-record/references/CENSUS.md"
    },
    {
      "digest": "sha256:622a8e6022165fdac315eb3c087ebeb74feeaba73acb6daabc94a6ce2ffb876c",
      "size": 4663,
      "uri": "skill://local-agent-authority-record/scripts/authority.py"
    },
    {
      "digest": "sha256:10c9709c5f195f2da8fc8bab37d76869dd1abb4fc283ad56d10943e631eed302",
      "size": 497,
      "uri": "skill://local-agent-authority-record/templates/authority.json"
    },
    {
      "digest": "sha256:37f6723702635e66bd62c3ab5bf6d626a022414b9a6e0b9ca27c35d73c179ce6",
      "size": 2767,
      "uri": "skill://local-agent-authority-record/tests/test_authority.py"
    }
  ],
  "frontmatter": {
    "description": "Write down what an agent may do without asking: one act, one target, who approved it, until when, how often, on what evidence, and how it is taken back. Ships a record format and a checker that answers allow or refuse. Use when an agent needs a standing or one-time permission, when deciding whether it has earned more freedom, or when reviewing who may do what. Not for choosing the safety layers around agents (local-agent-guardrails), the visible boundary an agent shows (local-boundary-card) or past performance (local-skill-trust).",
    "license": "Apache-2.0",
    "name": "local-agent-authority-record"
  },
  "uri": "skill://local-agent-authority-record/SKILL.md"
}
```
