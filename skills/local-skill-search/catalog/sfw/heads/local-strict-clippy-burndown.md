---
name: local-strict-clippy-burndown
description: "Drive a Rust workspace to strict clippy green (`-D warnings`, all targets, all features) incrementally and reviewably — one full-workspace force-warn scan, a compact per-lint tracker, curative fixes by lint class, one lint per commit. Use when a workspace has accumulated clippy debt, when a repo's clippy gate is red or has named residual diagnostics, or when starting a new Rust workspace that should begin strict."
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 2
    maturity: corroborated
---



# Strict clippy burn-down (estate edition)

Goal: `cargo clippy --all-targets --all-features -- -D warnings` exits 0,
workspace-wide, reached in controlled batches — never one unreviewable
mega-diff, and never by silencing the lints that matter.

Read `tiger-style-rust` first; it governs the code you touch. This skill is
the campaign procedure around it.

## Non-negotiables (estate rules, override any imported habit)

- **Curative, not cosmetic.** Correctness and safety lints are fixed in code,
  full stop. Bucketing a lint as `allow` is a *dated debt instrument* — each
  bucketed entry carries `# TODO(strict-clippy)` plus a removal task with an
  owner and a date in the tracker. A bucket with no removal task is a known
  limitation in disguise and is not permitted.
- **Baseline before blame.** Record the pre-existing state (counts per lint,
  failing tests) before the first edit. Pre-existing failures are baseline,
  not your regression and not your excuse to stop. Bunker's 3 narinfo test
  failures and 15 untouched-file diagnostics are the standing example.
- **The IDE gate closes every batch.** After clippy: `cargo test`, then the
  estate IDE gate (headless Neovim with the live diver config — bacon-ls /
  rust-analyzer — zero diagnostics on changed files), then `cargo fmt --check`.
  Report exactly what ran, passed, failed, was skipped.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-strict-clippy-burndown/SKILL.md (~2019 est. tokens)
- .write-lock — 0 bytes
- references/learnings-format.md — 3022 bytes
- references/lint-policy.md — 3286 bytes
- scripts/clippy_tracker.py — 3114 bytes
- skill.yaml — 775 bytes
- templates/LEARNINGS.md — 273 bytes
