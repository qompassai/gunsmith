---
name: local-doujin-corpus
description: >
  Build and govern the estate's hypnosis/mind-control doujin corpus:
  census a source listing, screen every work fail-closed for adult
  coding, extract facial expressions, dialogue, and plot devices from
  cleared works into per-work corpus files, register genuinely new
  expressions as candidate face codes, and tier every work honestly
  for provenance (analysis corpus vs training-cleared). Reuses the
  legal NSFW scraper's canonical blocklist screen and manifest
  discipline rather than forking them. Use when censusing or
  extracting from doujin listings (doujins.com or a successor
  source), screening a work for the corpus, writing or checking
  corpus files, or deciding what corpus material may feed LoRA /
  fine-tuning work. Trigger keywords: doujin corpus, hypnosis
  doujin, mind control tag, expression inventory, dialogue corpus,
  plot devices, corpus screen, new faces, danbooru, animated
  works, animation atlas.
---


# Doujin Corpus — census, screen, extraction

Commissioned by the Owner 2026-10-27 (whole Mind Control tag on
doujins.com; scope amended same morning from page 1 to the full
tag). Working home: `~/workspace/hypnosis-doujin-corpus-20261027/`.
Skill-first per the estate doctrine (2026-10-21): this workflow is
a skill, not an MCP server — see §7 for the graduation trigger.

## 1. Program shape

Four stages, in order, never merged:

1. **Census** — enumerate the source listing completely (every
   page, every work: title, work URL, tags, page count where
   shown). A census is complete only when the listing's last page
   is reached; partial coverage is reported as exact counts, never
   rounded into "done."
2. **Screen** — an adult-coding determination per work (§3).
   Nothing is extracted from a work before its determination.
3. **Extraction** — per cleared work, the four corpus files (§4).
4. **Tiering** — every work carries a provenance tier (§5) that
   governs what its extracted material may be used for.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-doujin-corpus/SKILL.md (~5927 est. tokens)
