---
name: local-ntr-corpus
description: >-
  Admit an item to the ntr corpus, or version its catalogue:
  Tier-P / Tier-I / Tier-X admission under _standards/ADMISSION.md,
  manifest + SHA-256 verification, Danbooru-vocabulary tags/ratings
  and structured captions, Hugging Face push preflight, struck-material
  quarantine, and catalogue versioning (current: catalogue v8, 601
  rows in _catalog/, derived-from-recorded-evidence only, prior
  version never written). Use when admitting, screening, cataloguing,
  or pushing NTRanch/ntr-corpus material. Not the doujin corpus
  (local-doujin-corpus) or video study corpus. Trigger keywords:
  ntr corpus, admit an item to the ntr corpus, Tier-P, catalogue v8,
  catq, corpus admission.
origin_lane: ntranch
content_label: nsfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# NTR Corpus — admission and catalogue versioning

Repo of record: `NTRanch/ntr-corpus` (primo mirror `~/.GH/NTRanch/ntr-corpus`) — the multi-media corpus build tree (source of truth; HF mirrors the lanes). Lanes: `images/ animation/ video/ live2d/ 3d/ game-assets/ manga/`. Law: `_standards/ADMISSION.md` (IDEA-0079 criteria), `_standards/CORPUS-FACTORY.md`, `CORPUS-SPECS-C/H`, `EXPRESSIONS.md`, `KEEPERS.md`, `manifest-template.json`. Design of record is external: `ntranch-hf-20261022/CORPUS-DESIGN.md` (IDEA-0081). This skill references, not restates, `local-doujin-corpus` screening law where the two corpora share it — they are different corpora.

## Admission — Tier-P / Tier-I / Tier-X

An item enters a lane only when **ALL** hold (fail-closed):
1. **Tier P**: studio-original, or third-party with redistribution granted by the rights holder (not a scraper-written licence).
2. Manifest complete (`manifest-template.json`), SHA-256 recorded **and matching the file on disk**.
3. Fictional adults only; no real person depicted; consent legible in the work where the scene implies a dynamic.
4. Tags from the Danbooru vocabulary (pixai-tagger set); rating from the Danbooru rating taxonomy.
5. Structured caption present (state-of-dress inventory, visible body parts, camera, mood palette).

**Tier I** (internal-only) is indexed under `_internal-index/` and **never copied into a lane**. **Tier X** is rejected on sight. Struck material goes to dated `_struck-*` quarantine dirs — never silent deletion.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-ntr-corpus/SKILL.md (~1147 est. tokens)
