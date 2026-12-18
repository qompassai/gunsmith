---
name: local-spina
description: >-
  Drive spina, the estate's Spine-format transcoder (reader/writer
  crate of record, qompassai/spina), from its /opt install: the
  census/transcode/verify/oracle/selftest CLI, the version-gated
  reader surface (4.2 binary primary; 4.3 binary a narrowed
  refusal), and the corpus census of record. Use when transcoding
  or verifying Spine skeleton artefacts, censusing a Spine corpus,
  or checking what spina will and will not read. Trigger
  keywords: spina, spine-transcode, spine skeleton, SPN-READ,
  selftest, census 249/253.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Spina — Spine transcoder (install of record)

## Install of record (/opt) — 2026-12-08

- Binary: `/opt/spina/bin/spina` (sha256 `bd0c4774…`),
  version 0.1.0 (Cargo.toml; the package and binary are
  both named `spina`). The binary also answers to the
  name `spine-transcode` (identical bytes). Built from
  qompassai/spina; the M7 rung is landed locally at
  `02cfec2` (unpushed at census time).
- Home: `/opt/spina/` — migrated 2026-12-08 from
  `/opt/spine-transcode` (which remains as empty
  directory shells; PATH in both shells points at
  `/opt/spina/bin`).
- Config: none by design. The spec of record is
  `/opt/spina/specs/README.md`; card at
  `/opt/spina/specs/agent-card.json`.

## Surface

CLI subcommands: `census`, `transcode`, `verify`,
`oracle`, `selftest`. There is no `--help`/`--version`
flag (an unknown command is the answer). Smoke of
record: `spina selftest` → ALL PASS from the /opt home.

Reader state of record (2026-12-08): corpus census
249/253 decoded; binary 4.3 is a narrowed refusal
(`SPN-READ-VERSION-43BINARY` — no census specimen
exists); 4.3 JSON reads 44/44; AURA trailers stay
refused (fixed 7-byte trailer, semantics unadjudicated).
The writer sequence (4.2 binary first) is a separate
build programme; this skill records the installed
reader/transcoder surface.

## Census integrity

Filenames are data: enumeration is NUL-delimited only; a filename
never passes through an unquoted shell expansion; where a count is
a gate figure — the corpus census above all — it is reportable only
after two mechanically independent enumerations agree (the
local-census-reconcile driver or equivalent), and a surprising
count is treated as a harness defect until reconciliation proves
otherwise. (This skill's own landing supplied the evidence: an
ad-hoc shell loop word-split space-bearing filenames and reported
246/260 against a true 249/253.)
