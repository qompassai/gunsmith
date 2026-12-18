# skill-card: local-tiger-style-vim

Write or review Vim script in the Owner's Tiger Style: safety-first standard for Vim 9 and legacy dialects with explicit contracts, bounded work, and disciplined side effects. Use when writing, regenerating, refactoring, reviewing, or debugging Vim script - plugins, autoload libraries, commands, mappings, or editor automation - for Vim itself or for files that must also load in Neovim. Toolchain pairing: vim-language-server for LSP (diagnostics, completion), vint for linting; no formatter is catalogued for Vim script in Diver - the editor's own indent files and this guide's layout rules are the format. No DAP is catalogued for Vim script. Covers the Vim9-vs-legacy dialect decision (Neovim does not run Vim9), function! abort discipline, scope prefixes, ==# and is comparison discipline, autoload contracts, and half-adversarial test splits. Trigger keywords: Vim script, Vim9, vim9script, autoload, plugin, function!, abort, vint, .vim. See references/TIGER_STYLE_VIM.md for the full guide.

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
    "skill_md_sha256": "dbae2ff754eff5439c0ea0737c3e7806981d1354d62e943017df03bfc6206d6c"
  },
  "files": [
    {
      "digest": "sha256:dbae2ff754eff5439c0ea0737c3e7806981d1354d62e943017df03bfc6206d6c",
      "size": 7400,
      "uri": "skill://local-tiger-style-vim/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-vim/flake.lock"
    },
    {
      "digest": "sha256:bcd703e1925f3f8cf555582f22db84e2a8c2a3289127e80c693b4d42700c8e3a",
      "size": 1245,
      "uri": "skill://local-tiger-style-vim/flake.nix"
    },
    {
      "digest": "sha256:eb3726a25eabc824871463ea262a60fd31a844c7a3c1a9e31c50424994299872",
      "size": 3731,
      "uri": "skill://local-tiger-style-vim/references/REFERENCE_MODULE.md"
    },
    {
      "digest": "sha256:d2ae8400ad6851d82681c1038ff8fb4cf33718b421cdce18c9a23cee689c6f93",
      "size": 20114,
      "uri": "skill://local-tiger-style-vim/references/TIGER_STYLE_VIM.md"
    },
    {
      "digest": "sha256:e02e4473589052a9d934b81d210c454122d6361482ba477b0ed043835ba02e05",
      "size": 4298,
      "uri": "skill://local-tiger-style-vim/references/TOOLCHAIN_PROBES_AND_SOURCES.md"
    },
    {
      "digest": "sha256:7b0acd3dbff2942a6a7f4ef51d8e30396d4d671fccf8a040ad8c5d24e11c03eb",
      "size": 1246,
      "uri": "skill://local-tiger-style-vim/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Vim script in the Owner's Tiger Style: safety-first standard for Vim 9 and legacy dialects with explicit contracts, bounded work, and disciplined side effects. Use when writing, regenerating, refactoring, reviewing, or debugging Vim script - plugins, autoload libraries, commands, mappings, or editor automation - for Vim itself or for files that must also load in Neovim. Toolchain pairing: vim-language-server for LSP (diagnostics, completion), vint for linting; no formatter is catalogued for Vim script in Diver - the editor's own indent files and this guide's layout rules are the format. No DAP is catalogued for Vim script. Covers the Vim9-vs-legacy dialect decision (Neovim does not run Vim9), function! abort discipline, scope prefixes, ==# and is comparison discipline, autoload contracts, and half-adversarial test splits. Trigger keywords: Vim script, Vim9, vim9script, autoload, plugin, function!, abort, vint, .vim. See references/TIGER_STYLE_VIM.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-vim"
  },
  "uri": "skill://local-tiger-style-vim/SKILL.md"
}
```
