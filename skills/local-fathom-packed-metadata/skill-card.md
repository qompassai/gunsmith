# skill-card: local-fathom-packed-metadata

Decode packed IL2CPP metadata of the miHoYo packing class (MHY-headed global-metadata.dat + startup-metadata.dat) with fathom's decode_packed_il2cpp_metadata tool: descriptor location by signature and self-validation, descriptor-derived tables, per-record-class transforms, loud-failure identities, decoded.json + manifest.json outputs. Proven on one instance (the ZZZ build decoded by the M5 static-RE lane). Use when a lane faces an MHY-packed IL2CPP title's metadata, needs its image/method tables or token-to-name resolution, or is checking whether a new build still matches the packing class. Trigger keywords: packed IL2CPP, MHY metadata, global-metadata.dat, startup-metadata.dat, decode_packed_il2cpp_metadata, packed metadata descriptor.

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
    "skill_md_sha256": "9a4dc4da691c705b4fba88a4c94f0ce5adcd4841f03a15736d3da98c7057a95e"
  },
  "files": [
    {
      "digest": "sha256:9a4dc4da691c705b4fba88a4c94f0ce5adcd4841f03a15736d3da98c7057a95e",
      "size": 9414,
      "uri": "skill://local-fathom-packed-metadata/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-fathom-packed-metadata/flake.lock"
    },
    {
      "digest": "sha256:9302c23b5d39f23634c2929cab24d7ef9617c62266b957cd8e3f6ca1014d45ae",
      "size": 961,
      "uri": "skill://local-fathom-packed-metadata/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Decode packed IL2CPP metadata of the miHoYo packing class (MHY-headed global-metadata.dat + startup-metadata.dat) with fathom's decode_packed_il2cpp_metadata tool: descriptor location by signature and self-validation, descriptor-derived tables, per-record-class transforms, loud-failure identities, decoded.json + manifest.json outputs. Proven on one instance (the ZZZ build decoded by the M5 static-RE lane). Use when a lane faces an MHY-packed IL2CPP title's metadata, needs its image/method tables or token-to-name resolution, or is checking whether a new build still matches the packing class. Trigger keywords: packed IL2CPP, MHY metadata, global-metadata.dat, startup-metadata.dat, decode_packed_il2cpp_metadata, packed metadata descriptor.",
    "name": "local-fathom-packed-metadata"
  },
  "uri": "skill://local-fathom-packed-metadata/SKILL.md"
}
```
