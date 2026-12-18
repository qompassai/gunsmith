# skill-card: local-tiger-style-slang

Write or review Slang shader code (the shader-slang language, .slang) in the Owner's Tiger Style: safety-first standard with explicit capability contracts, bounded GPU work, and target-verified compilation. Use when writing, regenerating, refactoring, reviewing, or debugging Slang shaders, shader libraries and slangc build steps - especially code that must also ship as GLSL/SPIR-V, HLSL, Metal, or WGSL. Toolchain pairing: slangd for LSP, clang-format for formatting, slangc for compilation; no DAP is configured for Slang - shader debugging is host-side and tool-specific. Covers capability declarations ([require]) as compile-checked contracts, entry-point and stage discipline, bounds-checked buffer access, derivative and wave-op determinism, autodiff (IDifferentiable) boundaries, __target_switch hygiene, and half-adversarial test splits (compile-matrix plus negative shaders). Trigger keywords: slangc, slangd, capability, [require], IDifferentiable, target_switch, SV_DispatchThreadID, numthreads.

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
    "skill_md_sha256": "326fdd31ec254fe9d8e2fd4b404f3f270f854450425e694aa05d6e64dff18cfb"
  },
  "files": [
    {
      "digest": "sha256:326fdd31ec254fe9d8e2fd4b404f3f270f854450425e694aa05d6e64dff18cfb",
      "size": 8475,
      "uri": "skill://local-tiger-style-slang/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-slang/flake.lock"
    },
    {
      "digest": "sha256:b66440b36cfd9d008296d052523a15d2b034549d5cee816997577391bee371fe",
      "size": 1013,
      "uri": "skill://local-tiger-style-slang/flake.nix"
    },
    {
      "digest": "sha256:048a2c142a4e0cc4f4e974e68f154051766b174ff5450455d2f79ab6035cf3b8",
      "size": 6851,
      "uri": "skill://local-tiger-style-slang/references/REFERENCE_AND_TOOLCHAIN.md"
    },
    {
      "digest": "sha256:d3296e723778b990688dd6045d08a8d48f7d930142b8af1b54b512ff40e5e46e",
      "size": 20077,
      "uri": "skill://local-tiger-style-slang/references/TIGER_STYLE_SLANG.md"
    },
    {
      "digest": "sha256:80748d747ea6c465c74741afc8f80d5ed56bc39ee5638678c50be43dc42f95d8",
      "size": 1407,
      "uri": "skill://local-tiger-style-slang/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Slang shader code (the shader-slang language, .slang) in the Owner's Tiger Style: safety-first standard with explicit capability contracts, bounded GPU work, and target-verified compilation. Use when writing, regenerating, refactoring, reviewing, or debugging Slang shaders, shader libraries and slangc build steps - especially code that must also ship as GLSL/SPIR-V, HLSL, Metal, or WGSL. Toolchain pairing: slangd for LSP, clang-format for formatting, slangc for compilation; no DAP is configured for Slang - shader debugging is host-side and tool-specific. Covers capability declarations ([require]) as compile-checked contracts, entry-point and stage discipline, bounds-checked buffer access, derivative and wave-op determinism, autodiff (IDifferentiable) boundaries, __target_switch hygiene, and half-adversarial test splits (compile-matrix plus negative shaders). Trigger keywords: slangc, slangd, capability, [require], IDifferentiable, target_switch, SV_DispatchThreadID, numthreads.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-slang"
  },
  "uri": "skill://local-tiger-style-slang/SKILL.md"
}
```
