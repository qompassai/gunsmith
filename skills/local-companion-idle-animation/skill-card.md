# skill-card: local-companion-idle-animation

Generate and gate 12-frame idle animation strips for game companions: discipline-specific story arcs (fiber meter, tone test, Wi-Fi signal story, RJ45 crimp), the two-halves generation method, prop-persistence wording, strip splitting, GIF assembly, and README deployment. A strip passes only if posture AND expression visibly change (the Séraphine standard). Trigger when the Owner wants companion idle animations, new idle strips, or new GIFs for the README. For the full character-art pipeline (governance, portraits, face sets, expression portraits), see the character-art-production skill.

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
    "skill_md_sha256": "93b1c69b7a78ff1ccd3caa0e084c4981582fb09e88c1e01ecd7523d7a1dc9ff5"
  },
  "files": [
    {
      "digest": "sha256:93b1c69b7a78ff1ccd3caa0e084c4981582fb09e88c1e01ecd7523d7a1dc9ff5",
      "size": 13442,
      "uri": "skill://local-companion-idle-animation/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-companion-idle-animation/flake.lock"
    },
    {
      "digest": "sha256:a4f12874dc0461a153ef6301a4b751b3c161c5bdd77a0bfa531da2bd399d7916",
      "size": 1009,
      "uri": "skill://local-companion-idle-animation/flake.nix"
    },
    {
      "digest": "sha256:3f7413df9d9a050c7b20c47957ef4f454f44df77ef980c6a9979d98f7cda47b6",
      "size": 826,
      "uri": "skill://local-companion-idle-animation/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Generate and gate 12-frame idle animation strips for game companions: discipline-specific story arcs (fiber meter, tone test, Wi-Fi signal story, RJ45 crimp), the two-halves generation method, prop-persistence wording, strip splitting, GIF assembly, and README deployment. A strip passes only if posture AND expression visibly change (the Séraphine standard). Trigger when the Owner wants companion idle animations, new idle strips, or new GIFs for the README. For the full character-art pipeline (governance, portraits, face sets, expression portraits), see the character-art-production skill.",
    "name": "local-companion-idle-animation"
  },
  "uri": "skill://local-companion-idle-animation/SKILL.md"
}
```
