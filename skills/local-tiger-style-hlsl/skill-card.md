# skill-card: local-tiger-style-hlsl

Write or review HLSL and ShaderLab for Unity URP in the Owner's Tiger Style: safety-first shader authoring with the Properties block as the public contract, SRP Batcher compatibility as a compile-checked contract, bounded GPU work, and half/float precision discipline for toon ramps. Use when writing, regenerating, refactoring, reviewing, or debugging .shader / .hlsl / .cginc files, URP custom lighting or toon shaders, Shader Graph HLSL, or when reading studied Unity-game shaders (Live3D class) under static-only RE rules. This skill is shader authoring only: the Unity CLI and Editor batchmode belong to local-tiger-style-unity, which this skill cross-references and never duplicates. Toolchain pairing: HLSL compiles through Unity itself; clang-format for hlsl, but HLSL has no live LSP in Diver (shader-ls config disabled as outdated); RenderDoc is Diver's DAP module for the hlsl filetype. Trigger keywords: ShaderLab, HLSL, URP, SRP Batcher, UnityPerMaterial, CBUFFER, Shader Graph, toon ramp.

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
    "skill_md_sha256": "27fb1643f6b340eb86b981ebf2438b01519604a545021b601775178ea6dd6630"
  },
  "files": [
    {
      "digest": "sha256:27fb1643f6b340eb86b981ebf2438b01519604a545021b601775178ea6dd6630",
      "size": 13996,
      "uri": "skill://local-tiger-style-hlsl/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-hlsl/flake.lock"
    },
    {
      "digest": "sha256:03c296f4a7e729e22b53ddeaa5655f151035183279f6321b622972200d138d4b",
      "size": 1191,
      "uri": "skill://local-tiger-style-hlsl/flake.nix"
    },
    {
      "digest": "sha256:c0317d337fb7f15fe3dcd5276912317edc301c3539c0e626fd66fefcc8d46a9f",
      "size": 30536,
      "uri": "skill://local-tiger-style-hlsl/references/TIGER_STYLE_HLSL.md"
    },
    {
      "digest": "sha256:103b9f5efd642d33b703dbbaaea07d1a1109fec1568ce0b67d4095b327713d5c",
      "size": 870,
      "uri": "skill://local-tiger-style-hlsl/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review HLSL and ShaderLab for Unity URP in the Owner's Tiger Style: safety-first shader authoring with the Properties block as the public contract, SRP Batcher compatibility as a compile-checked contract, bounded GPU work, and half/float precision discipline for toon ramps. Use when writing, regenerating, refactoring, reviewing, or debugging .shader / .hlsl / .cginc files, URP custom lighting or toon shaders, Shader Graph HLSL, or when reading studied Unity-game shaders (Live3D class) under static-only RE rules. This skill is shader authoring only: the Unity CLI and Editor batchmode belong to local-tiger-style-unity, which this skill cross-references and never duplicates. Toolchain pairing: HLSL compiles through Unity itself; clang-format for hlsl, but HLSL has no live LSP in Diver (shader-ls config disabled as outdated); RenderDoc is Diver's DAP module for the hlsl filetype. Trigger keywords: ShaderLab, HLSL, URP, SRP Batcher, UnityPerMaterial, CBUFFER, Shader Graph, toon ramp.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-hlsl"
  },
  "uri": "skill://local-tiger-style-hlsl/SKILL.md"
}
```
