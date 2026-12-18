# skill-card: local-weighted-mesh-puppet

Author animation in the weighted-mesh 2D skeletal puppet grammar — the Spine-class portrait/dialogue puppet: every body piece a separate weighted mesh on one atlas page, expression as pre-drawn face part-sets swapped over a shared base, the idle as one strict commensurate cycle of small rotations distributed across the body chain plus per-bone breathing scale, blinks baked as eye-bone scale pulses into the long idle only, and reactions as named animations over the same body cycle — on the estate route with grammar-timed face transitions, not a t=0 swap (see §5). Reference implementation measured from Elven Watcher's Elf_Queen (Spine 4.1, 122 bones). Use when building or animating a 2D puppet character for dialogue/portrait scenes in SFW or NSFW workflows, and when mapping this grammar onto torogao's puppet route, torogao-motion-clip/2, and torogao-facecurves/1. Trigger keywords: weighted-mesh puppet, Spine-class puppet, portrait puppet, dialogue puppet, part-set face, baked blink, attachment swap.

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
    "skill_md_sha256": "84f4bec86844a6b40fe9f99a41bd9ecbc0ff8b15ba86e1f0eff19473c36c2b65"
  },
  "files": [
    {
      "digest": "sha256:84f4bec86844a6b40fe9f99a41bd9ecbc0ff8b15ba86e1f0eff19473c36c2b65",
      "size": 24362,
      "uri": "skill://local-weighted-mesh-puppet/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-weighted-mesh-puppet/flake.lock"
    },
    {
      "digest": "sha256:3fc57a47a5d7ad46b834ea97460db6bb1533e838b5b7fd63bed1a1336dfe5e27",
      "size": 827,
      "uri": "skill://local-weighted-mesh-puppet/flake.nix"
    },
    {
      "digest": "sha256:9ab7598f00ee2b68199d7aa53cc51cfd5638a56c939bb6a8ab9b9b748b924a21",
      "size": 11298,
      "uri": "skill://local-weighted-mesh-puppet/references/native-mapping.md"
    }
  ],
  "frontmatter": {
    "description": "Author animation in the weighted-mesh 2D skeletal puppet grammar — the Spine-class portrait/dialogue puppet: every body piece a separate weighted mesh on one atlas page, expression as pre-drawn face part-sets swapped over a shared base, the idle as one strict commensurate cycle of small rotations distributed across the body chain plus per-bone breathing scale, blinks baked as eye-bone scale pulses into the long idle only, and reactions as named animations over the same body cycle — on the estate route with grammar-timed face transitions, not a t=0 swap (see §5). Reference implementation measured from Elven Watcher's Elf_Queen (Spine 4.1, 122 bones). Use when building or animating a 2D puppet character for dialogue/portrait scenes in SFW or NSFW workflows, and when mapping this grammar onto torogao's puppet route, torogao-motion-clip/2, and torogao-facecurves/1. Trigger keywords: weighted-mesh puppet, Spine-class puppet, portrait puppet, dialogue puppet, part-set face, baked blink, attachment swap.",
    "name": "local-weighted-mesh-puppet"
  },
  "uri": "skill://local-weighted-mesh-puppet/SKILL.md"
}
```
