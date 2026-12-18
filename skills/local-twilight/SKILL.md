---
name: local-twilight
description: >-
  Work on twilight, the local-engines front desk: a Rust MCP server
  that detects, catalogs and drives the local model engines on a
  machine (the 0.2.0 tracks surface: twilight_info, engine_detect,
  engine_health, model_census, track_plan, dataset_manifest_create,
  finetune_run, abliteration_run, job_status, job_list,
  artefact_list, artefact_verify — verified at the /opt install
  2026-12-08). Use when editing twilight's checklist or progress
  record, planning the next Slice C stage gate, or working with
  the landed public tree. Trigger keywords: twilight,
  local engines, engine_detect, Slice C, stage gate, CHECKLIST.md.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Twilight — local-engines front desk

A Rust MCP server that detects, catalogs and drives the local model
engines on a machine, built stage by stage toward full studio parity
(the Slice C programme). Stage A1 (core server + engine detection)
is gated and live on the estate workstation; its three tools —
`engine_detect`, `engine_health`, `twilight_info` — are read-only.

## The repo is a progress record first — say so plainly

The public repo `qompassai/twilight` carries the README, licence,
`CHECKLIST.md` and the tracker asset — **no source, no
`server.json`**. The source tree lives in the project's local tree
on the estate workstation, with no remote, by design. The code
mirror lands as a separate gated step, and until it does:

- Never describe the public repo as containing the server.
- Never invent a version surface for it beyond the CITATION.cff
  release stamp (0.1.0, first release).
- Any skill or census claim about twilight's code cites the local
  tree / stage record, not the public repo.

## Gate discipline

- Progress is the checklist: 27 stage gates; the tracker bar moves
  **only on gated evidence** (last recorded: 22% — 6 of 27 gates
  closed, 2026-10-21 — re-measure against `CHECKLIST.md` before
  citing). Every checklist item traces to a stage gate in the
  programme documents.
- A gate closes with evidence (tests, runs, records), never with a
  summary claim. A clean result without its positive control in the
  same session is UNVERIFIED.
- New stages keep the A1 posture until a gate says otherwise:
  read-only tools first; anything that drives an engine (start,
  stop, load) is a mutation surface needing its own gate design
  before it is built.

## Working rules

- Check `CHECKLIST.md` in the repo of record before proposing stage
  work — the next gate is the one the checklist names, not the one
  that looks interesting.
- The code-mirror landing, when commissioned, is a publication act:
  full-history sweep before the first push, in the signet
  publication pattern, and a README correction in the same act
  (the "source lives locally" paragraph is struck when it stops
  being true — rule 13).


## Install of record (/opt) — 2026-12-08 (supersedes the progress-record section above where they disagree)

The surface of record is the /opt install on primo:
`/opt/twilight/bin/twilight` (sha256 `a3387af2…`),
version 0.2.0, built from the tracks line
`pax/twilight-tracks-20261203` @ `aa4f974`, which was
pushed to GitHub on 2026-12-08 — the "source lives
locally, no remote" state described above ended with
that landing. Sessions open with `server/discover`
(an initialize is answered with the era-guard error
and the session closes; discover is the designed
opening, per the server's own instructions string).
Verified 2026-12-08 from the /opt path: **12 tools**
(twilight_info, engine_detect, engine_health,
model_census, track_plan, dataset_manifest_create,
finetune_run, abliteration_run, job_status, job_list,
artefact_list, artefact_verify) — the read-only A1
posture above is superseded for the installed build:
the run tools execute as gated jobs. Registry pair:
`/opt/twilight/specs/server.json` +
`/opt/twilight/specs/agent-card.json` (Twilight / 0.2.0
/ ai.qompass/twilight). Twilight ships no config
artefacts; `/opt/twilight/config/` stands empty by
design.
