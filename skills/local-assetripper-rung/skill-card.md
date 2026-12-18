# skill-card: local-assetripper-rung

Extract and census a held Unity title for clean-room remake work. Since 2026-12-02, the default extraction and census path is the estate-native bundle-native crate on primo; the AssetRipper rung (AssetRipper 2.0.0 binary, headless, web-API driven) is retained as the differential oracle (payloads of record, texture-codec differential). The rung produces a deterministic census of every bundle/SerializedFile object (per-collection, per-class, script identities resolved), a UnityProject primary-content export, and the spec-registered payloads. The asset-side complement to the native IL2CPP rung (D-1202): this rung reads serialized data; that one reads native code. Gated batch job under the primo heavy-compute policy, not an MCP tool. AssetRipper is GPL-3.0: tool use against RE material only, never linked into or shipped with estate code. Trigger keywords: assetripper, bundle-native, unity bundle census, hypnosis card tables, gdbox xml tables, unity asset export rung.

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
    "skill_md_sha256": "5707fd1aaabf5201c942228afeff09e6f5ab3cd9ed64455949af1fc78007ad0d"
  },
  "files": [
    {
      "digest": "sha256:5707fd1aaabf5201c942228afeff09e6f5ab3cd9ed64455949af1fc78007ad0d",
      "size": 14261,
      "uri": "skill://local-assetripper-rung/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-assetripper-rung/flake.lock"
    },
    {
      "digest": "sha256:100ee8abedb427c4b80d6ec5a09778c376734eb991efa4d4bbf08ff89fdd34ca",
      "size": 972,
      "uri": "skill://local-assetripper-rung/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Extract and census a held Unity title for clean-room remake work. Since 2026-12-02, the default extraction and census path is the estate-native bundle-native crate on primo; the AssetRipper rung (AssetRipper 2.0.0 binary, headless, web-API driven) is retained as the differential oracle (payloads of record, texture-codec differential). The rung produces a deterministic census of every bundle/SerializedFile object (per-collection, per-class, script identities resolved), a UnityProject primary-content export, and the spec-registered payloads. The asset-side complement to the native IL2CPP rung (D-1202): this rung reads serialized data; that one reads native code. Gated batch job under the primo heavy-compute policy, not an MCP tool. AssetRipper is GPL-3.0: tool use against RE material only, never linked into or shipped with estate code. Trigger keywords: assetripper, bundle-native, unity bundle census, hypnosis card tables, gdbox xml tables, unity asset export rung.",
    "name": "local-assetripper-rung"
  },
  "uri": "skill://local-assetripper-rung/SKILL.md"
}
```
