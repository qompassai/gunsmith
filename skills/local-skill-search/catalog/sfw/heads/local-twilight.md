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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-twilight/SKILL.md (~1014 est. tokens)
