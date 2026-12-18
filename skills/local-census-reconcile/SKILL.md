---
name: local-census-reconcile
description: "Reconcile a file count against an independent NUL-delimited enumeration before the count is reported: the driver counts a tree itself (filenames as data, never through a shell), takes the harness's count as an integer or from a shell-free command, and returns AGREE (exit 0) or DISAGREE (both counts printed, exit 1). Ships a hostile-name fixture generator (spaces, leading dashes, an embedded newline, a trailing space, unicode, flag-shaped names) that any census harness can be pointed at as a standing control. Zero-dependency Rust, no state. Use when a census or count will carry a verdict — corpus censuses, extraction totals, coverage counts — or when a count looks surprising. Explicitly NOT an MCP tool: no state, no enforcement, no daemon."
metadata:
  content_label: sfw
---

# Census Reconcile

## Purpose

One job: make a count *reportable*. A count that carries a verdict is
believed only after two mechanically independent enumerations agree.
The driver is the second enumeration: it walks the tree itself,
filenames handled as data end to end, so a name
with spaces, a newline, a leading dash, or trailing whitespace counts
exactly like any other name — the classes of name that shell loops
silently lose.

Born from the spina landing incident (2026-12-08): an ad-hoc shell
loop word-split space-bearing filenames and reported a corpus census
of 246/260 against a true 249/253. The lane caught it by eye because
the number looked wrong; nothing mechanical stood in its way. This
driver is the mechanism that should have: the naive counter's figure
and the driver's figure disagree, and the disagreement — not a
judgement call — is what stops the number.

This is a text-and-trees utility, not a service: it holds no state and
makes no decision a caller could not recompute, so it is a skill —
**explicitly not an MCP tool** (estate skill-first doctrine).

## Workflow

1. **Reconcile the harness's count**, resolved relative to this
   SKILL.md:

   ```sh
   <skill-dir>/scripts/census-reconcile reconcile ROOT --count N
   <skill-dir>/scripts/census-reconcile reconcile ROOT --cmd CMD [ARG ...]
   ```

   `--cmd` runs as an argv list with **no shell**; the last integer on
   its stdout is taken as its count. Output is one line —
   `external=<n> independent=<n> verdict=AGREE|DISAGREE`. Exit codes:
   0 AGREE, 1 DISAGREE, 2 usage/IO error. On DISAGREE, report both
   counts and treat the harness as defective until the gap is
   explained; never average, never pick the prettier number.

2. **Get the driver's own count** when only one enumeration exists so
   far (it then becomes the figure a second tool must match):

   ```sh
   <skill-dir>/scripts/census-reconcile count ROOT
   ```

3. **Point a new census harness at the hostile fixture** before its
   first real run:

   ```sh
   <skill-dir>/scripts/census-reconcile make-fixture DIR
   ```

   This plants the standing control tree (the manifest it prints is
   the ground truth: planted by construction, not counted) and the
   harness must reconcile against it — a harness that undercounts the
   fixture will undercount a corpus with the same names in it.

4. **Run the tests after any edit** to the source:

   ```sh
   cd <skill-dir> && cargo test --release
   ```

   (Toolchain: the crate pins `nightly-2026-10-30` in
   `rust-toolchain.toml`; on hatch, cargo lives at `~/.cargo/bin`
   and builds run with `RUSTC_WRAPPER=` to bypass the sccache
   wrapper. Rebuilds replace `scripts/census-reconcile`.)

   The adversarial half reproduces the incident shape: a
   word-splitting shell counter undercounts the fixture and is flagged
   DISAGREE; a line-based reader that silently drops the
   newline-named file is caught; a wrong external count disagrees; a
   neutered fixture fails its own test.

## Rules

- The count is the number of **non-directory entries** under the root,
  enumerated without following symlinked directories. A harness
  counting a different set (e.g. `find -type f`, which skips symlinks)
  will DISAGREE when the sets differ — that is the driver working:
  the two enumerations must count the same thing before agreement
  means anything. Align the definitions, then reconcile.
- Filenames are data. The driver's own enumeration never passes a
  name through a shell; `--cmd` is executed as argv, never as a shell
  string, so the driver adds no splitting of its own.
- A surprising count is a harness defect until reconciliation proves
  otherwise. DISAGREE is a result, not an inconvenience.

## Port note (2026-12-08)

The driver was originally a stdlib-only Python script
(`scripts/census_reconcile.py`). Under the Owner's everything-in-Rust
ruling (2026-12-08) it was ported to zero-dependency Rust
(`src/`, binary at `scripts/census-reconcile`) and the Python file
removed — only after the Rust build reproduced the Python verdicts
and counts exactly on the hostile fixture and on real corpus trees,
with the full test suite carried over (10/10). Record:
`~/workspace/rust-ports-20261208/RECORD.md`.
