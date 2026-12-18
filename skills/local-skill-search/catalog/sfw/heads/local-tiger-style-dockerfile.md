---
name: local-tiger-style-dockerfile
description: >
  Write or review Dockerfiles in the Owner's Tiger Style: safety-first container
  build standard with digest-pinned inputs, multi-stage builds, and
  least-privilege runtime images. Use when writing, regenerating, refactoring,
  reviewing, or debugging Dockerfiles (Containerfiles) - especially images
  that ship, CI build definitions, and supply-chain-sensitive artifacts.
  Toolchain pairing: docker-language-server for LSP (BuildKit/Buildx linting,
  hover), hadolint as the lint gate, no dedicated formatter - style is
  convention enforced by hadolint and review. Covers digest pinning (never
  :latest), reproducibility, BuildKit secret and cache mounts, non-root
  numeric users, .dockerignore as a security boundary, and half-adversarial
  image testing (secret-leakage scans of history and layers, CVE gates with
  trivy/grype). Trigger keywords: Dockerfile, Containerfile, base image,
  digest pin, multi-stage, BuildKit, buildx, hadolint, layers, non-root,
  secret mount, dockerignore.
license: Apache-2.0
compatibility: >
  Requires a BuildKit builder (Docker Engine 29 with buildx, or Podman 6 / Buildah) with the pinned Dockerfile frontend, docker-language-server for LSP support, and hadolint for the lint gate. Built for Neovim with the Owner's diver config (docker-language-server wired as the Dockerfile LSP); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: dockerfile
    lsp: docker-language-server
    formatter: none
    dap: none
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Dockerfile

## Purpose

Apply the Owner's Tiger Style standard to Dockerfiles. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_DOCKERFILE.md](references/TIGER_STYLE_DOCKERFILE.md);
this file is the operational core. When the two disagree, the full guide
wins. A Dockerfile defines a shipped artifact: supply-chain discipline —
pinned inputs, reproducibility, least privilege, verified output — is the
spine, not a garnish.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-dockerfile/SKILL.md (~1908 est. tokens)
- references/TIGER_STYLE_DOCKERFILE.md — 58967 bytes
- skill.yaml — 1260 bytes
