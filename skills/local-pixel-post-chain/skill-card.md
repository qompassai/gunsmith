# skill-card: local-pixel-post-chain

Specify a 2D/pixel post-processing chain as event-driven data for the estate's 2D render surfaces: shockwave ripples with a ripple history buffer, lens bends, chromatic aberration with event kicks, bloom from a bright pass plus an emissive layer, a light map for pixel art, heat haze, wet-floor shimmer, dithered fog and effect alpha, and a closing grade/vignette/grain/flash/fade stage — every effect kicked by named events and decayed in a fixed-step deterministic loop. Trigger when the Owner asks for post processing on a 2D or pixel-art surface, a ripple or distortion on hit or selection, bloom or a light map for pixel art, heat haze, wet-floor shimmer, dithered fog, or wants a scene's post effects written down as a record instead of tuned live in a renderer.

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
    "skill_md_sha256": "6634b3f62204a67f7508b91b31296998026baee79a425a2075b249bc4b9591b6"
  },
  "files": [
    {
      "digest": "sha256:6634b3f62204a67f7508b91b31296998026baee79a425a2075b249bc4b9591b6",
      "size": 24439,
      "uri": "skill://local-pixel-post-chain/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-pixel-post-chain/flake.lock"
    },
    {
      "digest": "sha256:9ac70084d5b100bed7323a9f79cf3683d24bb93e8d624565b54c8fa2e3fbe6e3",
      "size": 815,
      "uri": "skill://local-pixel-post-chain/flake.nix"
    },
    {
      "digest": "sha256:dcbf894aece4ce071c3f5854a7ff57ef34cafc9710f3e72425931ed896e27871",
      "size": 907,
      "uri": "skill://local-pixel-post-chain/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Specify a 2D/pixel post-processing chain as event-driven data for the estate's 2D render surfaces: shockwave ripples with a ripple history buffer, lens bends, chromatic aberration with event kicks, bloom from a bright pass plus an emissive layer, a light map for pixel art, heat haze, wet-floor shimmer, dithered fog and effect alpha, and a closing grade/vignette/grain/flash/fade stage — every effect kicked by named events and decayed in a fixed-step deterministic loop. Trigger when the Owner asks for post processing on a 2D or pixel-art surface, a ripple or distortion on hit or selection, bloom or a light map for pixel art, heat haze, wet-floor shimmer, dithered fog, or wants a scene's post effects written down as a record instead of tuned live in a renderer.",
    "name": "local-pixel-post-chain"
  },
  "uri": "skill://local-pixel-post-chain/SKILL.md"
}
```
