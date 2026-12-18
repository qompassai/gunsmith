---
name: local-tao-token-efficient-execution
description: Run a long multi-stage agent task cheaply without losing the thread — compile the task into stage cards, run stages in fresh small sessions, keep all state on disk, drive stages with a deterministic script, and never auto-retry. Use for long lane work, batch processing, and any task whose context would otherwise grow unbounded.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `tao-token-efficient-execution` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Method re-authored for estate lane work. The source skill's bundled install.sh is not carried over. -->

# Token-efficient execution

Context is the budget. Structure the work so no session needs to hold all of it.

## Stage cards

Compile the task into stage cards before starting: each card names its inputs (files, not memories), its single job, its outputs (files), and its done-condition. A stage card must be executable by a fresh session that has read nothing else. If a card can't be written that way, the stage boundary is in the wrong place.

## Fresh small sessions, state on disk

Run each stage in a fresh session whose context is the card plus its input files. Everything a later stage needs is written to disk by the stage that produced it — state carried "in the conversation" is state that will be lost, compacted, or misremembered. The disk state is the single source of truth; sessions are disposable.

## Deterministic driver, no auto-retry

A small script (not an agent) sequences the stages: it checks done-conditions, launches the next stage, and stops on failure. Failures are surfaced, never auto-retried — an automatic retry loop converts a diagnosable failure into spent budget and a misleading success. A human or a supervising agent decides whether a failed stage re-runs, and that decision is recorded.

## Estate notes

This is the shape the estate's lane system already approximates (briefs, sealed records, handoffs); the draft's contribution is the discipline of card-first compilation and the no-auto-retry rule stated as law. Claimed savings in the source material (74–91% token reduction) are the vendor's numbers for their workloads — treat as a hypothesis to measure on one estate task before citing.
