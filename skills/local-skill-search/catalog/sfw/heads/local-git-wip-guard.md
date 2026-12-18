---
name: local-git-wip-guard
description: >
  Guard the Owner's uncommitted repo work against destructive git operations. Trigger before any git command that can discard working-tree changes (reset --hard, clean, checkout/restore of dirty paths, or syncing a local branch to a remote ref) in ~/workspace/repos/*, in the primo GitHub mirrors ~/.GH/Qompass/<repo> and ~/.GH/NTRanch/<repo>, or any repo the Owner owns.
license: Apache-2.0
content_label: sfw
metadata:
    evidence:
        strength: independent
        supporting-families: 2
        maturity: corroborated
allowed-tools: Read Edit Bash
---


# Git WIP Guard

## Purpose

One job: make it impossible for an agent to silently destroy the Owner's
uncommitted work. Any workflow that touches a dirty git tree in one of
The Owner's repos must pass through this guard first.

Origin: on 2026-09-25, during the Diver `test`-branch fix program, an agent
ran `git reset --hard origin/test` to sync local with the pushed remote and
wiped uncommitted WIP modifications to 7 of the Owner's files
(`.cargo/config.toml`, `lazy-lock.json`, `lsp/todo.txt`,
`lua/formatters/catalog.lua`, `lua/formatters/init.lua`,
`lua/mappings/datamap.lua`, `skills/lua/SKILL.md`). The content was
unrecoverable. This skill exists so that never happens again.

Second incident, 2026-12-01: in the primo mirror `~/.GH/Qompass/lumen`
(branch `pax/lumen-tool-rename-20261129`), a single
`git checkout -q origin/main -- .` — run as a routine "refresh from
origin" — overwrote unstaged edits to at least 20
`.ai/memory/inbox/*.md` files. Recovery verdict: **NOT RECOVERED**
(`~/workspace/lumen-mirror-recovery-20261201/REPORT.md`). The edits had
never been staged or hashed, so they never entered git's object store
and no git mechanism could bring them back. Mirrors are where
checkout-from-a-ref commands are most routine, which is exactly why
they are in this guard's scope. (The `.ai/` path above is the tree's
name at incident time; since the 2026-12-11 atomic .agents cutover
the standard home is `.agents/memory/inbox/` — the guard applies
identically there.)


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-git-wip-guard/SKILL.md (~2161 est. tokens)
- skill.yaml — 500 bytes
