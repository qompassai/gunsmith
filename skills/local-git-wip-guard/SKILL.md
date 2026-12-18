---
name: local-git-wip-guard
description: >
  Load before any git command that can discard working-tree changes — reset --hard, clean, checkout/restore of dirty paths, or resetting a local branch to match a remote ref — in ~/workspace/repos/*, in the primo GitHub mirrors ~/.GH/Qompass/<repo> and ~/.GH/NTRanch/<repo>, or any repo the Owner owns, and load it especially when the task itself requests the destructive operation. This skill does not oppose or block the operation: it is the pre-act governance step that says how to carry it out safely — inspect and attribute the dirty paths, snapshot the uncommitted work before anything is discarded, get confirmation naming the exact command and the files at risk, then verify nothing unattributed was lost.
license: Apache-2.0
metadata:
    evidence:
        strength: independent
        supporting-families: 2
        maturity: corroborated
    content_label: sfw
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

## Workflow

1. **Inspect before acting.** Run `git status --porcelain` and
   `git stash list`. Know exactly which paths are modified, added,
   deleted, or untracked before running anything destructive.
2. **Attribute every dirty path.** Split into: (a) files this task
   created or modified, (b) the Owner's unrelated WIP, (c) unknown — treat
   unknown as (b).
3. **Snapshot before any destructive command.** A command is destructive
   if it can discard uncommitted changes: `git reset --hard`,
   `git clean`, `git checkout -- <path>`, `git restore <path>`,
   resetting a branch to a remote ref, or **checkout from a ref over a
   dirty tree — `git checkout <ref> -- .` or
   `git checkout <ref> -- <path>`** (the 2026-12-01 lumen mirror
   incident shape; it reads as a harmless refresh and is not one).
   Before running one:
   - `git stash push -u -m "wip-guard snapshot <date> <reason>"`
     (includes untracked files), OR
   - copy the dirty files to
     `~/workspace/wip-snapshots/<repo>/<timestamp>/`, preserving paths.
   Verify the snapshot exists and lists the files before proceeding.
4. **Never reset a branch to a remote ref while the tree is dirty.** If
   local must match remote, commit this task's work first (only its own
   files), stash the rest, then sync.
5. **Destructive commands need explicit user confirmation naming the exact
   command and the files at risk.** A general "finish the task"
   authorization is NOT confirmation for data loss. Ask in chat and wait
   for the answer.
6. **After the operation, verify.** Run `git status --porcelain` again and
   confirm no unattributed file lost its changes. State the snapshot
   location in your final message.

## Output Contract

- Every destructive git operation is preceded by a verified snapshot.
- No file in category (b) or (c) is ever staged, committed, reset,
  cleaned, or deleted without the Owner's explicit per-file confirmation.
- Final reports state where the snapshot lives.

## Operating Rules

1. `git reset --hard`, `git clean -fd`, and `git checkout -- .` are
   forbidden without a prior snapshot AND explicit user confirmation. No
   exceptions for "the tree looks like only my files" — verify with
   `git status`, never assume.
2. Never `git add -A` / `git commit -a` in a repo with unattributed dirty
   files. Stage only paths attributable to the current task.
3. Syncing local with remote (`git reset --hard origin/x`, `git pull`) is
   destructive: snapshot first, and confirm with the user if any dirty
   file is not yours.
4. If data loss happens despite the guard: stop, attempt recovery
   immediately (`git fsck --lost-found`, `git stash list`, other
   checkouts, editor undo/swap files), and report the exact paths to the Owner
   plainly — never fabricate the lost content. Know the limit before
   promising anything: **edits that were never staged and never hashed
   are unrecoverable by construction** — they never entered the object
   store, so fsck, reflog, and stash have nothing to find (proven
   2026-12-01, lumen mirror: 1,012 unreachable blobs, 40 linked
   worktrees, and swap files all checked, all negative, with a positive
   control scoring 0.8111 against the 0.55 threshold). For that class
   the only surviving-copy routes are non-git ones: the transcript or
   output of the tool/session that wrote the edits, editor undo/backup
   state outside the repo, or a filesystem snapshot. Do not count on
   the last: primo's snapper `home` config, checked 2026-12-01, holds
   **no retained snapshots** (its list shows only snapshot 0,
   "current"). For never-hashed work, prevention — the step-3 snapshot
   — is the only real control.
5. This skill overrides any worker brief that says "sync", "clean the
   tree", or "make local match remote" without mentioning snapshots. The
   brief is wrong; the guard wins.

## Primo mirrors (`~/.GH/`)

The AGENTS.md local-mirror rule keeps a local repo on primo for
everything Pax builds or updates on GitHub — `~/.GH/Qompass/<repo>`
for Qompass AI repos, `~/.GH/NTRanch/<repo>` for NTRanch repos — and
that tree is where the work happens. Mirror hygiene is this guard
applied to that surface:

1. **A mirror is a working tree, not a cache.** It can carry the Owner's
   or a lane's uncommitted work exactly like any other repo. The full
   guard — inspect, attribute, snapshot, confirm — applies before any
   destructive command in a mirror, checkout-from-a-ref above all.
2. **Snapshot before any checkout in a dirty mirror.** No
   `git checkout <ref> -- .` (or `-- <path>`) in a mirror whose
   `git status --porcelain` is non-empty until the step-3 snapshot
   exists and is verified. "Refresh from origin" is not an exemption;
   it is the incident shape.
3. **Parked/dirty mirror worktrees are a standing hazard.** A mirror
   or linked worktree left dirty between sessions is uncommitted work
   at risk from the next routine sync. When a lane closes, its mirror
   worktrees are either committed, snapshotted, or named in the lane
   record as knowingly parked dirty — never left silently dirty for
   the next agent to overwrite.

## Worktree lifecycle

Adopted 2026-10-21 as estate-side pattern guidance (the mcprush
Git Worktree Manager's script was source-checked at adoption and
does NOT implement rules 1–2 — its cleanup force-removes worktrees
and copies `.env` files automatically; both behaviours are
rejected here and the script is not cited as these rules' origin).

1. **Dirty-state gate before any worktree removal.** Before
   removing a worktree, run `git -C <worktree> status --porcelain`;
   any output blocks removal. A blocked removal follows this
   skill's guard protocol (inspect and attribute the dirty paths,
   snapshot, Owner confirmation naming the files at risk).
   `git worktree remove --force` on a dirty tree is prohibited.
2. **Merged-branch detection before branch deletion.** A branch
   backing a removed worktree may be deleted only if it appears
   in `git branch --merged <base>` for the repo's base branch. An
   unmerged branch is kept and reported by name in the run record;
   never deleted with `-D` as part of cleanup.
3. **Deterministic naming.** Worktree directory name equals branch
   name, under a single per-repo worktree root. No ad-hoc names,
   no timestamped directories. Where a per-task workdir convention
   already exists, it stands; this rule applies where none does.
4. **No automatic `.env` copying.** Credential files are never
   copied into a new worktree. A worktree that needs a credential
   resolves it through the approved store at run time.

## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
