---
name: local-kenney-sourcing
description: "Source Kenney game-asset kits (kenney.nl — 2D sprites, 3D kits, UI, audio) with a mandatory verification gate: search results are UNVERIFIED licence claims (leads), and a kit becomes usable only when kenney_fetch.py confirms the CC0 assertion on that kit's OWN page, downloads that one kit through the site's own free-download flow, cross-checks the zip's bundled licence file, and writes a per-item terms ledger entry with the SHA-256. Use when the Owner wants coherent shippable kits for build-ahead trial titles (torogao/lumen/ardor) or meister example content. Kenney also hosts/sells non-CC0 content (the paid All-in-1 bundle, the Kenney logo) — never ship, download into a title tree, or catalogue a kit on the site-wide CC0 position alone."
content_label: sfw
---


# Kenney Sourcing — search-plus-verification for CC0 game kits

## Purpose

One job: bring Kenney kits into the estate **without ever mistaking
a licence position for licence evidence**. Kenney's support page
states that all game assets on the asset pages are public domain
(CC0), free for commercial use, attribution optional. That is a
site-wide position, not per-kit proof — and Kenney also sells a paid
All-in-1 bundle and reserves its logo. This skill is the two halves
that follow: search emits **leads**; the gate verifies **on the
kit's own page**, downloads that one kit, and writes the check into
the per-item terms ledger.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-kenney-sourcing/SKILL.md (~2018 est. tokens)
- scripts/__pycache__/kenney_fetch.cpython-312.pyc — 16827 bytes
- scripts/__pycache__/kenney_search.cpython-312.pyc — 8601 bytes
- scripts/kenney_fetch.py — 14537 bytes
- scripts/kenney_search.py — 5869 bytes
