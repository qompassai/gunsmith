---
name: local-lupin-phaedrus
description: >-
  Run the estate revenue pipeline pair: phaedrus (research feed —
  finding_list, finding_get, research_submit, watchlist_list,
  capability_context, revenue_candidate_draft, feed_summary)
  drafts revenue-shaped findings one-way into lupin (revenue
  ledger — opportunity_list, opportunity_get, opportunity_submit,
  capability_list, capability_match, pipeline_summary), both
  lane-scoped and write-narrow by design. Use when filing a
  research finding, drafting a revenue candidate, checking the
  opportunity pipeline, or matching text against the capability
  registry. Trigger keywords: lupin, phaedrus, opportunity_submit,
  revenue_candidate_draft, pipeline_summary, capability_match,
  lane scope, research feed.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: qompass
  content_label: sfw
---

# Lupin × Phaedrus — the revenue pipeline

Sources of record (verified 2026-12-02): primo
`~/.GH/Qompass/lupin` (main `8f39ff3a`) and
`~/.GH/Qompass/phaedrus` (main `1ae11d3b`, version 1.0.0).
Census: SERVERS.md §lupin / §phaedrus. **Version drift on
record:** lupin's `server.json` reads **0.1.1** while SERVERS.md
records the 1.0.0 release landing (26/0 at cut) — treat the
server.json/registry line as stale until re-probed; never quote
a lupin version without naming its surface.

## The seam — one-way, draft-only, by design

- Phaedrus **never writes lupin's files.** `revenue_candidate_draft`
  returns a draft `opportunity_submit` payload; filing it in
  lupin is a separate, visible act.
- Both servers are write-narrow: `research_submit` and
  `opportunity_submit` file candidates into a **scan inbox** —
  neither touches the curated store / validated ledger.
  Promotion from inbox to ledger is a human/curation act
  outside these tools.
- `capability_match` is advisory keyword matching only. It
  never auto-aligns an opportunity.

## Lane scope (Bloch mechanism, SFW statement)

- Lupin entries live in one of two lanes; a caller scoped
  `--lane-scope sfw` can never see the other lane's entries.
  Default scope is `operator` (both lanes) — name the scope
  you launched with in every report; a missing entry under the
  wrong scope is a scope result, not data loss.
- Resources: lupin serves `revenue://ledger`,
  `revenue://capabilities`, `revenue://design`; phaedrus
  serves `research://findings`, `research://watchlist`,
  `research://design` (all text/markdown).

## Workflow

1. Survey: phaedrus `feed_summary` (expect `systems_watched`)
   and lupin `pipeline_summary` (expect `by_status`) — the two
   smoke tools of record.
2. Research side: `finding_list`/`finding_get` for curated
   findings; `watchlist_list` for venues/terms;
   `capability_context` for lupin's vocabulary (read-only).
3. Draft: `revenue_candidate_draft` on a revenue-shaped
   finding; read the draft before filing anything.
4. File: lupin `opportunity_submit` (inbox only), then confirm
   with `opportunity_list` under the **same lane scope**.

## Data roots

- Lupin: `--root` or `REVENUE_ROOT` (default
  `~/workspace/revenue-alignment-20261019`).
- Phaedrus: `--root` or `RESEARCH_ROOT` (default
  `~/workspace/research-feed-20261019`); `--lupin-root` or
  `LUPIN_ROOT` for the read-only lupin side.
- Wrong-root launches answer cleanly against the wrong store —
  verify the root before trusting an empty result.
