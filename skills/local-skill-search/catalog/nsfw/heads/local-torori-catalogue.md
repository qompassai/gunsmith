---
name: local-torori-catalogue
description: >-
  Operate torori's catalogue, trigger pair, cue-bundle, DSP SFX and
  Route C comp workflows: the 114-entry catalogue and its governed
  status state machine (torori_catalogue_search / _get / _stats /
  _transition), GAP5 trigger pair validation — validate a trigger
  pair against rules R1–R7 and battery V1–V8 with
  torori_pair_validate — cue-bundle ingest from neemu
  (torori_bundle_validate / _ingest / _list — quarantine-copy,
  validate, promote, idempotent on content hash), deterministic
  DSP SFX rendering (torori_sfx_render, BIT-EXACT instruments),
  and Route C comp assembly under the §4.3 numeric ship gate
  (torori_comp_assemble, NO-SHIP semantics). Use when validating a
  trigger pair, ingesting a cue bundle, moving a catalogue entry
  through its statuses, rendering an SFX cue, or assembling a comp.
  Trigger keywords: torori catalogue, torori_pair_validate, validate
  a trigger pair, trigger pair validation, GAP5 TriggerPair, cue
  bundle, ingest a cue bundle, torori_bundle_ingest,
  torori_sfx_render, torori_comp_assemble, Route C comp, §4.3 ship
  gate.
origin_lane: ntranch
content_label: nsfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Torori Catalogue — catalogue, pairs, bundles, SFX, comp

Torori is NTRanch's estate sound MCP (repo `NTRanch/torori`,
server name `torori`, Registry name `io.github.NTRanch/torori`,
Apache-2.0): one rmcp stdio server, modern MCP era only
(`2026-07-28`; a legacy `initialize` is refused with `-32022` and
the process stays up). This skill is the **operating** skill for
four of its lanes — catalogue, pairs + bundles, DSP SFX, and
Route C comp. The neighbouring lanes have their own skills and
this one does not replace them: the OpenNSFW library lane
(pack terms, staged trees, per-file licence states) is
`local-opennsfw-library`; the Qwen3-TTS voice lane and the
VoiceIdentity registry workflow is `local-voice-pipeline`.
Primary sources: the repo's `README.md`, `UTILIZATION.md` (two
verbatim wire sessions at 1.0.0), `COMPLIANCE.md`, and
`src/{catalogue,pairs,bundles,sfx,comp,server}.rs` with their
gate tests, read in the primo mirror `~/.GH/NTRanch/torori`.

## Standing law (enforced in code, not guidelines)

1. **Audio silence.** This codebase contains no audio playback
   path. Generation and QC are file metrics only; every output
   is a file plus its metrics. Ear gates are the Owner's acts on
   delivered files, recorded as verdict records — never yours.
2. **Rights law.** No real-person voice likeness, ever. OpenNSFW
   pack clips are comping material only — never a prompt,
   prefix, reference, fine-tune set, or conversion source/target
   for any AI lane. Generated material is never comped into a
   pack-derived asset (the comp lane refuses this in code, §5).
   Every asset carries its §5.2 manifest, which is its rights
   record.
3. **Determinism contract.** Every asset declares BIT-EXACT,
   SEED-REPRODUCIBLE, or OUTPUT-UNIQUE and is never described
   above its class.
4. **Typed failures.** Domain failures return as `isError`
   results carrying the typed refusal payload; unknown tools are
   protocol errors (`-32602`). Per-tool timeouts are documented
   in `src/server.rs` (reads 10 s; validates 30 s; ingest
   120–300 s; SFX 60 s; comp 300 s; voice generate 900 s) and a
   timeout is an `isError` result with code `timeout` — never a
   hang, never a protocol error.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-torori-catalogue/SKILL.md (~5141 est. tokens)
