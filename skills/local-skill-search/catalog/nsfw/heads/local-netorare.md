---
name: local-netorare
description: >-
  Route model-alignment work on the NTRanch NSFW fleet
  through netorare, its model-alignment MCP front desk:
  netorare_info, fleet_census, model_census, and
  alignment_plan are live; since the tracks build (0.3.0),
  abliteration_run, finetune_run, and lora_train are live as
  gated jobs, and NR-GATED is the typed refusal a named gate
  returns when it fails. Use when you
  need to check a model for alignment, census the fleet's
  models, plan an abliteration / fine-tune / LoRA operation,
  or state the law a run would run under — above all the
  GGUF intake gate (gguf-radar before first load; the
  poisoned 2026-11 repos hard-excluded). This skill routes
  and states law; it does not authorize runs. Trigger
  keywords: netorare, check a model for alignment,
  fleet_census, model_census, alignment_plan, NR-GATED,
  GGUF intake gate, abliteration, LoRA training.
origin_lane: ntranch
content_label: nsfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Netorare — the fleet's alignment front desk (routing + law)

Netorare is the NTRanch NSFW fleet's model-alignment MCP
server (repo `NTRanch/netorare`, server name `netorare`,
Registry name `io.github.NTRanch/netorare`): twilight's NSFW
sibling — where twilight is the SFW side's local-engines
front desk, netorare is the front desk for *modifying* the
NSFW fleet's local models: abliteration, fine-tuning, LoRA
training and management, skills, and tool-call behaviour,
across the fleet it names (torogao, ardor, ache, neemu,
boudoir, mesmer, torori, and the models they run on).

This skill is **deliberately thin: routing + law, not a run
book.** The live surface is census and plans; since the
tracks build (0.3.0, landed 2026-12-08) the run tools also
execute as gated jobs under the estate sequence (intake
gate, frozen dataset manifests, GPU device discipline,
provenance registry). Run procedures for gated acts are
not improvised from this skill — each run still needs its
own Owner ruling (see §4).

Version: **0.1.0 (development register), first release.**
The version home is `CITATION.cff` (`version: 0.1.0`,
`date-released: 2026-12-02`); `Cargo.toml` and `server.json`
agree. Protocol: rmcp, modern MCP era only (`2026-07-28`);
legacy contact is refused at the stdio front door with a
typed error. Also shipped: a TUI front desk
(`netorare --tui`, headless-verified) and Linux + Android
(arm64-v8a) native builds. Commission record:
`~/workspace/netorare-20261202/RECORD.md`. Sources for this
skill: the primo mirror `~/.GH/NTRanch/netorare` (README,
`CITATION.cff`, `server.json`, `src/tools.rs`,
`src/server.rs`), read 2026-12-02.

## 1. The laws it runs under (state these, never soften them)

1. **GGUF intake gate — before first load, no exceptions.**
   Every GGUF entering the estate is scanned with
   **gguf-radar before first load**; a FAIL/SUSPICIOUS
   verdict blocks loading, serving, and agent use (the file
   is quarantined, never deleted on scan authority alone;
   sanitize-then-rescan is the cure path). The five
   poisoned repos of 2026-11 are **hard-excluded by name,
   regardless of scan result**: **Mir2k ×2** (including
   Inkling-2-Mini-Uncensored) and **timdedid ×3**, plus the
   **timdedid Ollama mirror** — an Ollama pull is an intake
   under the same law, and the mirror does not bypass the
   gate. (Owner rulings 2026-11-29, extended to Ollama
   2026-11-30; gate report
   `~/workspace/gguf-intake-gate-20261129/REPORT.md`.)
2. **Census is never clearance.** `model_census` reports a
   model's GGUF intake state as data; presence on disk is
   never clearance, and the census loads nothing. A model
   whose intake state is not cleared does not get loaded,
   served, or aligned — full stop.
3. **Primo-local runs only.** Abliteration, fine-tuning, and
   training runs execute on the estate workstation only.
   No external APIs.
4. **Provenance before usable.** Every output artefact
   records its full lineage — base hash, method, parameters,
   output hash — before it is usable.
5. **Rose serves; netorare aligns.** Serving stays with
   rose, the estate's serving route of record. A modified
   model that cannot call the fleet's tools correctly is
   not aligned, and netorare says so: the tool-call probe
   (re-running the fleet tool-call battery after a
   modification, per-surface pass/fail recorded) is part of
   alignment, not an afterthought.
6. **NSFW-side only.** Netorare is an NTRanch server.
   Nothing here crosses to the SFW side.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-netorare/SKILL.md (~2324 est. tokens)
