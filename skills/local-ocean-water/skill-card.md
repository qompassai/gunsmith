# skill-card: local-ocean-water

Open-ocean water for estate 3D scenes: a deep-water Gerstner spectrum (ocean-spec/1) shaded per pixel from its analytic derivatives, each wave faded at its own pixel footprint, Jacobian crest foam, Fresnel sky reflection plus a half-resolution planar pass, HDR sun glitter, subsurface crest light, Kelvin wakes and buoyancy queries that invert the same spectrum the renderer draws — plus the sheltered-water (harbour) variant: depth-aware planar reflections, rain rings, four-probe hull flotation and turn-following wake trails. Use when a torogao/lumen scene, WebGL/WebGPU output, or verdict still needs a sea, a horizon, a harbour, boats that float, or water that stays sharp from 2 m above the waves to the horizon. Trigger keywords: ocean, Gerstner, sea state, foam, wake, buoyancy, harbour water, planar reflection.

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
    "skill_md_sha256": "8efcc59e28ab3de84ed4439ae7df45e832ac4c33250c33a5bea0cab73ab664b7"
  },
  "files": [
    {
      "digest": "sha256:8efcc59e28ab3de84ed4439ae7df45e832ac4c33250c33a5bea0cab73ab664b7",
      "size": 11227,
      "uri": "skill://local-ocean-water/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-ocean-water/flake.lock"
    },
    {
      "digest": "sha256:55730bd50f028a3bcc132f37891a3aa6bf794e706b655a0046a8b538b7bbce0a",
      "size": 800,
      "uri": "skill://local-ocean-water/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Open-ocean water for estate 3D scenes: a deep-water Gerstner spectrum (ocean-spec/1) shaded per pixel from its analytic derivatives, each wave faded at its own pixel footprint, Jacobian crest foam, Fresnel sky reflection plus a half-resolution planar pass, HDR sun glitter, subsurface crest light, Kelvin wakes and buoyancy queries that invert the same spectrum the renderer draws — plus the sheltered-water (harbour) variant: depth-aware planar reflections, rain rings, four-probe hull flotation and turn-following wake trails. Use when a torogao/lumen scene, WebGL/WebGPU output, or verdict still needs a sea, a horizon, a harbour, boats that float, or water that stays sharp from 2 m above the waves to the horizon. Trigger keywords: ocean, Gerstner, sea state, foam, wake, buoyancy, harbour water, planar reflection.",
    "name": "local-ocean-water"
  },
  "uri": "skill://local-ocean-water/SKILL.md"
}
```
