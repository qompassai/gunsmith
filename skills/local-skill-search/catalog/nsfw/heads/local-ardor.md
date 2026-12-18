---
name: local-ardor
description: >-
  Operate or develop ardor, NTRanch's game/app maker MCP server
  (138 tools as of the 0.3.0 landing — mechanically re-derived
  from src/contracts.rs, the census of record, and verified against
  the /opt install's tools/list on 2026-12-08):
  start a new ardor project, Genesis defaults and name clearance,
  project creation with the age-gate invariant, cast and canon,
  canon census, scenes, dialogue and safety surfaces, register a
  portrait lock, keeper-chain registry ops, the media-instrument
  groups 11-16 (colour, sheet, clip verify, rig, verdict pack,
  paint, vector), release handoff to 47 channels, and channel
  credential references. Use for any ardor tool call, any new
  NTRanch title's scaffolding, or any refusal from its write gate
  (secret_value_refused, auth_kind_mismatch, canon_unverified,
  census_stale). Trigger keywords: ardor, create_project,
  record_default_ruling, record_clearance_sheet, run_canon_census,
  register_portrait, lock_portrait, register_chain,
  prepare_handoff, publish_preflight, colour_sample, sheet_build,
  verdict_pack_build.
origin_lane: ntranch
content_label: nsfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Ardor — game/app maker, gated

Ardor is NTRanch's authoring MCP server (repo `NTRanch/ardor`,
Registry name `io.github.NTRanch/ardor`): one authoring surface
for building adult (18+) games and apps end to end — project
scaffolding, cast/canon, scenes/systems, structured adult
dialogue + reactions, story/levels, content-safety systems,
asset routing/provenance, deterministic playtest QA, release
handoffs to 47 verified channels, and channel credential
*references* (never values). Tagline: *Works of passion for
passionate people.* Licensed Apache-2.0.

- **Version of record: 0.2.0, development register** —
  `ardor/Cargo.toml`, root `server.json`, and
  `.well-known/agent-card.json` all agree. (crates.io carries an
  earlier 0.1.0 / 1.0.0–1.2.0 line as published history; the next
  publish follows the dev register.)
- **Tool census of record: `ardor/src/contracts.rs`** — the
  single-source contract table (name + description + schema per
  tool). `server::tool_definitions` projects it into
  `tools/list`; `tools::dispatch` validates argument keys
  against the same table; parity is gated by
  `ardor/tests/contract_parity.rs`. **95 tools / 19 groups** (0.3.0
  landing, 2026-12-02; `tools/check_tool_census.py` in the repo
  re-derives the counts and fails on prose drift).
  The README's "49 tools / ten groups" and the CHANGELOG's
  "66 tools" are stale prose — never cite them; read the table.
- **Protocol: modern MCP era only (`2026-07-28`)**, rmcp 3.8.
  Legacy `initialize` is refused at the stdio front door with
  `-32022`. State rides on explicit arguments, never on
  protocol-session affinity.
- **Home:** one directory per project plus the studio-level
  channel-account document. Defaults to `$ARDOR_HOME`, else
  `$HOME/.local/share/ardor`. Run:
  `./target/release/ardor [--home <dir>]` (Rust pin in
  `rust-toolchain.toml`, nightly-2026-09-25).
- **Companion:** the Kotlin `ardor-companion/` re-runs the
  safety audit, age-gate check, deterministic replay, and
  channel artifact readiness on Android; its replay hash matches
  the server's byte-for-byte. QA module is debug/QA-only and is
  excluded from release artifacts by construction.
- **Boundary:** ardor is an authoring/project-state server —
  not a runtime, not an orchestrator, not a publish certifier.
  It prepares handoff records; executors (butler for itch.io,
  slipway for Android channels, manual elsewhere) release.

## Write-gate refusal discipline — read first

Every canonical write passes a pure `decide()`-class gate
before any mutation: canon locks, consent coverage,
declared-reference checks, and the safety invariants are
enforced there. **A refused write leaves the on-disk project
state byte-identical** (proven by the integration suite) and
returns a typed error with a stable code. Discipline:

- A refusal is final for that payload. Never retry a refused
  write in altered form to sneak past the gate; fix the named
  cause (missing ruling reference, unresolved reference,
  frozen cell, failed audit) and resubmit honestly.
- Unknown argument keys are refused at dispatch — the contract
  table is the only key set. Do not invent tools or arguments;
  if a tool is not in `contracts.rs`, it does not exist.
- Agents must not invent rulings. Genesis rulings, canon
  amendments, portrait locks, and chain activations all require
  a recorded ruling reference — an attestation the caller
  supplies, never a value the agent fabricates.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-ardor/SKILL.md (~5954 est. tokens)
