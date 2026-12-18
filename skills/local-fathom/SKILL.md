---
name: local-fathom
description: >-
  Drive fathom, the estate's reverse-engineering MCP server, from
  its /opt install: profile-based tool surfaces (core 17 tools by
  default; apple/art/games/ghidra/js/managed/media/observe/web
  packs; full = 292 tools), the folded-in model-intake gates
  (scan_gguf_artifact, scan_model_artifact), and the handshake
  discipline for its modern-era-only rmcp face. Use when a lane
  needs fathom's census, extraction, disassembly, or intake-scan
  tools, or needs to know which profile a surface lives in.
  Trigger keywords: fathom, fathom serve, --profile,
  scan_gguf_artifact, scan_model_artifact, tools/list census.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Fathom — the RE MCP server (install of record)

## Install of record (/opt) — 2026-12-10

- Binary: `/opt/fathom/bin/fathom` (sha256 `e7a398a0…`),
  version 0.2.0 (server.json pair: Fathom /
  ai.qompass/fathom), built from main `4d03fbaa`
  (the serve-verdict composition landing, refreshed
  2026-12-10; prior install was main `fe3712b`,
  sha `9207c953…`, the corpus-screen intake fold
  landing of the same day). The MANIFEST §7.2 install
  record (main `d2205af`, 8 core tools, sha `5aa9918a…`)
  is superseded by these landings — do not cite it.
- Companion: `/opt/fathom/tools/fathom-tui` (sha256 `f5c1c2fc…`).
- Config: none shipped. The server reads an operator-local
  fathom.toml; `/opt/fathom/config/` stands empty by design.
- Card: `/opt/fathom/specs/agent-card.json` (sha256
  `c6180e3a…`; regenerated from the installed binary,
  2026-12-10: 272 total tools full profile / 15 default;
  joins the server.json pair; carries the per-profile
  skill census).

## Surface — verified 2026-12-08 from the /opt binary

Default (core) profile: **14 tools** — the eight core
RE tools plus the folded-in intake gates
`scan_gguf_artifact` and `scan_model_artifact` (the
standalone /opt gguf-radar and model-gate installs are
the same gates in CLI form; see local-gguf-radar and
local-model-gate) plus the four corpus-screen intake
tools on the core spine — `intake_declare` and
`intake_verify_declaration` (read-class),
`intake_preflight` and `intake_screen` (execute-class,
default-deny) — landed with the intake fold,
2026-12-10. Full profile: **271 tools** (verified
2026-12-10 from the /opt binary: doctor reports total 271,
available 270, 1 not_implemented; the 262nd and 263rd tools are census_uasset,
landed with the loose-.uasset rung, and census_zen_package,
landed with the Zen/IoStore front-end — READINESS rows 9 and 2;
the 264th–267th are the C-12 MV conversion rung —
convert_mv_desktop, verify_mv_desktop, transcode_mv_audio,
convert_mv_android — execute-class and default-deny;
the 268th–271st are the four intake tools above).
Per-pack totals (core + pack): apple 16, art 19,
games 105, ghidra 138, js 20, managed 15, media 23,
observe 27, web 20 (per-pack totals re-measured
2026-12-10 from the refreshed binary; every pack moved
+4 with the intake fold's core-spine tools, on top of
the earlier games moves across the .uasset, PCK, Zen,
and MV landings).

## Surface — refreshed 2026-12-10 (supersedes the counts above)

The 2026-12-08 section above stands as its dated evidence
record; its counts are superseded by the refreshed /opt
build (main `4d03fbaa`, the serve-verdict composition
landing). Per §8 of
`~/workspace/sglang-fleet-20261208/INTEGRATION.md` (fan-out
lane A, 2026-12-10): default profile **15 tools** / 0
not_implemented; full profile **272 total** — 271
available + 1 not_implemented. The +1 on both surfaces is
`scan_serve_verdict`, the serve-verdict surface that
landed with that composition.

## Handshake discipline

Modern era only. Open with initialize at protocolVersion
`2026-07-28` carrying the `_meta` protocol fields; the
server answers with the era-guard error object whose
data names the requested version as supported — the
session then proceeds, and every later request must
also carry `_meta` or it is refused. Re-probe the
installed binary before citing any count; a count from
memory is not evidence.

## Surface — refreshed 2026-12-16 (supersedes the counts above)

Re-probed firsthand from the /opt binary (modern-era
`server/discover` + `tools/list`, protocolVersion
`2026-07-28`): binary sha256 `c9e1bbbd…` (the 2026-12-10
install pin above is superseded), server version 0.2.0,
server.json generated-from sourceCommit `f9c1319`
(2026-12-16). **Full profile: 292 tools.** Explicit
`--profile core`: **17 tools** (the 2026-12-10 core set
plus `build_reconstruction_obligation_ledger`,
`census_combined_app`, `compare_artifacts`,
`delete_reconstruction_proof`, `export_evidence_bundle`,
`intake_cue_translation`, `session_info`, `spec_record`,
`verify_evidence_bundle`, `verify_reconstruction_proof`
— the core spine is no longer only the eight RE tools
plus intake/scan gates). Per-pack totals (core + pack),
re-measured the same day: apple 19, art 22, games 123,
ghidra 141, js 24, managed 18, media 28, observe 30,
web 23. Caveat: a bare `fathom serve` on primo currently
answers the full 292, because the operator XDG config
(`~/.config/fathom/fathom.toml`) sets
`tool_profile = "full"` — always name `--profile`
explicitly when a profile's count is the claim.

## Adjacent skills

`local-fathom-dyn-census` (the gdb dynamic-census lane)
and `local-fathom-game-extract` (game extraction) are
procedure skills that run on top of this surface; this
skill is the install/surface record they share.
