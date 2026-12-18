# skill-card: local-tiger-style-spirv

Write or review SPIR-V build pipelines in the Owner's Tiger Style: safety-first standard treating SPIR-V as the estate's frozen shader interchange artefact between authoring languages and consumers. Use when writing, regenerating, refactoring, reviewing, or debugging shader build steps, .spv artefacts, or shader provenance records - especially the deterministic, hashed shader builds the scene-spec pipeline (D-1397) freezes. Toolchain pairing: glslangValidator / glslc as front ends, spirv-val as the hard validation gate, spirv-opt with a named ordered pass list, spirv-cross for cross-compilation and reflection, spirv-dis / spirv-as for inspection. Covers provenance manifests (source hash, compiler + version, flags, target env), capability/extension declaration, reflection-verified interfaces, pinned bounded optimization, byte-identical rebuilds, and half-adversarial module tests. Trigger keywords: SPIR-V, spirv, spirv-val, spirv-opt, spirv-cross, spirv-dis, glslangValidator, glslc, target env.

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
    "skill_md_sha256": "ff3b31a09b822a066e72798a55669693d50791e932a8cb65ccf1a25220b4d8f6"
  },
  "files": [
    {
      "digest": "sha256:ff3b31a09b822a066e72798a55669693d50791e932a8cb65ccf1a25220b4d8f6",
      "size": 9757,
      "uri": "skill://local-tiger-style-spirv/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-spirv/flake.lock"
    },
    {
      "digest": "sha256:5bea76d59353bad944978fa7b73ece4daa55bf7d9c84f55712aa2b1eecd83b2d",
      "size": 1525,
      "uri": "skill://local-tiger-style-spirv/flake.nix"
    },
    {
      "digest": "sha256:6187a61a69db860dd195e9bab0541fd53e7efa66818bb3ae249698eaed468da3",
      "size": 24740,
      "uri": "skill://local-tiger-style-spirv/references/TIGER_STYLE_SPIRV.md"
    },
    {
      "digest": "sha256:a59ed12b07733b5c9c6db3b45efc0bb8d26187f0027bff012e474ac85b3c72ba",
      "size": 1552,
      "uri": "skill://local-tiger-style-spirv/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review SPIR-V build pipelines in the Owner's Tiger Style: safety-first standard treating SPIR-V as the estate's frozen shader interchange artefact between authoring languages and consumers. Use when writing, regenerating, refactoring, reviewing, or debugging shader build steps, .spv artefacts, or shader provenance records - especially the deterministic, hashed shader builds the scene-spec pipeline (D-1397) freezes. Toolchain pairing: glslangValidator / glslc as front ends, spirv-val as the hard validation gate, spirv-opt with a named ordered pass list, spirv-cross for cross-compilation and reflection, spirv-dis / spirv-as for inspection. Covers provenance manifests (source hash, compiler + version, flags, target env), capability/extension declaration, reflection-verified interfaces, pinned bounded optimization, byte-identical rebuilds, and half-adversarial module tests. Trigger keywords: SPIR-V, spirv, spirv-val, spirv-opt, spirv-cross, spirv-dis, glslangValidator, glslc, target env.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-spirv"
  },
  "uri": "skill://local-tiger-style-spirv/SKILL.md"
}
```
