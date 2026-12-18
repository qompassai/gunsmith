# skill-card: local-art-direction-loop

Iteratively art-direct AI-generated artwork to a keeper: establish style-authority references, chain focused edits from the last accepted version (primo-local Qwen edit route by default; media.generate_image snapshot resumption when the hosted route is used), keep a recorded keeper chain (path + snapshot ID + SHA-256), and present every version phone-readable. Trigger when the Owner asks to create, refine, or iterate on title art, key art, or any generated image.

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
    "skill_md_sha256": "59285a9dc46d4daf67aabd01b2a3b7c2e0d4b435f8a15b095d72a41002fcad42"
  },
  "files": [
    {
      "digest": "sha256:59285a9dc46d4daf67aabd01b2a3b7c2e0d4b435f8a15b095d72a41002fcad42",
      "size": 10881,
      "uri": "skill://local-art-direction-loop/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-art-direction-loop/flake.lock"
    },
    {
      "digest": "sha256:169db5d8e71be43f2b6c700753306b0aefeb9edc9a16b5fa930040cadeec488a",
      "size": 821,
      "uri": "skill://local-art-direction-loop/flake.nix"
    },
    {
      "digest": "sha256:308803529225a98a9dcfbe4c0078dce36519233f54c96f9ce3c1ca4a5ee56243",
      "size": 4998,
      "uri": "skill://local-art-direction-loop/references/local-route-rubric.md"
    },
    {
      "digest": "sha256:d6604ee06ff04c37672c50b4845e4702bceeb00a557080dfdbdabe38bae572c3",
      "size": 587,
      "uri": "skill://local-art-direction-loop/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Iteratively art-direct AI-generated artwork to a keeper: establish style-authority references, chain focused edits from the last accepted version (primo-local Qwen edit route by default; media.generate_image snapshot resumption when the hosted route is used), keep a recorded keeper chain (path + snapshot ID + SHA-256), and present every version phone-readable. Trigger when the Owner asks to create, refine, or iterate on title art, key art, or any generated image.",
    "name": "local-art-direction-loop"
  },
  "uri": "skill://local-art-direction-loop/SKILL.md"
}
```
