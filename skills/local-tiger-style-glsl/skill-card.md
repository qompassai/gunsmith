# skill-card: local-tiger-style-glsl

Write or review GLSL shaders (desktop GLSL 330/450/460 core and GLSL ES 3.0/3.1; all stages) in the Owner's Tiger Style: safety-first standard with explicit stage-interface contracts, std140/std430 layout discipline, and bounded GPU work. Use when writing, regenerating, refactoring, reviewing, or debugging GLSL — especially the torogao-render3d toon model (painted face SDF, per-ID ramp, packed lightmap), lumen shaders, and static-only reading of studied-game shaders. Toolchain pairing: glsl_analyzer for LSP, clang-format for formatting, glslangValidator and glslc as compile gates, spirv-val on the SPIR-V output; no DAP is catalogued for GLSL in Diver. Covers the contract header (#version + extensions + stage interface up front), precision discipline (mediump traps, contraction variance), derivative use named per shader, frozen hashed shader builds, and half-adversarial test splits (compile matrix, negative shaders). Trigger keywords: glsl, glslangValidator, glslc, spirv-val, std140, #version, toon ramp.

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
    "skill_md_sha256": "1216973fa3ca5466231462e7eb198a2a20a1a82ad6d3a4383fd0efb6b0fcdc86"
  },
  "files": [
    {
      "digest": "sha256:1216973fa3ca5466231462e7eb198a2a20a1a82ad6d3a4383fd0efb6b0fcdc86",
      "size": 9408,
      "uri": "skill://local-tiger-style-glsl/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-glsl/flake.lock"
    },
    {
      "digest": "sha256:f7d2580dfb27905a37e73555be80473d3e2a46f48b33423438114ab8bf6174ff",
      "size": 1447,
      "uri": "skill://local-tiger-style-glsl/flake.nix"
    },
    {
      "digest": "sha256:cba8ab3d33bc8a32073cd2f3d9eef377ad7a21c4293777ebbec1718312796ebf",
      "size": 35891,
      "uri": "skill://local-tiger-style-glsl/references/TIGER_STYLE_GLSL.md"
    },
    {
      "digest": "sha256:4fde2111906a1fecd27895b841b5dba9c05c53313fc27995973b3ee1d4680f23",
      "size": 1528,
      "uri": "skill://local-tiger-style-glsl/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review GLSL shaders (desktop GLSL 330/450/460 core and GLSL ES 3.0/3.1; all stages) in the Owner's Tiger Style: safety-first standard with explicit stage-interface contracts, std140/std430 layout discipline, and bounded GPU work. Use when writing, regenerating, refactoring, reviewing, or debugging GLSL — especially the torogao-render3d toon model (painted face SDF, per-ID ramp, packed lightmap), lumen shaders, and static-only reading of studied-game shaders. Toolchain pairing: glsl_analyzer for LSP, clang-format for formatting, glslangValidator and glslc as compile gates, spirv-val on the SPIR-V output; no DAP is catalogued for GLSL in Diver. Covers the contract header (#version + extensions + stage interface up front), precision discipline (mediump traps, contraction variance), derivative use named per shader, frozen hashed shader builds, and half-adversarial test splits (compile matrix, negative shaders). Trigger keywords: glsl, glslangValidator, glslc, spirv-val, std140, #version, toon ramp.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-glsl"
  },
  "uri": "skill://local-tiger-style-glsl/SKILL.md"
}
```
