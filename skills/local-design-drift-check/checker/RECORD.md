# design_drift_check — Record

- **Commissioned:** 2026-12-09 12:12 PT (Owner ruling: adopt the
  design-drift-check skill AND commission its checker build).
- **Spec of record:** `~/workspace/custom-skills/local-design-drift-check/SKILL.md`
  (+ `references/finding-tiers.md`, `references/signature-starter.md`),
  with the lock format from `local-design-lock`'s
  `references/lock-format.md`.
- **Deliverable:** the `design_drift_check` crate in this workspace —
  the checker the skill's contract describes. Zero-dependency Rust,
  `#![forbid(unsafe_code)]`, edition 2024, deterministic, read-only,
  offline, explicitly NOT an MCP server (estate checker idiom:
  schisma / pool_gate / decision_scan).

## 1. What was built

- **CLI** (`src/main.rs`): `--lock <DESIGN.md>` (required),
  `--tokens <file>` (repeatable), `--catalogue <file>`,
  `--changed [--root <dir>]` (git diff against HEAD), positional
  file list, `--registry`, `--version`. Exit codes per the contract:
  0 = no `must`, 1 = `must` present, 2 = baseline/inputs
  missing/invalid (loud, on stderr, never a silent pass).
- **Report**: `baseline:` line naming the lock, the static-check
  blind-spot note, findings as `path:line  message  [id]` grouped
  by tier (must, drift, taste), a `[kept as theirs]` section for
  lock-declared material present in the surface, a `[coverage]`
  section naming rule classes that could not run and why, and the
  score line last (`score: N (band) — must a, drift b, taste c`;
  weights must=5, drift=2, taste=1; bands 0 clean, 1–10 light,
  11–25 noticeable, 26+ heavy). Same tree + same lock + same
  invocation → byte-identical report (pinned by a twin-run test).
- **Registry as data** (`registry.tsv`, embedded at build time):
  id · tier · applies-to · pattern-class · evidence · observed
  instance. Tiers are read from the registry by the matchers, never
  hardcoded per-matcher; an integrity test asserts registry ↔
  matcher parity both ways and that every signature carries a
  recorded observed instance, per the skill's registry discipline.
- **Lock parser** (`src/lock.rs`): the DESIGN.md section format —
  palette values/roles, Space base+steps, Shape radii + pill, Type
  sizes + minimum, Platform services + portal declaration, and
  kept-as-theirs candidate lines. A file with no recognisable lock
  section is refused (exit 2): checking against nothing would be a
  silent pass.
- **Token evidence** (`src/tokens.rs`): `--tokens` files, CSS
  `:root` blocks, Slint `global` theme properties, and the lock's
  palette. WCAG 2.x contrast computed from token values.
- **Matchers** (`src/scan.rs`): all twelve starter signatures
  (DD-01…DD-12), the unresolvable-token must (DD-13, §3 below), and
  the portal rule class (P-01/P-02). Signatures match *resolved*
  values: `var(--x)` is resolved through the token set before scale
  checks, and a colour literal carried by a local variable (defined
  outside any token source) is still a raw literal — both pinned by
  adversarial tests.

## 2. Gates (all run on hatch, 2026-12-09)

Toolchain of record (matrix `~/workspace/night-hardening-20261208/T-B/MATRIX.md`,
Rust row: rust-analyzer / rustfmt / clippy, per-project pin):
`rust-toolchain.toml` pins `nightly-2026-10-30` (rustc 1.101.0-nightly
92b5b8c87) with rustfmt + clippy components — the same pin as
pool_gate. Builds ran with `RUSTC_WRAPPER=` (hatch's sccache Redis
backend refuses connections; standing hatch note) and the sandbox
clang links restored via `~/workspace/bin/ensure-sandbox-clang`
(they had been wiped by a VM restart; the cargo config names this
cure).

| Gate | Command | Result |
|---|---|---|
| build | `cargo build` + `cargo build --release` | PASS |
| format | `cargo fmt --check` | PASS (clean) |
| lint | `cargo clippy --all-targets -- -D warnings` | PASS (0 warnings) |
| LSP | `rust-analyzer diagnostics .` | 0 errors (weak warnings only: the CLI's standing `#[cfg(test)]` inactive-code notices + one style hint) |
| tests | `cargo test` | **33/33 PASS** — validation 10, adversarial 23 |

Test split (estate convention): `tests/validation.rs` — the
conforming surface passes with score 0, kept-as-theirs listing,
coverage naming, report shape (score line last), CLI twin-run
byte-identity, registry integrity, WCAG reference values
(black/white = 21.0), score bands, lock-scale parsing.
`tests/adversarial.rs` — every drifted fixture variant fails by
name at its pinned `path:line` with the contract exit code;
missing lock → exit 2; a prose file as lock → refused; no inputs →
exit 2; the anti-fooling pair (local-variable literal still
flagged; a `var()` resolving off-scale still flagged); a hex in a
comment is prose and produces no finding; `--changed` against a
real git repo checks exactly the working-tree diff.

## 3. The frozen fixture

`fixture/` is the regression fixture of record. `pass/` is a
complete conforming surface (lock + CSS tokens + CSS + Slint theme
+ Slint screen + a Rust host file wiring the declared file-chooser
portal service) — verdict: score 0, exit 0. `kept/` proves declared
gradient/blur material is listed as kept, never flagged.
`noplatform/` proves a missing Platform section is *named* in the
coverage section, not passed over. `fail/<case>/` carries one
drifted variant per signature class (dd01–dd13, p01, p02), each
failing by name at the line the registry cites as its observed
instance. Fixture verdicts are asserted exactly in the tests, so a
matcher change that moves a verdict breaks the build.

## 4. Deviations from the skill spec — named, smallest form

1. **DD-13 added.** `finding-tiers.md` names "unresolvable token"
   as a `must`-class defect, but the starter set gives it no DD
   number. It is registered as DD-13 with its fixture instance
   cited, rather than folded into another signature or dropped.
2. **DD-02 is CSS-only in this build.** The starter set's Slint
   evidence ("focus chain declared") has no decidable static shape
   in a `.slint` file — Slint focus is runtime behaviour of the
   focus chain, not a declaration a text scan can falsify. The
   registry records DD-02 as applies-to `C`. The Slint arm lands
   when a real observed instance gives it a falsifiable shape,
   under the registry discipline.
3. **DD-08's decidable arms are exact-shape matches.** With a
   structural catalogue (a `.slint` components file or a `.css`
   class file), the checker flags (a) a Slint element subtree whose
   descendant-element multiset exactly equals a catalogue
   component's, and (b) a CSS class re-declaring a catalogue
   class's exact property set (≥4 properties). A names-only
   catalogue cannot support the check; that absence is reported in
   the coverage section, not passed over. Near-miss re-implementa-
   tions (same component, one element different) are not caught —
   named here as the checker's blind spot for this signature.
4. **P-02 service wiring is marker-based.** "No adapter call" is
   decided by per-service adapter marker sets (portal crates,
   platform picker/notification APIs) scanned over the checked
   host files. A surface that wires a declared service through an
   API outside the marker sets will draw a false P-02; the cure is
   a marker-set extension with the observed instance recorded,
   per registry discipline.
5. **Lock parsing is line-oriented prose extraction.** The lock
   format is human prose with machine-checkable facts embedded;
   the parser extracts values by section and keyword (including
   the format's explicit `services: none` value). A lock that
   buries its scales in unusual phrasing can under-declare, which
   surfaces as coverage notes (DD-06/07/12 not run), never as a
   silent pass.
6. **Comment handling.** CSS `/* */` and Slint/host `//` comments
   are stripped before scanning (line numbers preserved): a value
   in a comment is prose about the surface, not part of it. The
   skill's anti-fooling rule is honoured where it has teeth —
   values hidden in *variables* are resolved and checked (§1).
   `//` stripping does not track string literals; a `//` inside a
   string in a checked host file would truncate that line's scan.
   No estate surface in the fixture set carries one; named here.

## 5. Repo home — DECISION-OWED → RULED

DECISION-OWED: id=design-drift-check-repo-home | question=where does the design_drift_check crate live long-term (its own qompassai repo, folded into a fleet host per the tranche-2 fold-mapping precedent, or carried under a local-design-drift-check skill like lane_record_check)? | cost=the crate sits in this workspace, gated and committed locally, until ruled; no push has been made or is implied.

DECISION-RULED: id=design-drift-check-repo-home | date=2026-12-09 | ruling=skill-carried, with the design-drift-check skill (the lane_record_check pattern) — the crate moves to `~/workspace/custom-skills/local-design-drift-check/checker/`, carrying its git history; no own repo, no fleet-host fold.

The crate's interim home was this workspace
(`~/workspace/design-drift-checker-20261209/`), one local commit,
no push — the same posture as pool_gate before it. On the ruling
above it moved to the skill directory (2026-12-09); this RECORD.md
travels with the crate and now lives in `checker/` beside the
source. Gates were re-run in the new home with identical verdicts
before the old workspace tree was removed.
