# skill-card: local-img2video-pipeline

Produce short anime-style clips the way Sky's "Zucker Wars" was made: styled stills first, image-to-video second, disciplined finishing third, across paid APIs, free tiers, and local models, with the provider chosen per shot instead of by habit.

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
    "skill_md_sha256": "e98fb9daaf539bb3ea0f37baf72d4bd55e8492cd4ca5971b7aa66f0b3486d402"
  },
  "files": [
    {
      "digest": "sha256:9e3a60f1e6ec4ae60215c11d54b171392745ec25e9dded433d5bd921363af316",
      "size": 35,
      "uri": "skill://local-img2video-pipeline/.ruff_cache/.gitignore"
    },
    {
      "digest": "sha256:83b6e0a2807d2bea662318e52b70a20b0826487dd0de88561b533538587b36b6",
      "size": 524,
      "uri": "skill://local-img2video-pipeline/.ruff_cache/0.16.8/2806258658592002281"
    },
    {
      "digest": "sha256:5953156d7e0c564a427251316eaf26f8870e6483ae2197f916b630e4f93e31ae",
      "size": 43,
      "uri": "skill://local-img2video-pipeline/.ruff_cache/CACHEDIR.TAG"
    },
    {
      "digest": "sha256:e98fb9daaf539bb3ea0f37baf72d4bd55e8492cd4ca5971b7aa66f0b3486d402",
      "size": 9946,
      "uri": "skill://local-img2video-pipeline/SKILL.md"
    },
    {
      "digest": "sha256:2df34cf440f77566e3aec4a62b07481d576f00bd91fba0f5368f05ae1aba5958",
      "size": 7484,
      "uri": "skill://local-img2video-pipeline/bin/assemble_clips.py"
    },
    {
      "digest": "sha256:de5eab25f1566391a20ade99fbce0efd32a8db083421e5aca83aa765cdefcbf5",
      "size": 6213,
      "uri": "skill://local-img2video-pipeline/bin/fal_img2video.py"
    },
    {
      "digest": "sha256:64b244eeab23b995065ae51ec4959f8424257c13008d6bd134691588299e6b81",
      "size": 10065,
      "uri": "skill://local-img2video-pipeline/bin/i2v_common.py"
    },
    {
      "digest": "sha256:45d78c34c83b83f9e17a82c9a501fc684194cbc6f56308a837a45b1db23bda49",
      "size": 6377,
      "uri": "skill://local-img2video-pipeline/bin/local_i2v.py"
    },
    {
      "digest": "sha256:4065bddc576f2ff348b9ea2df0acec6498c80120db7af19f11d29599b56459b4",
      "size": 5801,
      "uri": "skill://local-img2video-pipeline/bin/minimax_img2video.py"
    },
    {
      "digest": "sha256:deb7aa97e4dbcb2fd4343fbff092f6f21a072a8acd5d551d3c2f006947a7ca08",
      "size": 2995,
      "uri": "skill://local-img2video-pipeline/bin/pollinations_still.py"
    },
    {
      "digest": "sha256:e0f7150067d33ff751789d213abe178256429b0d819651baeeec6ab05e01980a",
      "size": 4883,
      "uri": "skill://local-img2video-pipeline/bin/runway_img2video.py"
    },
    {
      "digest": "sha256:c79ae693236212a4d5e19023c747f0e1071faca6289fc35b1eddc3c4982b8cfc",
      "size": 8145,
      "uri": "skill://local-img2video-pipeline/bin/xai_imagine.py"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-img2video-pipeline/flake.lock"
    },
    {
      "digest": "sha256:2681c96a6672498c5bd1bf3fde409684d020d0c1e9f44471833288ff3aa810c6",
      "size": 1237,
      "uri": "skill://local-img2video-pipeline/flake.nix"
    },
    {
      "digest": "sha256:711fa1e3854119225d3a1790fe6ba6c9e92a05ba785c70f21437c76173994dc3",
      "size": 252,
      "uri": "skill://local-img2video-pipeline/pyproject.toml"
    },
    {
      "digest": "sha256:45e9ffb9fa9eb4aa19bebc83fe0d9eb98aeb60554ca7a75268ac303d6f1c6489",
      "size": 1371,
      "uri": "skill://local-img2video-pipeline/references/backlog.md"
    },
    {
      "digest": "sha256:1917e52d0869d7aa73a223da2a2236c5d210300ad900d62a295a859a5f4a0b79",
      "size": 5835,
      "uri": "skill://local-img2video-pipeline/references/cost-ledger.md"
    },
    {
      "digest": "sha256:b18d2915f55ec4e86f4212cf779444b90c6b495391b9611286fc64bb26d33e8e",
      "size": 8014,
      "uri": "skill://local-img2video-pipeline/references/local-models.md"
    },
    {
      "digest": "sha256:fae6fbbdc9333109e360ccc26a7b17b7e60b67e601e52ef00d35c9fd4dbaf542",
      "size": 6290,
      "uri": "skill://local-img2video-pipeline/references/prompt-style-library.md"
    },
    {
      "digest": "sha256:b5b4f9682ca8d21001c1a837d79283d94b90cba476036a6b421e06967af7661d",
      "size": 4714,
      "uri": "skill://local-img2video-pipeline/references/provider-matrix.md"
    },
    {
      "digest": "sha256:580379545096b6a1a2b4345a01d2332020212f3a58e6b03104c344b2cb3799fb",
      "size": 1029,
      "uri": "skill://local-img2video-pipeline/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Produce short anime-style clips the way Sky's \"Zucker Wars\" was made: styled stills first, image-to-video second, disciplined finishing third, across paid APIs, free tiers, and local models, with the provider chosen per shot instead of by habit.",
    "name": "local-img2video-pipeline"
  },
  "uri": "skill://local-img2video-pipeline/SKILL.md"
}
```
