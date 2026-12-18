---
name: local-eigenstyle
description: >-
  Operate the eigenstyle MCP server — the Owner's measured writing
  fingerprint as a tool: check_draft (CLOSE / DRIFTING /
  OFF-VOICE / UNRELIABLE verdicts with source number/URL
  accounting), get_exemplars, get_profile, ingest_sample,
  list_corpus, recompute_fingerprint. Use when scoring a draft
  against the server (not the Python reference), adding corpus
  samples with explicit attribution, or previewing a fingerprint
  recompute. Trigger keywords: eigenstyle, check_draft,
  ingest_sample, recompute_fingerprint, fingerprint bands,
  OFF-VOICE, exemplar bank.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: qompass
  content_label: sfw
---

# Eigenstyle — the fingerprint server

Source of record: primo `~/.GH/Qompass/eigenstyle` (main
`24d85841`, workspace/server version **1.0.4**, verified
2026-12-02 — SERVERS.md's 1.0.0 entry is stale). Census:
SERVERS.md §eigenstyle. For *drafting in* the voice, use
`local-owner-voice` (the measured-voice skill); this skill is
for operating the **server** that measures it.

## Surface (6 tools, rmcp modern-era only)

| Tool | Discipline |
|---|---|
| `check_draft` | Verdict + delta + top contributing features + avoid-list hits. With `source_text`/`source_file_path`, every number and URL from the source is accounted for — dropped numbers/URLs are reported, not smoothed over. |
| `get_exemplars` | Verbatim exemplar paragraphs of one genre — the retrieval bank agents draft against. |
| `get_profile` | Readable profile + fingerprint summary (effective values, user-corrected flags), bands, avoid list. |
| `ingest_sample` | Exactly one of `text`/`file_path`/`url`. Title, genre, authorship (`sole`/`blended`) are **required** — attribution is never silently defaulted. Never recomputes the fingerprint. |
| `list_corpus` | Manifest: metadata, word counts, included flags, totals. Smoke tool of record (expect `sample_count`). |
| `recompute_fingerprint` | Recomputes from included samples and re-derives bands. Always `dry_run: true` first — review induced feature deltas and band shifts before applying. |

## Rules

- The three front-ends (MCP `eigenstyle`, `eigenstyle-tui`,
  `eigenstyle-gui`) share one store: `$EIGENSTYLE_HOME`, else
  `~/.local/share/eigenstyle/`. State disagreements between
  front-ends are store problems, not server problems.
- Parity is proven, not assumed: the Rust engine reproduces the
  Python reference's features and bands on the seed corpus
  (checker deltas on held-out pieces are recorded in the tree
  README). If a verdict surprises, check parity before blaming
  the draft.
- `eigenstyle-core` stays on its own published 0.1.0 line; the
  server/TUI/GUI move together. Version claims name which
  crate they mean.
- Ingestion is a corpus act with provenance consequences:
  a blended-authorship sample filed as sole corrupts every
  later verdict. When attribution is unclear, stop and ask.

## Gates

- Smoke: `list_corpus` answers with `sample_count`.
- Any recompute lands only after its dry-run deltas are read
  and recorded; the pre-recompute fingerprint is the rollback
  reference.
