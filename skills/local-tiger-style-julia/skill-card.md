# skill-card: local-tiger-style-julia

Write or review Julia code in the Owner's Tiger Style: safety-first Julia standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Julia - especially numerical code, data pipelines, and packages. Toolchain pairing: LanguageServer.jl for LSP (launched through the julia binary in Diver's config), JuliaFormatter.jl's jlfmt for formatting, no DAP adapter catalogued (DebugAdapter.jl is an opt-in candidate only). Covers contract-first design, type stability as the performance contract, multiple-dispatch discipline (no type piracy), nothing/missing/NaN three-way absence, bounds-checked indexing with axes, bounded tasks and channels, Project/Manifest and [compat] discipline, and half-adversarial test splits. Trigger keywords: Julia, type stability, multiple dispatch, @assert, @inbounds, missing, JuliaFormatter, LanguageServer, Pkg, compat. See references/TIGER_STYLE_JULIA.md for the full guide.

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
    "skill_md_sha256": "e1b11944a7423774a79f34731d5a1db588754871a593f0f779f6f686e432a4cd"
  },
  "files": [
    {
      "digest": "sha256:e1b11944a7423774a79f34731d5a1db588754871a593f0f779f6f686e432a4cd",
      "size": 7664,
      "uri": "skill://local-tiger-style-julia/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-julia/flake.lock"
    },
    {
      "digest": "sha256:4f5b59e88ec06db2788a39f2c0f18d59730d728cad2481c3e2263eaf0fa871d4",
      "size": 1212,
      "uri": "skill://local-tiger-style-julia/flake.nix"
    },
    {
      "digest": "sha256:e3f5c03f5ab62ef7b93ca572fe02e724be29dc8e341e943f568bbe02ccb3619b",
      "size": 12729,
      "uri": "skill://local-tiger-style-julia/references/OPERATIONS_AND_DISPATCH.md"
    },
    {
      "digest": "sha256:71779e2b9267e8693bf7c26557de2b4a319974420f24116e4d48b94497f4abb3",
      "size": 5406,
      "uri": "skill://local-tiger-style-julia/references/REFERENCE_MODULE.md"
    },
    {
      "digest": "sha256:f4d3a5c9371f8e273e611b11f0ff9fd23056d91af5f957b80cd218f4ee8ef072",
      "size": 19787,
      "uri": "skill://local-tiger-style-julia/references/TIGER_STYLE_JULIA.md"
    },
    {
      "digest": "sha256:5a9f867fe3df55d90cfcba7a394cc5aa70d1c6e6c69936ebe45ab068524d64e8",
      "size": 6239,
      "uri": "skill://local-tiger-style-julia/references/TOOLCHAIN_NOTEBOOKS_SOURCES.md"
    },
    {
      "digest": "sha256:66c29f0d5daa4c55bcfb640a5b35af1b2df4af3d7cc755d22bd26f0dbed2006c",
      "size": 1218,
      "uri": "skill://local-tiger-style-julia/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Julia code in the Owner's Tiger Style: safety-first Julia standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Julia - especially numerical code, data pipelines, and packages. Toolchain pairing: LanguageServer.jl for LSP (launched through the julia binary in Diver's config), JuliaFormatter.jl's jlfmt for formatting, no DAP adapter catalogued (DebugAdapter.jl is an opt-in candidate only). Covers contract-first design, type stability as the performance contract, multiple-dispatch discipline (no type piracy), nothing/missing/NaN three-way absence, bounds-checked indexing with axes, bounded tasks and channels, Project/Manifest and [compat] discipline, and half-adversarial test splits. Trigger keywords: Julia, type stability, multiple dispatch, @assert, @inbounds, missing, JuliaFormatter, LanguageServer, Pkg, compat. See references/TIGER_STYLE_JULIA.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-julia"
  },
  "uri": "skill://local-tiger-style-julia/SKILL.md"
}
```
