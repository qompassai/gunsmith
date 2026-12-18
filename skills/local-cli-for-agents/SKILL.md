---
name: local-cli-for-agents
description: "Design or review a command-line tool so an agent can run it without getting stuck: flags before prompts, layered --help with real examples, errors that show the correct command, safe retries, a dry run before destructive acts, and machine-readable results. Use when building an estate CLI or adding a subcommand, when writing --help text, or when a tool hangs, prompts, or mis-parses --help under an agent."
license: MIT
metadata:
  content_label: sfw
---

# CLIs for Agents

An agent cannot press an arrow key, and it learns a tool from `--help`
and from error text. A CLI that assumes a person at a terminal stalls it.

## Rules

1. **Flags first.** Every input can be given as a flag or on stdin.
   Prompt only when stdin is a terminal and the flag is missing. With no
   terminal, a missing input is an error, never a wait.
2. **Help at every level.** The tool, and each subcommand, answer
   `--help` with exit 0, on stdout, before any other parsing. Each one
   documents only itself and ends with two or three real examples.
3. **Errors teach.** Name what is missing or wrong, show a correct
   invocation, and name the command that lists valid values. Write to
   stderr, exit non-zero, and never print a secret's value.
4. **Retries are safe.** Running a successful command again is a no-op
   or an explicit "already done", not a second side effect.
5. **Destructive acts preview.** Offer `--dry-run`, and make it truthful:
   same checks, no writes. Require an explicit flag to proceed without a
   terminal. A skip-confirmation flag never bypasses an estate gate or an
   Owner approval.
6. **One shape.** If `thing list` exists, the next noun gets `list` too.
   No order-sensitive positional arguments where flags would do.
7. **Results are data.** Print identifiers, paths, hashes, counts, and
   durations. Offer `--json` where another program will read it, with
   only JSON on stdout and progress on stderr.

## Review checklist

Run these; do not judge from the source.

| Check | Pass |
| --- | --- |
| `tool --help` and `tool sub --help`, stdin closed | exit 0, examples present, no side effect |
| `tool sub` with a required flag missing, stdin closed | exits non-zero at once and shows a correct command |
| `tool nonsense` | exits non-zero and names the valid commands |
| the same successful command twice | second run safe |
| destructive command with `--dry-run` | state identical before and after |
| `--json` piped into `jq` | parses, with progress kept off stdout |

Half of these are refusals on purpose: a CLI that only works when called
correctly has not been tested.

## Seen in the estate

Firsthand, 2026-12-17:

- `grove gen --help` answers "grove: --help needs a value". The flag
  parser treats `--help` as an option that takes an argument.
- `bespoke skill-verify --help` looks up a skill named `--help` and
  returns a not-found error. Its usage text lists every subcommand on one
  line, with no examples.

Both are rule 2. Neither is fixed here; each belongs to its repo's lane.

## Validation

- `bespoke skill-verify` and `bespoke adapt-verify` results are in the
  lane record named below.
- The first two rows of the checklist were run against the two tools
  above and found the failures listed.
- Not done: no agent has been observed with and without this skill. It
  is unrated under `local-skill-trust`.

## Provenance

Rewritten 2026-12-17 for the estate from `cursor/plugins`
(https://github.com/cursor/plugins),
`cli-for-agent/skills/cli-for-agents`, read at commit
21fd23b108e61ccfbc99f48a07a3168dbec8e052. MIT License, Copyright (c)
2026 Cursor.
Lane record: `~/.local/share/claude/skills-deep-pass-20261217/RECORD.md`,
for the hatch record cursor-plugins-review-20261217.

Estate changes: the runnable checklist, stdout and stderr separation,
the rule that a confirmation bypass never bypasses a gate, and the
observed cases.
