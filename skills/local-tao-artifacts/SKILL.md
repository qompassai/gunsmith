---
name: local-tao-artifacts
description: Keep a job's spec and its run record as typed artifacts with fixed schemas — a spec bundle that fully describes the intended work, and a job record with a closed status vocabulary — so any later reader (human or agent) can reconstruct what was asked, what ran, and how it ended without reading chat. Use for training, batch, benchmark, and lane jobs.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `tao-artifacts` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Schema discipline re-authored to estate record conventions. -->

# Typed job artifacts

Two artifacts per job, both files, both schema-shaped:

## Spec bundle (before the run)

A nested document (never flat dotted keys — nesting is the structure) carrying: the job kind; full inputs with paths and hashes; the complete configuration as data, not prose; resource claim; success and failure conditions; the record location this spec will produce. If it isn't in the bundle, it wasn't specified — later claims about intent are checked against the bundle, not against memory.

## Job record (during and after)

One record per run, updated in place, with a **closed status vocabulary**: `queued`, `running`, `succeeded`, `failed-infra`, `failed-program`, `cancelled`, `blocked`. No synonyms, no free-text statuses — a status outside the vocabulary is a schema violation, because downstream tooling (trackers, sweeps, rollups) reads these mechanically. The record carries: spec reference, start/end times, the exact command as run, log paths, outputs with hashes, and the failure classification where applicable.

## Rules

- Artifacts are append-respecting: corrections are dated amendments, never silent rewrites (estate rule 13 applies to verdicts recorded here).
- A job with no spec bundle is a chat act, not a job — fine for small work, and labelled as such.
- Schemas change by versioning the artifact type, not by quietly adding fields; readers must be able to reject an unknown version loudly.
