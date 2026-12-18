---
name: local-flake-input-bumps
description: >-
  Move one Nix flake input, most often nixpkgs, to a new revision across many
  repositories. Ships a read-only tool that shows which lock files disagree
  with the shared pin and prints the order to bump them in. Use when the
  fleet's pin moves, when two repositories build against different nixpkgs, or
  when a flake picks up an old input through another repository. Not for how to
  write or lint Nix code (local-tiger-style-nix).
license: Apache-2.0
metadata:
  author: Qompass AI
  category: nix-flakes
  content_label: sfw
---

# Flake Input Bumps

Each flake keeps a list of the exact versions it builds with, in flake.lock.
Change one repository's list and the others do not notice. Bump them in the
wrong order and a repository goes on receiving the old version through a
neighbour.

## See where everyone stands

```
python3 scripts/flake_fleet.py pins ~/repos --rev FULL_REVISION
```

It reads every flake.lock under the folder and groups them by the revision
they hold. Exit status 1 means some do not match. Without `--rev` it only asks
whether they all agree. `--source owner/repo` asks about another input.

## Get the order

```
python3 scripts/flake_fleet.py plan ~/repos --rev FULL_REVISION
```

The answer comes in waves. Everything in wave 1 can be bumped now. Wave 2 takes
something from wave 1, so it waits until wave 1 is merged. Repositories that lock
each other in a circle are reported, because no order is right for them.

## Do each bump

1. Choose the revision once, for the whole run. In the estate the revision is
   written in the input's address in flake.nix, so change it there.
2. Work in a new branch, or a new worktree if someone else has the repository
   open. Never bump on top of another person's unfinished work.
3. Run `nix flake update NAME`, with the input's name. Without a name it moves
   every input, which is a different change.
4. Read `git diff flake.lock`. Only the input you named, and what it brings,
   should move.
5. Run `nix flake check`. It runs code from that flake and its inputs, so do it
   only for repositories you trust.
6. Commit, and say in the message which revision it went from and to.
7. Ask before pushing. A person merges each wave, then the next one starts.

Finish by running `pins` again. The bump is complete when it exits 0.

## When something looks wrong

| What you see | What it means |
|---|---|
| "comes through X" in the plan | This flake does not name the input. Bump X first, then update X here |
| A hash mismatch after an update | The content at that address changed. Stop and find out why before accepting it |
| One lock holds two revisions | An input brings its own copy. Make it follow yours: `inputs.X.inputs.nixpkgs.follows = "nixpkgs"` |
| The revision is missing upstream | The branch was rewritten. Pick a revision that still exists |
| `nix` cannot find flake.nix in a Git repository | The file is not tracked yet. `git add` it |

## Limits

The tool reads lock files and each repository's `origin` address, nothing else.
It knows a repository only if its folder is inside the one you name. It does not
say whether the new revision is good; `nix flake check` and your tests do.

## Validation note

`python3 tests/test_flake_fleet.py` runs 13 tests: 6 of ordinary use and 7 that
try to get a wrong answer, such as a branch name given as a revision, a circle
of repositories and a broken lock file that must not be skipped. On the estate's
own repositories, 2026-12-17, it read 530 lock files.

## Provenance

Clean-room adaptation, written 2026-12-17 for Pax's instruction set 8. The
source's guide to bumping inputs across repositories was read for the idea of
working from the suppliers outward. No source text, code or file was copied, and
no source code was run or evaluated.

- https://github.com/nhooey/nix-skills (Apache-2.0, copyright the nix-skills
  authors, read at commit 685c88c)

The source was audited first and is FLAGGED: it lets an agent make any GitHub
API call without asking, and tells it to create flakes unasked. Neither is
here. Lane record: `references/CENSUS.md`. Where the estate's rules differ from
the source, the estate's rules win:

- The estate writes the revision in the input's address. The source calls that
  drift and keeps it only in the lock.
- Pushing waits for the Owner. The source opens pull requests as it goes.
- The order comes from a tool that reads files, not from network calls.
