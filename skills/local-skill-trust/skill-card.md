# skill-card: local-skill-trust

Record and use skill outcome evidence: verification-strength labels, maturity tiers with Wilson-interval trust, and outcome-ranked skill retrieval (D-1068, from the Zep Agent Skills adaptation pass). Use when finishing a task that used a skill (record the outcome), when choosing between candidate skills (re-rank by verified outcomes), when a learned skill is admitted or promoted (set its evidence block), or when auditing whether frontmatter maturity still matches the recorded evidence.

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
    "skill_md_sha256": "25cbda69f662d24d7b267e4629698d95a0e59542865dc6c5f9e889d871167eb5"
  },
  "files": [
    {
      "digest": "sha256:25cbda69f662d24d7b267e4629698d95a0e59542865dc6c5f9e889d871167eb5",
      "size": 7249,
      "uri": "skill://local-skill-trust/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-skill-trust/flake.lock"
    },
    {
      "digest": "sha256:3988f184d4abb92696b6b230ff8310107faef6ba1160fb5253f8c0be3f131c1c",
      "size": 946,
      "uri": "skill://local-skill-trust/flake.nix"
    },
    {
      "digest": "sha256:023908abbb202c9f4155977fcb238754c2e0ecaa76854af8432395bc1d0caa4c",
      "size": 961376,
      "uri": "skill://local-skill-trust/outcomes.jsonl"
    },
    {
      "digest": "sha256:caeb920dd26cbbe93f4f3a91fa1c4c5ea621fc608b443d55e9b4932623cd3ccd",
      "size": 12562,
      "uri": "skill://local-skill-trust/outcomes.jsonl.bak-20261108-pre-reattribution"
    },
    {
      "digest": "sha256:32da021589531e98a02ece8b73ff03e16847cb2d48fed7d3880db171d7633d89",
      "size": 98303,
      "uri": "skill://local-skill-trust/outcomes.jsonl.bak-20261115"
    },
    {
      "digest": "sha256:d2eff1519d41c97edaf6472d53aa2fe70861f8902a84e24781135b1de90abebf",
      "size": 143553,
      "uri": "skill://local-skill-trust/outcomes.jsonl.bak-20261117-union"
    },
    {
      "digest": "sha256:0ab34b25ae139fad9bb60fd3579a4f2e84638c552e375de2220f1cfd114cc655",
      "size": 5537,
      "uri": "skill://local-skill-trust/references/TWO-PASS-REVIEW.md"
    },
    {
      "digest": "sha256:b6f0484478e807c06ab2504ee666e72b48e0fb089ec0323f95127322fdd2a7b8",
      "size": 1623,
      "uri": "skill://local-skill-trust/references/category-facet.md"
    },
    {
      "digest": "sha256:7cc15895a610f655354d3e425e4119e0721c575714cb6a27e542e89965c755c8",
      "size": 27311,
      "uri": "skill://local-skill-trust/references/skill-categories.json"
    },
    {
      "digest": "sha256:173d7aa463c6a0b6613114784b86655ffd99adfc1b109e0c4e4573d9078adb84",
      "size": 18526,
      "uri": "skill://local-skill-trust/tests/__pycache__/test_skill_trust.cpython-312.pyc"
    },
    {
      "digest": "sha256:98cad01794b19fd65e61d90eaa6cab8f3e50b269c5ac471a53d3283244759507",
      "size": 11023,
      "uri": "skill://local-skill-trust/tests/test_skill_trust.py"
    }
  ],
  "frontmatter": {
    "description": "Record and use skill outcome evidence: verification-strength labels, maturity tiers with Wilson-interval trust, and outcome-ranked skill retrieval (D-1068, from the Zep Agent Skills adaptation pass). Use when finishing a task that used a skill (record the outcome), when choosing between candidate skills (re-rank by verified outcomes), when a learned skill is admitted or promoted (set its evidence block), or when auditing whether frontmatter maturity still matches the recorded evidence.",
    "license": "Apache-2.0",
    "name": "local-skill-trust"
  },
  "uri": "skill://local-skill-trust/SKILL.md"
}
```
