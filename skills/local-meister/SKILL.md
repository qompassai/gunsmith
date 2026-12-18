---
name: local-meister
description: >-
  Work on Meister, the Qompass lane's SFW game-maker MCP server
  (ai.qompass/meister): project spine above lumen — scaffold, canon,
  authored content, media handoff, playtest and release handoff for SFW
  titles as structured game data with provenance, behind a decide()-class
  gate on canonical writes. Use when editing meister code, docs or tests,
  adding or changing a meister tool, checking its bundled canon-core
  parity, syncing its version surfaces (Cargo.toml / server.json /
  agent-card), or deciding whether a capability belongs in meister,
  lumen, phlow or slipway. Trigger keywords: meister, ai.qompass/meister,
  SFW game maker, project spine, canon gate, meister-console.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Meister — the SFW game-maker MCP

Meister is the project spine above lumen: one maker surface for
building SFW games end to end (teaching games, the puzzle line,
narrative games, future Qompass titles). It is an authoring and
project-state server — **not** a runtime/orchestration replacement
for phlow, **not** a media engine (that is lumen), **not** a
publishing surface (that is slipway). Repo: `qompassai/meister`,
primo mirror `~/.GH/Qompass/meister`. Rust on rmcp, MCP modern era
only (2026-07-28), fleet rmcp pin `=3.8.0`.

## Lane law (Bloch, absolute)

- Meister is the SFW counterpart to the NTRanch lane's maker MCP.
  The pair share a spine and a shape and **nothing else crosses**:
  no content, no records, no canon data.
- Meister skills and records carry SFW mechanism only. Canon *data*
  is lane-local by ruling; the bundled `canon/demo-canon.json` is a
  synthetic fixture (single fixture entry), never a fleet record.
- Canonical writes pass a decide()-class gate before they land;
  a refused write leaves state byte-identical.

## Placement test (before adding anything)

1. Holds authored project state across sessions, or enforces a
   canon/lane decision? → meister.
2. Media generation/conversion, deterministic evaluation? → lumen
   (meister routes the work and records the handoff).
3. One-shot, stateless, no enforcement need? → a skill, not a tool.
4. Release/publish act? → slipway / the title's publish skill.

## Bundled canon-core parity

Meister bundles a vendored `canon-core` copy at
`crates/canon-core/` (plain path dependency — not a workspace
member, so the root test run does **not** execute the crate's own
unit tests; the parity gate in `tests/canon_parity.rs` is the
binding check). Parity discipline:

- The pin of record is the tree hash in `canon/README.md` and
  `crates/canon-core/PARITY.md`. Current pin (strengthened
  statistic, landed 2026-12-02): tree hash `e64fa2bd…`, superseding
  `d83a5c1a…` — the superseded pin stays visible in the README,
  struck as superseded, never silently replaced.
- A parity update changes exactly: `PARITY.md`, `src/lib.rs`,
  `src/main.rs` in the vendored crate, the parity gate, and
  `canon/README.md`. `Cargo.toml` of the vendored crate and the
  host's `Cargo.lock` do not move when the crate version/deps are
  unchanged.
- Verify from a pristine export of the landed main, not a working
  tree: vendored tree hashes to the pin, registry fixture sha256
  unchanged, `--locked` suite green, and the CLI battery through
  the host's own bundled copy (verify → on-model ON-MODEL →
  channel-swapped DRIFT FLAGGED → amend without a ruling refuses,
  exit 3, registry byte-identical after).
- Never edit the vendored copy in place to "fix" it — it is a copy
  of the crate of record; fixes land there first and re-vendor.

## Version surfaces

Version of record lives in the root `Cargo.toml` and must agree
with both `server.json` version fields and
`.well-known/agent-card.json`. Development register (SemVer 0.x)
until the Owner crosses registers — gates green + public surface
stable across two consecutive releases + Owner ruling, all three.
A version move is a repo landing only; crates.io / MCP Registry
republication needs its own Owner authorization
(see `local-mcp-publish-verify` for the surface-sync procedure).

## Working rules

- Primo mirrors are parked on side branches with untracked files —
  never build or measure in the mirror. Work in a fresh worktree or
  clone off the live remote head, verify the head via the GitHub
  API first, and land via the Git Data API (non-force, read-back).
- State the expected suite arithmetic **before** the after-change
  run (baseline at the landed head, plus the named delta), then
  count mechanically. A clean result without its positive control
  in the same session is UNVERIFIED.
- `meister-console` is the hand surface over meister's own MCP
  (dual-usability: every capability drivable through code and by
  hand); a tool only one surface can drive is incomplete.


## Install of record (/opt) — 2026-12-08

The surface of record is the /opt install on primo:
`/opt/meister/bin/meister` (sha256 `caee2924…`), built
from qompassai/meister main `2e377da9`. Verified
2026-12-08 by modern-era handshake from the /opt path:
**4 tools** (meister_project_inspect,
meister_project_list, meister_canon_check,
meister_lane_check). The installed version pair is
`/opt/meister/specs/server.json` **0.5.0** +
`/opt/meister/specs/agent-card.json` 0.5.0 — the card in
the mirror's checked-out side branch says 0.7.0 and
describes that branch's broader surface; it is not the
installed pair and must not be cited for the install.
Meister ships no config artefacts; `/opt/meister/config/`
stands empty by design.
