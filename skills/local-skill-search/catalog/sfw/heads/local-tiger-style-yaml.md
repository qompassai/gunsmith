---
name: local-tiger-style-yaml
description: >
  Write or review YAML documents in the Owner's Tiger Style: safety-first YAML standard with explicit schemas, disciplined quoting, bounded anchors, and deterministic structure. Use when writing, regenerating, refactoring, reviewing, or debugging YAML - especially GitHub Actions workflows, Kubernetes and Compose manifests, and application configuration. Toolchain pairing: yaml-language-server for LSP (schema-aware diagnostics and completion), yamlfmt for formatting (prettier where yamlfmt is not the stack), yamllint for linting; no debug adapter applies to a data format. Covers the YAML 1.2 core schema as the house dialect, schema validation as the assertion system, duplicate-key rejection, safe loaders only, Actions expression-injection discipline, and half-adversarial test splits. Trigger keywords: Norway problem, duplicate keys, anchors, merge keys, script injection, kubeconform, yamllint, safe_load. See references/TIGER_STYLE_YAML.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires YAML 1.2 tooling: yaml-language-server for LSP, a pinned formatter (yamlfmt, or prettier where that is the project's stack), and yamllint for linting. No DAP applies: YAML is data, and debugging happens in the program that consumes the document. Built for Neovim with the Owner's diver config (lsp/yaml_ls, formatters/yamlfmt, linters/yamllint); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: yaml
    lsp: yaml-language-server
    formatter: yamlfmt
    linter: yamllint
    dap: not-applicable
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style YAML

## Purpose

Apply the Owner's Tiger Style standard to YAML documents. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_YAML.md](references/TIGER_STYLE_YAML.md); this file is
the operational core. When the two disagree, the full guide wins. A YAML
document is a program whose interpreter is every parser that will ever read
it; write for the strictest consumer, not the most forgiving one.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-yaml/SKILL.md (~2151 est. tokens)
- references/TIGER_STYLE_YAML.md — 57408 bytes
- skill.yaml — 1185 bytes
