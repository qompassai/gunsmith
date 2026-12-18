# Adaptation record: local-flake-input-bumps

Instruction set 8, 2026-12-17.

- Artefact: `SKILL.md`, sha256 `a485831ae73e009503ab3108e7b0746fa700d873589e182278a664d3c9a83e7e`
- Licence: Apache-2.0
- Basis: clean-room. No source text, code or file was copied, and nothing from a source was run or evaluated.

## Sources

The source folder was scanned in full and every high signal was ruled on. The files named here were read. The hash covers the whole folder.

| Source | Licence | Audit | Files read | Folder hash |
|---|---|---|---|---|
| nhooey/nix-skills/nix-flakes | Apache-2.0, Copyright the nix-skills authors | FLAGGED | SKILL.md, references/recursive-bump.md, references/language-packaging.md, references/check-profiling.md, model-tiers/standard.md, harness/claude-code.md, scripts/check-symlinked-parent-path-flakeref.sh | `5131bd4fe2242179bf4ce9bafac536bdfe4b07836c1b0db60a941408aaf5c0e7` |

## Findings

1. The frontmatter pre-approves every `gh api` call, which includes calls that change or delete things.
2. It tells the agent to create a flake without asking when a repository has none.
3. It writes the revision only in the lock. The estate also writes it in the input's address; the estate's way is kept.

The four high signals on instruction-like tags are false: they match Nix placeholders such as `packages.<system>`.
<!-- record-seal/1 sha256=501a54be222a8de1a63070a63d59b9a71a3698710f19a25f35458044ecc5fa84 -->
