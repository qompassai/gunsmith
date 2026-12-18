# skill-card: local-tiger-style-typescript

Write or review TypeScript code in the Owner's Tiger Style: safety-first TypeScript standard with explicit contracts, assertions, bounded work, and disciplined ownership. Applies whenever TypeScript is written, regenerated, refactored, reviewed, or debugged under the strict profile TypeScript 7.0+ (native compiler; 6.0 retained only as the API sidecar for tooling) and a current ES target (ES2025-era; set target/rootDir/types explicitly), for Node services and Deno projects alike. Toolchain pairing: ts_ls (against the 6.x API, or TypeScript 7's bundled native language server; deno_ls for Deno) for LSP, biome for formatting and linting, the Node DAP adapter for debugging. Covers contract-first design, strict null handling, exhaustive switches, bounded async work, and half-adversarial test splits. Catches any-casts, unhandled promises, and non-exhaustive narrowing. See references/TIGER_STYLE_TYPESCRIPT.md for the full guide.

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
    "skill_md_sha256": "5648997545297b92623b13d1a73488b33a4f629bca2b4661072c01a131ae8a13"
  },
  "files": [
    {
      "digest": "sha256:5648997545297b92623b13d1a73488b33a4f629bca2b4661072c01a131ae8a13",
      "size": 7740,
      "uri": "skill://local-tiger-style-typescript/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-typescript/flake.lock"
    },
    {
      "digest": "sha256:786cab653dca48126c09cad6501b87fb43a7cf50d47e1dc89f96a830c1527b4c",
      "size": 1179,
      "uri": "skill://local-tiger-style-typescript/flake.nix"
    },
    {
      "digest": "sha256:43d8d9727b4e926fcb9612ec27de8f52f451670e741c05d3d0eab8a78dd1c0b0",
      "size": 36059,
      "uri": "skill://local-tiger-style-typescript/references/TIGER_STYLE_TYPESCRIPT.md"
    },
    {
      "digest": "sha256:2e2da0a1141d5f5b6a61e9b2e8ae5cbdbc9ffdcc541eb94bf79150297c587023",
      "size": 1164,
      "uri": "skill://local-tiger-style-typescript/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review TypeScript code in the Owner's Tiger Style: safety-first TypeScript standard with explicit contracts, assertions, bounded work, and disciplined ownership. Applies whenever TypeScript is written, regenerated, refactored, reviewed, or debugged under the strict profile TypeScript 7.0+ (native compiler; 6.0 retained only as the API sidecar for tooling) and a current ES target (ES2025-era; set target/rootDir/types explicitly), for Node services and Deno projects alike. Toolchain pairing: ts_ls (against the 6.x API, or TypeScript 7's bundled native language server; deno_ls for Deno) for LSP, biome for formatting and linting, the Node DAP adapter for debugging. Covers contract-first design, strict null handling, exhaustive switches, bounded async work, and half-adversarial test splits. Catches any-casts, unhandled promises, and non-exhaustive narrowing. See references/TIGER_STYLE_TYPESCRIPT.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-typescript"
  },
  "uri": "skill://local-tiger-style-typescript/SKILL.md"
}
```
