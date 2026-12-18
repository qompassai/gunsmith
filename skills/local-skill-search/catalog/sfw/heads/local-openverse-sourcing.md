---
name: local-openverse-sourcing
description: "Source openly licensed media (images and audio) through Openverse with a mandatory verification gate: search results are UNVERIFIED licence claims (leads), and an item becomes usable only when openverse_verify.py confirms the licence on the work's own page at the source provider and writes a per-item terms ledger entry. Use when the Owner wants reference photos, textures, trailer stills, or affirmatively licensed SFX/music discovered beside torori. Openverse does NOT verify licensing itself — never ship, download into a title tree, or catalogue anything on an Openverse claim alone. No video exists in Openverse; audio is thin (Wikimedia Commons, Jamendo, Freesound only)."
content_label: sfw
---


# Openverse Sourcing — search-plus-verification for openly licensed media

## Purpose

One job: find openly licensed media through Openverse **without ever
mistaking a licence claim for licence evidence**. Openverse (WordPress's
successor to CC Search) indexes ~915M images across ~52 sources and
~5.19M audio tracks from exactly three (Wikimedia Commons, Jamendo,
Freesound). Every result carries first-class `license`,
`license_version`, `creator`, `provider`, and a ready-made `attribution`
string. That is a discovery record, not proof — Openverse's own About
page states it does not verify licensing information for individual
works. This skill is the two halves that follow from that sentence:
search emits **leads**; the gate verifies **at the source page** and
writes the check into the per-item terms ledger.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-openverse-sourcing/SKILL.md (~2269 est. tokens)
- scripts/openverse_search.py — 5508 bytes
- scripts/openverse_verify.py — 7530 bytes
