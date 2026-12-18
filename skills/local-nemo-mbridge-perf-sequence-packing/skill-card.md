# skill-card: local-nemo-mbridge-perf-sequence-packing

Pack multiple short sequences into single training examples to remove padding waste — with correct attention separation (position ids / attention boundaries), a measured padding-waste baseline, and a correctness check that packing did not change the model's answers. Use for LLM/VLM fine-tuning where sequences vary widely in length.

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
      "flake": "absent",
      "lock": "absent",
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
    "skill_md_sha256": "d8c3e00aa139d3dfaf1e08aba0c53017c308b1df856fa22eebc20cef35d83801"
  },
  "files": [
    {
      "digest": "sha256:d8c3e00aa139d3dfaf1e08aba0c53017c308b1df856fa22eebc20cef35d83801",
      "size": 2408,
      "uri": "skill://local-nemo-mbridge-perf-sequence-packing/SKILL.md"
    }
  ],
  "frontmatter": {
    "description": "Pack multiple short sequences into single training examples to remove padding waste — with correct attention separation (position ids / attention boundaries), a measured padding-waste baseline, and a correctness check that packing did not change the model's answers. Use for LLM/VLM fine-tuning where sequences vary widely in length.",
    "name": "local-nemo-mbridge-perf-sequence-packing"
  },
  "uri": "skill://local-nemo-mbridge-perf-sequence-packing/SKILL.md"
}
```
