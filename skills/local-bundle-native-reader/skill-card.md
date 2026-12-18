# skill-card: local-bundle-native-reader

Read Unity asset bundles with the estate's clean-room Rust reader (bundle-native, D-1220; rung 2 D-1222): UnityFS container parsing, SerializedFile parsing, a deterministic census, TextAsset extraction, MonoBehaviour values via type trees, IL2CPP stripped-tree recovery (MonoScript identity joined to il2cpp-index field layouts, values decoded), and Mono serialized-values recovery (rung 3: field layouts synthesized from the shipped Managed assemblies' ECMA-335 metadata, values decoded) — proven on held titles. Since 2026-12-02 this crate is the estate's default Unity extraction and census path: mesh vertex-geometry export, and Cubism clip-curve export are landed on the rung 1–4 surface. Use when a Lane D title's serialized values are needed, when a bundle census is wanted, or when extending the reader. Trigger keywords: bundle-native, unityfs reader, serializedfile, monobehaviour values, il2cpp stripped tree recovery, monoscript join, mono serialized values, ecma-335 metadata layout, clip-export.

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
    "skill_md_sha256": "c18d7f9d94e9af63e14d08c36c51254ecf3e44a1c922d2371328d975db423f84"
  },
  "files": [
    {
      "digest": "sha256:c18d7f9d94e9af63e14d08c36c51254ecf3e44a1c922d2371328d975db423f84",
      "size": 17371,
      "uri": "skill://local-bundle-native-reader/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-bundle-native-reader/flake.lock"
    },
    {
      "digest": "sha256:ce8b5196e17e913e3b41bb8fa0de74533a14552bed98f7218a22e2a7af5bd4d8",
      "size": 1169,
      "uri": "skill://local-bundle-native-reader/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Read Unity asset bundles with the estate's clean-room Rust reader (bundle-native, D-1220; rung 2 D-1222): UnityFS container parsing, SerializedFile parsing, a deterministic census, TextAsset extraction, MonoBehaviour values via type trees, IL2CPP stripped-tree recovery (MonoScript identity joined to il2cpp-index field layouts, values decoded), and Mono serialized-values recovery (rung 3: field layouts synthesized from the shipped Managed assemblies' ECMA-335 metadata, values decoded) — proven on held titles. Since 2026-12-02 this crate is the estate's default Unity extraction and census path: mesh vertex-geometry export, and Cubism clip-curve export are landed on the rung 1–4 surface. Use when a Lane D title's serialized values are needed, when a bundle census is wanted, or when extending the reader. Trigger keywords: bundle-native, unityfs reader, serializedfile, monobehaviour values, il2cpp stripped tree recovery, monoscript join, mono serialized values, ecma-335 metadata layout, clip-export.",
    "name": "local-bundle-native-reader"
  },
  "uri": "skill://local-bundle-native-reader/SKILL.md"
}
```
