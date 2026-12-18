---
name: local-strict-clippy-burndown
description: "Drive a Rust workspace to strict clippy green (`-D warnings`, all targets, all features) incrementally and reviewably — one full-workspace force-warn scan, a compact per-lint tracker, curative fixes by lint class, one lint per commit. Use when a workspace has accumulated clippy debt, when a repo's clippy gate is red or has named residual diagnostics, or when starting a new Rust workspace that should begin strict."
metadata:
  evidence:
    strength: independent
    supporting-families: 2
    maturity: corroborated
  content_label: sfw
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

## Scan once, scan whole

Never scan crate-by-crate; never scan with `-D warnings` (it halts at the
first failing crate, so dependent crates never report).

```sh
git ls-files '*.rs' | xargs touch   # bust the clippy cache in every crate
cargo clippy --all-targets --all-features -- \
  --force-warn clippy::all --force-warn clippy::pedantic \
  --force-warn clippy::nursery --force-warn clippy::cargo \
  > CLIPPY_FULL_DUMP.txt 2>&1
```

Notes that cost other people days:

- A warm clippy cache emits zero diagnostics — hence the `touch` sweep.
- If the workspace sets `[workspace.lints.rust] warnings = "allow"`, a bare
  `cargo clippy` can show nothing at all; that policy suppresses clippy too.
  The `--force-warn` groups above are what make the scan honest.
- `cargo clippy --fix` is a **no-op in macro-heavy crates** (Leptos `view!`,
  Dioxus `rsx!`, Pingora handlers): spans live inside proc-macro output and
  come out `MaybeIncorrect`, so they are never auto-applied. Assume every fix
  is a hand edit.

## Reduce the dump to a tracker

The dump is 10k+ lines; nobody reviews that. Reduce it:

```sh
python3 scripts/clippy_tracker.py CLIPPY_FULL_DUMP.txt CLIPPY_TRACKER.md
```

The tracker groups sites by lint — `## <lint> (n)` with one
`- [ ] path:line:col` per site and one representative message per group.
Both files are gitignored; the tracker is the campaign's only record of
intent, so **update it in the same batch as the code edits, before
committing**: collapse finished sections to `## <lint> (0) — DONE`, note the
approach under `### Fixed in code`, refresh the STATUS date. A stale tracker
silently loses context for the next session.

Working views:

- Section index: `grep -n '^## ' CLIPPY_TRACKER.md`
- Sites for one lint: the section body in the tracker.
- Full context for one site: `grep -A20 'path:line' CLIPPY_FULL_DUMP.txt`

## Split the debt

- **Blockers** — sites for lints NOT `allow`d in the workspace policy. Only
  these fail the strict gate.
- **Deferred** — sites for lints already bucketed with a TODO. Not urgent;
  each still owes a removal task.

Two honest paths, chosen up front and written in the tracker:

- **Clear all** (estate default): hand-fix every blocker; add no new `allow`
  except per-item, reasoned exceptions (below).
- **Green gate fast** (only when a red gate is blocking other work): fix the
  correctness blockers in code, bucket the noisy style blockers, gate green in
  one session — then burn one bucket per later pass until none remain. The
  campaign is not done while buckets remain.

## Fix policy by class

- **Correctness / safety** (`cast_*` on real data, `significant_drop_tightening`,
  `wrong_self_convention`, `ref_option`, `unnecessary_get_then_check`, …):
  fix the code.
- **Public-API shape** (`enum_variant_names` on route enums, `unused_self` on
  builder methods kept for call ergonomics): inline `#[allow(clippy::x)]` on
  the item with a one-line reason comment.
- **Bulk style trapped in macro bodies** (`use_self`,
  `uninlined_format_args`, `default_trait_access`, …): the only class
  eligible for workspace bucketing, each with `# TODO(strict-clippy)` and the
  site count.

One lint per commit during the burn-down: `chore(clippy): burn down <lint>`.
Each diff stays reviewable, and a regression bisects to a single lint.
Re-scan (full workspace, minutes) only after a batch, never per fix.

## Wasm rule (learned upstream, applies to the Leptos site)

Never apply `missing_const_for_fn` to a function containing `web_sys`,
`wasm_bindgen`, DOM, timers, closures, or cfg-gated wasm bodies: the native
build sees an empty or const-compatible body while the wasm32 body calls
non-const FFI — CI then fails with E0015/E0493/E0658. Allow the lint on that
fn with a reason instead, and run the actual wasm check
(`cargo check --target wasm32-unknown-unknown`) after any const-related
change.

## Starter lint policy

See `references/lint-policy.md` for the estate starter block (deny the
correctness/panic set permanently; everything else enters warn via the
negative-priority groups). Reconcile with the repo's existing policy —
never paste blindly over a workspace that already has one.

## Post-gate hardening (after the strict gate first goes green)

1. Remove `[workspace.lints.rust] warnings = "allow"` if present, then remove
   broad rustc allows (`dead_code`, `unused_variables`, `unused_mut`, …) one
   at a time, fixing real warnings at source; narrow reasoned exceptions only
   for generated or platform-specific code.
2. Audit duplicate dependencies: `cargo tree -d --workspace --all-features`.
   Align direct pins where APIs permit; re-run the full gate set after.
3. Suspect a macro false positive? Remove the exception and run the strict
   gate. Restore a narrow documented exception only when the diagnostic comes
   exclusively from an external macro expansion and no source fix exists.

## Per-repo starting notes (estate)

- **bunker** — baseline at Phase 5: 78 passed / 3 failed cargo tests (the 3
  narinfo failures are baseline); 15 pre-existing diagnostics in untouched
  files across 4 named lint classes. The burn-down starts from those numbers.
- **vongola / volta** — nightly-2026-09-25 pinned via fenix; do not let lint
  work disturb the `OPENSSL_NO_VENDOR=1` discipline or the toolchain pin.
- **phlow** — large workspace; the tracker is what makes it tractable. Keep
  the phlow push rule intact (main only when build-green + tests pass).
- **qompass.ai (Leptos)** — macro-heavy; `--fix` will not help; the wasm rule
  above applies to every component crate.

## Done when

`cargo clippy --all-targets --all-features -- -D warnings` exits 0 with no
`--keep-going`; `cargo test` matches or beats baseline; the IDE gate reports
zero diagnostics on changed files; every remaining `allow` (workspace or
inline) carries a reason or a dated removal TODO recorded in the tracker;
and the campaign's lessons have been captured (see
`references/learnings-format.md`).
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
