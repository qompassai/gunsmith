# skill-card: local-tiger-style-powershell

Write or review PowerShell in the Owner's Tiger Style: safety-first PowerShell standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging PowerShell - especially Windows automation, build/release scripts, and cross-platform tooling for the light-show and phlow Windows targets. Toolchain pairing: PowerShell Editor Services for LSP, PSScriptAnalyzer for linting (zero findings), Invoke-Formatter for formatting, the PowerShell Editor Services debug adapter for DAP debugging. Covers contract-first design, strict mode with a Stop error contract, pipeline object discipline, null and unwrapping discipline, bounded jobs and parallel work, native-command exit discipline, and half-adversarial test splits. Trigger keywords: pwsh, Set-StrictMode, ErrorActionPreference, LASTEXITCODE, splatting, pipeline unwrapping, PSScriptAnalyzer, Pester, ShouldProcess. See references/TIGER_STYLE_POWERSHELL.md for the full guide.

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
    "skill_md_sha256": "caa32e919a72982f80a25e7f885d05a5b081d7d4d6b5879b47a608d0003f4f9d"
  },
  "files": [
    {
      "digest": "sha256:caa32e919a72982f80a25e7f885d05a5b081d7d4d6b5879b47a608d0003f4f9d",
      "size": 9819,
      "uri": "skill://local-tiger-style-powershell/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-powershell/flake.lock"
    },
    {
      "digest": "sha256:7721d641ea5b0c5486c2dbe6e88c530aa3a9f66243287e2d2ad17cd65687eb2d",
      "size": 1057,
      "uri": "skill://local-tiger-style-powershell/flake.nix"
    },
    {
      "digest": "sha256:078847d103abac9cc51b6077e84790a8ef35e01c2262aea2737d26e4981379d0",
      "size": 20043,
      "uri": "skill://local-tiger-style-powershell/references/TIGER_STYLE_POWERSHELL.md"
    },
    {
      "digest": "sha256:b222798c8db787b069c5dc67a9d8ba2a23c978f7db09ca610cf1179d1e3db751",
      "size": 3540,
      "uri": "skill://local-tiger-style-powershell/references/documentation-media.md"
    },
    {
      "digest": "sha256:9a3f8a2657c5ac897da0572237901f4df1c9f6f59c248e794490885f60df07f2",
      "size": 4135,
      "uri": "skill://local-tiger-style-powershell/references/language-traps-and-testing.md"
    },
    {
      "digest": "sha256:ed3259b4dd29e47b9607831bb7ed425a145941f952de8e5d4d7b15c9dd106147",
      "size": 2863,
      "uri": "skill://local-tiger-style-powershell/references/legacy-windows-powershell-5.1.md"
    },
    {
      "digest": "sha256:d9681de618e4d9a0e225b7adb31dc7a4a75f014061d1a518c064aa231be63950",
      "size": 3728,
      "uri": "skill://local-tiger-style-powershell/references/naming-formatting-docs-dependencies.md"
    },
    {
      "digest": "sha256:e445b39ca7b0928f559307ca86242086d5a4dbe9414f16dc91bba8a7babaf92a",
      "size": 2759,
      "uri": "skill://local-tiger-style-powershell/references/performance-memory-determinism.md"
    },
    {
      "digest": "sha256:a6d3b213ac06ec66315deec7f8369c2cd56e1e08c100ec2c9fd60a33ee3ed3fd",
      "size": 5950,
      "uri": "skill://local-tiger-style-powershell/references/reference-script.md"
    },
    {
      "digest": "sha256:14c186ef0baf0ccc1eadb73b5f3bdf97e33c07e145c3f1b13e248a9a0fb6ef28",
      "size": 6334,
      "uri": "skill://local-tiger-style-powershell/references/tooling-arch-and-sources.md"
    },
    {
      "digest": "sha256:f55be2db3ea18fc027c036842b842c8e5e45edfe8e1cb7aa84eb92d01f69f099",
      "size": 1239,
      "uri": "skill://local-tiger-style-powershell/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review PowerShell in the Owner's Tiger Style: safety-first PowerShell standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging PowerShell - especially Windows automation, build/release scripts, and cross-platform tooling for the light-show and phlow Windows targets. Toolchain pairing: PowerShell Editor Services for LSP, PSScriptAnalyzer for linting (zero findings), Invoke-Formatter for formatting, the PowerShell Editor Services debug adapter for DAP debugging. Covers contract-first design, strict mode with a Stop error contract, pipeline object discipline, null and unwrapping discipline, bounded jobs and parallel work, native-command exit discipline, and half-adversarial test splits. Trigger keywords: pwsh, Set-StrictMode, ErrorActionPreference, LASTEXITCODE, splatting, pipeline unwrapping, PSScriptAnalyzer, Pester, ShouldProcess. See references/TIGER_STYLE_POWERSHELL.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-powershell"
  },
  "uri": "skill://local-tiger-style-powershell/SKILL.md"
}
```
