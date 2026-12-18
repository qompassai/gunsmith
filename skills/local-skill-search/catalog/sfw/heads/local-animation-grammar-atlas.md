---
name: local-animation-grammar-atlas
description: >-
  Extract an animation-grammar atlas from screened reference clips and score an original
  recreation against it: the Danbooru metadata route (full JSON, surrogate-only, paced), byte-
  exact download verification against post metadata, the measure.py motion pipeline (frame-diff
  series, autocorrelation dominant cycle, FFT phase-correlation camera class, with its stated
  limits as law), three-beat face-state reads in the F-code language, the per-clip atlas
  artifact and exact counts, and the beat_eval.py E1-E8 CV battery a recreation is gated
  against, with its self-test and calibration discipline. Lane: NTRanch RE; all reference
  material is Tier A ANALYSIS ONLY. Use when building or extending a reference atlas, measuring
  a clip's motion/camera/ expression grammar, or scoring a recreation beat. Trigger keywords:
  grammar extraction, motion grammar, atlas, beat eval, autocorrelation cycle, phase correlation
  camera, recreation reference. Also carries the long-form limited-animation grammar
  harvested from the hentai video corpus (§14: episode-scale holds, reaction-cut cycle,
  internal cutaway insert, state-change face arc).
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
---


# Animation-Grammar Atlas — measurement, grammar, beat eval

Built 2026-11-02 from the D-555 atlas run (`~/workspace/danbooru-recreation-20261102/`: `ATLAS.md`,
`SCREEN.md`, `MANIFEST.md`, `measure.py`, `build/beat_eval.py` + `build/BUILD-REPORT.md`,
`pilot/PILOT-REPORT.md`). The atlas is the measurement contract a recreation is produced against:
grammar transfers, nothing else.

Terminology: when a beat's evidence names model structure, platform
terms follow the estate register at
`~/workspace/engine-terminology-20261103/TERMINOLOGY.md` (D-655).

## 0. Lane, tier, and the screening gate

- **Lane: NTRanch RE.** All reference material is **Tier A ANALYSIS ONLY** — measurement and grammar
  extraction only; never training input, never shipped, and no reference frame is copied into any
  deliverable.
- **This skill starts AFTER screening clears a work.** Screening law is NOT here: it lives in
  `local-doujin-corpus` §3 — the estate blocklist (`check_blocklist` / `BLOCKLIST_TERMS` imported
  verbatim from `~/workspace/legal-nsfw-scraper-20261025/legal_scraper.py`) run over the full tag
  string, plus cast-coding judgment, fail-closed. An EXCLUDED work is never downloaded and
  contributes no beat, grammar, or casting. If a work has not cleared, stop and screen it there
  first.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-animation-grammar-atlas/SKILL.md (~9805 est. tokens)
- references/CHECKLIST-TWO-BODY-CONTACT.md — 12077 bytes
