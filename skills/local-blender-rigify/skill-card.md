# skill-card: local-blender-rigify

Rig Blender characters in the Owner's Tiger Style. The production route is parametric: the D-654 builder (build_character.py) authors skeleton and weights by construction from a foundry spec, verified by the A10.1 rotation-from-rest battery and the A10.2 export census. Rigify is a named legacy/special-case route in this skill — meta-rig placement, the bone-roll gate, weight painting, IK/FK conventions — for characters the parametric route does not cover. Use when building or verifying a parametric fleet rig, running the A10 gates, diagnosing a weight-transfer failure, or rigging a special case with Rigify in Blender. Distilled in part from Noggi's beginner Rigify tutorial (YouTube KgAdfoa32IA), with the Blender manual as primary source where the two differ.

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
    "skill_md_sha256": "383ed41cbe18430d49133463f80d4e6c64db53f30deb6c2f977b7e60d62dfde5"
  },
  "files": [
    {
      "digest": "sha256:383ed41cbe18430d49133463f80d4e6c64db53f30deb6c2f977b7e60d62dfde5",
      "size": 36079,
      "uri": "skill://local-blender-rigify/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-blender-rigify/flake.lock"
    },
    {
      "digest": "sha256:cb181b6990e667ef905746bdbbad1bb2c6d8f91c64a80389291b5d1e23b82911",
      "size": 809,
      "uri": "skill://local-blender-rigify/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Rig Blender characters in the Owner's Tiger Style. The production route is parametric: the D-654 builder (build_character.py) authors skeleton and weights by construction from a foundry spec, verified by the A10.1 rotation-from-rest battery and the A10.2 export census. Rigify is a named legacy/special-case route in this skill — meta-rig placement, the bone-roll gate, weight painting, IK/FK conventions — for characters the parametric route does not cover. Use when building or verifying a parametric fleet rig, running the A10 gates, diagnosing a weight-transfer failure, or rigging a special case with Rigify in Blender. Distilled in part from Noggi's beginner Rigify tutorial (YouTube KgAdfoa32IA), with the Blender manual as primary source where the two differ.",
    "name": "local-blender-rigify"
  },
  "uri": "skill://local-blender-rigify/SKILL.md"
}
```
