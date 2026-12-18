---
name: local-flake-foundry
description: >-
  Scaffold a new test/build/project dir with the estate's Tiger Style Nix
  flake — pinned nixpkgs, committed lock, nixfmt formatter, checks wired to
  the project battery (+ clippy for Rust kinds) — by hand or through the
  flake-foundry MCP server (scaffold_flake / verify_flake; server
  deployment pending), and verify an
  existing dir's flake against the same conventions. Trigger keywords: flake
  scaffold, new test dir, nix flake template, flake foundry, verify flake,
  nixpkgs pin.
metadata:
  origin_lane: flake-foundry-20261218
  content_label: sfw
---

# Flake Foundry — scaffold and verify estate Nix flakes

Every new test, build, or project dir in the estate starts from a foundry
flake, not a hand-rolled one. This skill carries the conventions, the kind
set as data, and the templates. It has two doors — by hand from this file,
or over MCP through the `flake-foundry` server — and both doors produce
and check exactly the same artefacts. Nix expressions here follow
`local-tiger-style-nix`; Rust kinds follow `local-tiger-style-rust`.

## The one pin

- The fleet has exactly one nixpkgs pin: rev
  `c555305170f8bdcc9d420912c04cdf3d6d61d08c`, of record in
  `skill-runtime`'s `flake.lock` (skill-flakes DESIGN.md §2).
- Every foundry flake takes that rev by full revision in its `nixpkgs`
  input URL. A `flake.lock` naming any other nixpkgs rev is **drift**,
  by definition — not a variant, not an upgrade.
- The pin moves **only** as a batch act: (1) update `skill-runtime`'s
  lock to the new rev, (2) re-snapshot the foundry, (3) re-lock every
  consumer against the new pin. Never move the pin to fix a local
  problem; a pin that blocks real work is escalated as a batch-act
  proposal, not routed around.

## The conventions every foundry flake carries

- **Pinned input by full rev:** `nixpkgs.url =
  "github:NixOS/nixpkgs/<full rev>"`. No branch names, no floating
  `<nixpkgs>`, no channel.
- **`flake.lock` is committed and never hand-edited.** It is generated
  and regenerated only by `nix flake lock` / `nix flake update`. If the
  lock disagrees with the flake, regenerate it; never patch it by hand.
- **Formatter output is the pin's nixfmt:**
  `formatter = forEachSystem (system: (pkgsFor system).nixfmt);`
  declared in every flake, so `nix fmt` is the formatter of record.
- **Checks are wired to the project's own battery:** `checks` runs the
  project's tests (its cargo test battery via the package build, its
  `unittest` suite, its byte-compile), and Rust kinds additionally carry
  a `clippy` check running clippy with `-D warnings`.
- **Rust kinds pin edition 2024** in every `Cargo.toml` they scaffold
  (directly, or via `[workspace.package]` with `edition.workspace =
  true` in members).
- **The devShell carries the kind's tools** — what the battery and a
  human at the keyboard need, nothing more.
- **No symlinked copies.** Scaffolded files are regular files written
  into the target dir; a scaffold is a copy of the template's rendered
  contents, never a symlink back to the skill tree.

## The kind set is data

The kinds live in `references/kinds.json` (spec
`flake-foundry-kinds/1`), not in prose. The current set:

| Kind | Shape | Expected checks |
|---|---|---|
| `rust-crate` | Single Rust crate, edition 2024 | `battery`, `clippy` |
| `rust-workspace` | Rust workspace, edition 2024: core + surface members | `battery`, `clippy` |
| `python` | Python package (flat layout) with a `unittest` battery | `battery` |
| `blender-python` | Blender driver-script dir (estate `/opt/Blender` build) | `battery` |

Each kind entry names its flake template, its skeleton files (path +
template per file; skeleton paths may themselves contain placeholders),
and its `expected_checks`.

**Adding a kind** is a data act, in this order: (1) write the kind's
templates under `references/templates/`, (2) add its entry to
`references/kinds.json`, (3) rebuild the server snapshot from the skill
tree, (4) redeploy the server. A kind that exists in only one of those
places does not exist.

## Door one — by hand

1. Pick the kind. Read its entry in `references/kinds.json` for the
   flake template, the skeleton list, and the expected checks.
2. Copy the kind's flake template from `references/templates/` to
   `<target>/flake.nix`, substituting:
   - `{{NAME}}` — the project name (e.g. `my-probe`);
   - `{{NAME_PY}}` — the name with `-` replaced by `_` (e.g. `my_probe`);
   - `{{NIXPKGS_REV}}` — the pin rev above.
3. Write each skeleton file the same way: take its template, substitute
   the same placeholders (in the file's contents **and** in its path),
   and write it at its skeleton path under the target dir.
4. In the target dir, generate the lock and prove the flake:
   ```
   nix flake lock
   nix fmt
   nix flake check
   ```
   `nix flake lock` creates the committed `flake.lock`; `nix fmt`
   canonicalises `flake.nix` with the pin's nixfmt; `nix flake check`
   evaluates the flake and runs its checks (battery, plus clippy for
   Rust kinds). All three must succeed before the dir is a foundry
   scaffold.

## Door two — over MCP

The `flake-foundry` server (deployment target: primo
`~/.local/share/flake-foundry` — **not yet deployed**; the foundry
programme's server build and deploy steps are pending, so until the
deployment lands, Door one is the route of record) serves the same
templates from a digest-verified snapshot of this skill tree. Its
verbs:

- `scaffold_flake` — does the whole by-hand procedure: renders the
  kind's templates with the same substitutions, writes the skeleton,
  against the same pin.
- `verify_flake` — runs the verify procedure below against an existing
  dir.

Same skill, second door — not a different or lesser route. A scaffold
produced either way must pass the same verify procedure.

## Verify procedure

`verify_flake` runs six checks against a dir; each is also runnable by
hand:

1. **Flake parses** — `flake.nix` exists and evaluates:
   `nix flake metadata` (or any `nix eval` of the flake) succeeds.
2. **Lock present** — `flake.lock` exists beside `flake.nix`.
3. **Pin currency** — the nixpkgs rev recorded in `flake.lock` equals
   the pin of record (`c555305170f8bdcc9d420912c04cdf3d6d61d08c`). Any
   other rev is drift (see Failure handling).
4. **Formatter declared** — the flake's `formatter` output is the pin's
   `nixfmt`, in the shape the conventions above state.
5. **Checks declared for the kind** — the flake's `checks` output
   carries every name in the kind's `expected_checks` from
   `references/kinds.json` (`battery` for every kind, plus `clippy`
   for Rust kinds).
6. **Fmt-clean** — `flake.nix` is unchanged by the pin's formatter:
   `nix fmt -- --check flake.nix` (equivalently, run `nix fmt` and
   confirm no diff).

A dir passes only when all six pass.

## Failure handling

- **Pin drift** (check 3 fails): the dir's lock names a non-pin rev.
  Cure: re-lock at the pin — set the flake's `nixpkgs` input to the pin
  rev and regenerate with `nix flake lock`. If the pin itself blocks
  the work, stop and escalate as a batch act (update `skill-runtime`'s
  lock, re-snapshot the foundry, re-lock consumers) — do not re-pin
  locally.
- **Lock failure** (`nix flake lock` errors, or check 2 fails): the
  lock is missing or not generatable from the flake. Regenerate it with
  `nix flake lock`; never hand-edit or hand-write a `flake.lock` to
  make the failure go away.
- **Fmt drift** (check 6 fails): run `nix fmt` with the pin's nixfmt
  and keep the result. Hand-wrapped formatting that the formatter
  rewrites is drift, not style.
