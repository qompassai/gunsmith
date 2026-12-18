---
name: local-secure-cargo-manifest
description: >-
  Fix a Rust project's safety and build settings in Cargo.toml itself:
  edition 2024, exact dependency versions, a committed lockfile, denied
  warnings and unsafe code, overflow checks in release builds, no unreviewed
  build script. Ships a checker and templates. Use when starting a Rust
  workspace, when reviewing a Cargo.toml, or when a build differs between
  machines. Not for how the code is written (local-tiger-style-rust), other
  TOML files (local-tiger-style-toml) or uploading a crate
  (local-crates-publish).
license: Apache-2.0
metadata:
  author: Qompass AI
  category: security-crypto
  content_label: sfw
---

# Secure Cargo Manifest

A habit can be forgotten and a command-line flag can be left off. What is
written in `Cargo.toml` applies to everyone who builds the project, every
time. So put the safety rules there.

`local-tiger-style-rust` is the law for the code itself. This skill covers
the project around it.

## Bring a project to the standard

```
python3 scripts/check_manifest.py PROJECT     # lists every gap, runs nothing
```

1. **Run the checker** and keep its list. It reads files only, so it is
   safe on a project you do not trust yet.
2. **Copy from `templates/`**: `workspace.Cargo.toml` for the root,
   `member.Cargo.toml` for each crate, `rust-toolchain.toml` beside the root.
3. **Pin each dependency** to the version already in `Cargo.lock`, so the
   change moves no code: `cargo tree --locked --depth 1` prints them.
4. **Build and test** with the lockfile frozen:
   `cargo test --workspace --locked`. New warnings are now errors. Fix them;
   do not lower the lint.
5. **Run the checker again.** Exit 0 means the standard is met.

## What the manifest decides

| Set in `Cargo.toml` | What it stops |
|---|---|
| `edition = "2024"`, full `rust-version` | Old-edition behaviour; a build on an untested compiler |
| `"=1.2.3"` versions, or a Git `rev` of 40 characters | A dependency changing without a commit of yours |
| `resolver = "3"` in a workspace with no root package | Cargo picking versions your compiler cannot build |
| `warnings = "deny"`, `unsafe_code = "forbid"` | A warning or an unsafe block landing unnoticed |
| Clippy denies `unwrap`, `expect`, `panic`, slicing by index | A crash where an error belonged |
| `unused_dependencies = "deny"` | Carrying code that nobody uses |
| `build = false`, or the path of a script you reviewed | A build script appearing and running by itself |
| `overflow-checks = true` in the release profile | Arithmetic wrapping silently in what you ship |
| Every release-profile value written out | A new toolchain changing your binary by default |
| `publish = false`, or a list of registries | Publishing by accident |

A crate that needs unsafe code carries its own `[lints]` table. It must deny
`unsafe_code`, `unsafe_op_in_unsafe_fn` and
`clippy::undocumented_unsafe_blocks`, and allow unsafe only at the one spot
that explains why it is sound.

## What the manifest cannot decide

Say this plainly in a review. Three things live elsewhere:

- **The compiler release** is pinned in `rust-toolchain.toml`. Cargo has no
  field that picks a toolchain.
- **Exact code** is pinned in `Cargo.lock`, checksums included. Commit it, also
  for a library, and build with `--locked` in CI.
- **A machine's own settings** in `~/.cargo/config.toml` can add linker
  arguments or force a lint. A byte-identical build needs those to match too.

A pinned version is not a safe version. Run `cargo audit` and `cargo deny check`
on a schedule, and move pins on purpose. Cargo's `min-publish-age` setting,
which waits before trusting a new release, was still unstable in Cargo
1.100.1, so do not count on it yet.

## Validation note

`python3 tests/test_check_manifest.py` builds throwaway workspaces: 12
sound ones that must pass, and 19 with one planted gap each, such as a
caret version, a branch instead of a rev, a missing lockfile, a hidden
build script or unchecked overflow, that must fail with the right name. On
Cargo 1.100.1 the templates alone refused a warning, an unsafe block and a
build script, and stopped a release build that overflowed.

## Provenance

Clean-room adaptation, written 2026-12-17 for Pax's instruction set 7. The
estate's Rust guide set the rules; the manifest, lint, profile and
dependency chapters of two public collections were read for topics it did
not cover. No source text, code or file was copied, and no source code was
run.

- https://github.com/leonardomso/rust-skills (MIT, copyright Leonardo
  Maldonado, read at commit 0e94a9e)
- https://github.com/full-stack-skills/rust-skills (Apache-2.0, copyright
  the full-stack-skills authors, read at commit 43fa82d)

Each source skill was audited first with the skill-content audit: CLEAN,
every file used was read. Lane record: `references/CENSUS.md`. Where the
estate's rules differ from the sources, the estate's rules win:

- Exact versions are the default. The sources teach ranges that Cargo may
  move within.
- The release profile keeps overflow checks on. The Rust rules source
  turns checks off and aborts on panic.
- Cargo.lock is committed for every project. One source gives two
  different answers on this.
- The dependency cooldown is described as unstable, because Cargo 1.100.1
  documents it only on its unstable page.
