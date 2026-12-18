---
name: local-video-corpus-acquisition
description: >
  Acquire a video tutorial / technique corpus for reverse-engineering
  study: census a creator's live platform catalogue and its archive.org
  mirrors completely before downloading anything, dedupe the two
  surfaces into unique works on title + duration (never on platform
  id), classify scope by title-level evidence, route each work to its
  archive.org twin where one exists, choose one verified file per work
  from archive.org metadata, tier the set under a volume cap computed
  before any download, and verify every file by size + md5 + sha1 into
  a ledger. Born in the NTRanch lane (the Anime Nyan programme,
  2026-11-02) but the method is lane-neutral corpus engineering and
  applies to any creator / platform pair. Use when building a video RE
  corpus, censusing a creator catalogue across platforms, or planning
  archive.org acquisition for a tutorial set. Trigger keywords:
  tutorial corpus acquisition, archive.org census, cross-platform
  dedupe, creator catalogue census, video RE corpus.
content_label: sfw
---


# Video Corpus Acquisition — census, dedupe, verified download

Proven on the Anime Nyan programme (2026-11-02): working home
`~/workspace/anime-nyan-census-20261102/` (census, matrix and the primo
driver `acquire.py`). Skill-first per the estate doctrine (2026-10-21):
this workflow is a skill, not an MCP server.

Lane and copyright, stated once: this skill was born in the NTRanch
lane, but nothing in the method is lane-specific — it is corpus
engineering for any creator whose work lives on a live platform and in
archive.org mirrors. Acquired videos are study material for reverse
engineering only, never shipped assets. Dossiers and notes summarise
method in our own words; no transcript, frame set, or clip ships.

## 1. Program shape

Five stages, in order, never merged: **Census** both surfaces (§2);
**Dedupe** into unique WORKS (§3); **Classify** scope by title (§4);
**Plan** route, file choice, and volume cap before any download
(§§5–6); **Acquire + verify** per plan, ledger everything (§§7–8).

State at writing (a snapshot, not part of the protocol): acquisition
phase 1 is in flight — Priority 1 headhack plus tier 1 spine and
tier 2 downloading, tier 3 QUEUED-CAP, and the 3 YTDLP-route works
listed but not yet run. Later runs re-derive state from their own
census, matrix, and ledger.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-video-corpus-acquisition/SKILL.md (~2756 est. tokens)
