# skill-card: local-tiger-style-vimdoc

Write or review Vim help files (vimdoc) in the Owner's Tiger Style: safety-first standard for plugin documentation with a verified tag graph, bounded width, and deterministic indexes. Use when writing, regenerating, reviewing, or debugging doc/*.txt help files, help tags, or plugin documentation for Vim or Neovim. Toolchain pairing: vimdoc-language-server for LSP (catalogued in Diver; binary not installed on the reference machine at verification time), :helptags in Vim/Neovim as the index gate; no formatter is catalogued for vimdoc - the 78-column format and the modeline discipline in this guide are the format. No DAP - a document format has no debugger. Covers tag grammar and namespacing, the link graph as an assertion system, section anatomy, code blocks, the tw=78 modeline footer, Neovim's strict vimdoc subset, and half-adversarial test splits (duplicate tags, dead links, width violations). Trigger keywords: vimdoc, help file, doc/*.txt, helptags, *tag*, |link|, ft=help.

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
    "skill_md_sha256": "f67a74f25a970f8a67aad92cc632f989a70749f918016fb0a23665085c03c1fa"
  },
  "files": [
    {
      "digest": "sha256:f67a74f25a970f8a67aad92cc632f989a70749f918016fb0a23665085c03c1fa",
      "size": 7031,
      "uri": "skill://local-tiger-style-vimdoc/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-vimdoc/flake.lock"
    },
    {
      "digest": "sha256:e135f3b7630e020d4baba5f39af413a9881cd830c5419dd870c9bbdf46bf5d73",
      "size": 1201,
      "uri": "skill://local-tiger-style-vimdoc/flake.nix"
    },
    {
      "digest": "sha256:1ee7b8416c23283401265a2182900e392cbf9e56702a13be0f13b71c5f6815bb",
      "size": 32767,
      "uri": "skill://local-tiger-style-vimdoc/references/TIGER_STYLE_VIMDOC.md"
    },
    {
      "digest": "sha256:62b4f93d3358b91f8cdacb1d64f029bb738637801da10f79d4d757ded6dea783",
      "size": 1266,
      "uri": "skill://local-tiger-style-vimdoc/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Vim help files (vimdoc) in the Owner's Tiger Style: safety-first standard for plugin documentation with a verified tag graph, bounded width, and deterministic indexes. Use when writing, regenerating, reviewing, or debugging doc/*.txt help files, help tags, or plugin documentation for Vim or Neovim. Toolchain pairing: vimdoc-language-server for LSP (catalogued in Diver; binary not installed on the reference machine at verification time), :helptags in Vim/Neovim as the index gate; no formatter is catalogued for vimdoc - the 78-column format and the modeline discipline in this guide are the format. No DAP - a document format has no debugger. Covers tag grammar and namespacing, the link graph as an assertion system, section anatomy, code blocks, the tw=78 modeline footer, Neovim's strict vimdoc subset, and half-adversarial test splits (duplicate tags, dead links, width violations). Trigger keywords: vimdoc, help file, doc/*.txt, helptags, *tag*, |link|, ft=help.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-vimdoc"
  },
  "uri": "skill://local-tiger-style-vimdoc/SKILL.md"
}
```
