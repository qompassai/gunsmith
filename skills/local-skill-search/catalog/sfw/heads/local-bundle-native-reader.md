---
name: local-bundle-native-reader
description: >
  Read Unity asset bundles with the estate's clean-room Rust reader
  (bundle-native, D-1220; rung 2 D-1222): UnityFS container parsing,
  SerializedFile parsing, a deterministic census, TextAsset extraction,
  MonoBehaviour values via type trees, IL2CPP stripped-tree recovery
  (MonoScript identity joined to il2cpp-index field layouts, values decoded),
  and Mono serialized-values recovery (rung 3: field layouts synthesized from
  the shipped Managed assemblies' ECMA-335 metadata, values decoded) — proven
  on held titles. Since 2026-12-02 this crate is the estate's default Unity
  extraction and census path: mesh vertex-geometry export, and Cubism
  clip-curve export are landed on the rung 1–4 surface. Use when a Lane D
  title's serialized values are needed, when a bundle census is wanted, or
  when extending the reader. Trigger keywords: bundle-native, unityfs reader,
  serializedfile, monobehaviour values, il2cpp stripped tree recovery,
  monoscript join, mono serialized values, ecma-335 metadata layout,
  clip-export.
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 8
    maturity: established
---


# Bundle-Native Reader (D-1220 rung 1, D-1222 rung 2)

## Clean-room law (the commission's core, permanent)

This reader is implemented ONLY from (a) publicly available format
documentation and (b) observed bytes of held titles. NEVER read,
fetch, or consult AssetRipper's source, UnityPy's source, or any
other implementation's source when working on it. Exported OUTPUTS
of other tools (censuses, exported assets) are legitimate fixtures —
data, not code. Anything docs + bytes cannot decide is REVIEW,
never guessed. The full law and every byte-derived rule are in the
crate's `DESIGN.md`.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-bundle-native-reader/SKILL.md (~4319 est. tokens)
