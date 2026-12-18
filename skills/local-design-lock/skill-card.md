# skill-card: local-design-lock

Direction-before-code for estate UI surfaces (Slint apps, qompass.ai web, editor surfaces): classify the surface, set bounded design parameters, write the surface's DESIGN.md lock (token layers, motion allowances, Locked and Rejected sections) before implementation, and gate the build against the lock. Use when starting a new screen/surface, redesigning one, or when a UI task has no declared tokens or direction. Adapted clean-room from the ad-design-engine gate pipeline and MAX-DESIGN token-layer method (design-skills review, 2026-12-09).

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
    "skill_md_sha256": "f44d63ba3694186398e118ec2039e80dd84deb92edd781cba69a843e75f0216a"
  },
  "files": [
    {
      "digest": "sha256:f44d63ba3694186398e118ec2039e80dd84deb92edd781cba69a843e75f0216a",
      "size": 5359,
      "uri": "skill://local-design-lock/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-design-lock/flake.lock"
    },
    {
      "digest": "sha256:b6f53b424db2d25f551fa4a41835b902fa50cab9d477e6dc7b99a495fb2b12e3",
      "size": 800,
      "uri": "skill://local-design-lock/flake.nix"
    },
    {
      "digest": "sha256:c68ce01386e62ccb7af399b866cb4a2aa795d551b893dd6422175e50ec438783",
      "size": 1943,
      "uri": "skill://local-design-lock/references/lock-format.md"
    },
    {
      "digest": "sha256:f021c69614108a5a337c730134ef381ace03197d485a90732e1600ed5ddfa078",
      "size": 1334,
      "uri": "skill://local-design-lock/references/parameters.md"
    }
  ],
  "frontmatter": {
    "description": "Direction-before-code for estate UI surfaces (Slint apps, qompass.ai web, editor surfaces): classify the surface, set bounded design parameters, write the surface's DESIGN.md lock (token layers, motion allowances, Locked and Rejected sections) before implementation, and gate the build against the lock. Use when starting a new screen/surface, redesigning one, or when a UI task has no declared tokens or direction. Adapted clean-room from the ad-design-engine gate pipeline and MAX-DESIGN token-layer method (design-skills review, 2026-12-09).",
    "name": "local-design-lock"
  },
  "uri": "skill://local-design-lock/SKILL.md"
}
```
