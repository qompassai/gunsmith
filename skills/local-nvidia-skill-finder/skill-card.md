# skill-card: local-nvidia-skill-finder

Find the right skill for an NVIDIA-domain task (CUDA, GPU kernels, serving, training, Jetson, Omniverse, RAPIDS, cuOpt, TensorRT, DeepStream) — searches the estate's installed skills first, then the pinned NVIDIA reference library, and returns ranked recommendations with review verdicts and safety flags. Recommend-only: never installs, never fetches the live catalog, never adapts on its own. Use when a task touches an NVIDIA product area and a skill might already cover it, or when asked "is there a skill for X" in an NVIDIA domain.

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
    "skill_md_sha256": "3172608ddc574e3f485f311752b224e40dd666bc1cc011680f5591d9fe4a5f0d"
  },
  "files": [
    {
      "digest": "sha256:3172608ddc574e3f485f311752b224e40dd666bc1cc011680f5591d9fe4a5f0d",
      "size": 4558,
      "uri": "skill://local-nvidia-skill-finder/SKILL.md"
    }
  ],
  "frontmatter": {
    "description": "Find the right skill for an NVIDIA-domain task (CUDA, GPU kernels, serving, training, Jetson, Omniverse, RAPIDS, cuOpt, TensorRT, DeepStream) — searches the estate's installed skills first, then the pinned NVIDIA reference library, and returns ranked recommendations with review verdicts and safety flags. Recommend-only: never installs, never fetches the live catalog, never adapts on its own. Use when a task touches an NVIDIA product area and a skill might already cover it, or when asked \"is there a skill for X\" in an NVIDIA domain.",
    "name": "local-nvidia-skill-finder"
  },
  "uri": "skill://local-nvidia-skill-finder/SKILL.md"
}
```
