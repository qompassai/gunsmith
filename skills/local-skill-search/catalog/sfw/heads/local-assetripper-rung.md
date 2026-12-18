---
name: local-assetripper-rung
description: >
  Extract and census a held Unity title for clean-room remake work. Since
  2026-12-02, the default extraction and census path is the estate-native
  bundle-native crate on primo; the AssetRipper rung (AssetRipper 2.0.0
  binary, headless, web-API driven) is retained as the differential oracle
  (payloads of record, texture-codec differential). The rung produces a
  deterministic census of every bundle/SerializedFile object (per-collection,
  per-class, script identities resolved), a UnityProject primary-content
  export, and the spec-registered payloads. The asset-side complement to the
  native IL2CPP rung (D-1202): this rung reads serialized data; that one reads
  native code. Gated batch job under the primo heavy-compute policy, not an
  MCP tool. AssetRipper is GPL-3.0: tool use against RE material only, never
  linked into or shipped with estate code. Trigger keywords: assetripper,
  bundle-native, unity bundle census, hypnosis card tables, gdbox xml tables,
  unity asset export rung.
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 3
    maturity: corroborated
---


# AssetRipper Rung

## Purpose

Lane D specs measure dynamics from code (IL/native) and from
*serialized data* — and the serialized half was blocked: fathom's
census counts serialized files from the metadata walk but parses no
bundle contents, so tuning values inside bundles and scenes were
unreachable. This rung (D-1219, 2026-11-10) is the batch reader for
that half: AssetRipper 2.0.0 official linux-x64 binary (sha256
recorded in the rung's `downloads/`), driven headlessly over its web
API by one driver; design and route justification in the rung's
`DESIGN.md` at primo `~/.local/share/pax/assetripper-r1-20261110/`.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-assetripper-rung/SKILL.md (~3544 est. tokens)
