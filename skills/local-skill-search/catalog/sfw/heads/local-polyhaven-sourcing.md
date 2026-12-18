---
name: local-polyhaven-sourcing
description: "Source CC0 HDRIs, PBR textures, and 3D models from Poly Haven by per-asset ingest through the official API: search the catalogue for a named need (results are UNVERIFIED-CLAIM leads), then fetch ONE selected asset through a fail-closed gate that confirms the CC0 assertion on the asset's own page, downloads via dl.polyhaven.org, checks MD5 against the API and records SHA-256 in a per-item terms ledger. Use when the Owner or a lane needs environment lighting, ground/surface textures, or prop models for torogao/lumen environments or trial titles. NEVER bulk-download or mirror the catalogue — Poly Haven's site terms bar scraping/data-mining even though the assets are CC0; per-asset ingest is the only shape this skill offers."
content_label: sfw
---


# Poly Haven Sourcing — per-asset CC0 ingest with a verification gate

## Purpose

One job: bring Poly Haven's CC0 HDRIs, textures, and models into the
estate **one named asset at a time, with the licence evidence filed**.
Poly Haven's own position is that every asset it publishes is CC0 —
any purpose including commercial, no credit required, redistribution
allowed (verified in the batch-6 review from the project's licence
page, and re-verified per asset by the gate below). But the site's
terms bar scraping and data-mining, so the estate's route is the
project's official API and download host, at ordinary-use rates, for
assets a consumer has actually named. The batch-6 verdict this skill
executes: ADOPT, per-asset ingest with licence records — the
torori-style ledger discipline, not a bulk scrape.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-polyhaven-sourcing/SKILL.md (~2002 est. tokens)
- scripts/polyhaven_fetch.py — 9689 bytes
- scripts/polyhaven_search.py — 3840 bytes
