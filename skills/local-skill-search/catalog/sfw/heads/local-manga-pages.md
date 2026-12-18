---
name: local-manga-pages
description: Produce manga/doujin pages with the estate's deterministic page pipeline — a structured page spec (JSON) drives panel-art generation (wai on primo; identity anchored on the admitted keeper — img2img from keeper crops for close-ups, identity-prompt + fixed seeds for wides) and a PIL composition engine (RTL/LTR layout, focal cover-crops, procedural screentone, balloons + lettering) that renders a finished page with no hand steps and byte-identical re-runs. Trigger when the Owner asks for a manga page, doujin page, comic page, or a paginated sequence for an estate character.
content_label: sfw
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
---


# Manga Pages — spec → art → composed page

Installed 2026-11-23 on the pilot gate. Owner's eye verdict on the
pilot page (Alma, "First Light at the Creamery", 6 panels): "decent
first cut" — accepted as the pipeline's baseline, with known work.
Pilot evidence: `~/workspace/manga-pilot-20261123/` (specs, pipeline
source of record, phase-1 + phase-2 pages, determinism hashes).
The pipeline scripts live in this skill's `pipeline/` directory
(`manga_page.py`, `generate_panels.py`, `README.md` documents every
spec field).

Known work, in order (pilot gate, 2026-11-23):
1. Wide-shot consistency — txt2img panels vary in finish and drop
   signature details (Alma's heart pupils); the IP-Adapter route that
   should anchor them degrades wai v170 output (see Gotchas).
2. Content-aware crops + contrast-aware screentone — `focal`/`zoom`
   are spec-tuned per art; tone bands are contrast-blind.
3. ~~Balloon craft — one ellipse shape, straight triangle tails,
   hand-placed coordinates; placement intelligence is the spec
   author's burden.~~ **Landed 2026-11-28** by lettering v2 (five
   balloon types, spec-styled tails, geometry text fit, focal
   placement assistance) — see
   `~/workspace/manga-lettering-v2-20261128/BUILD-RECORD.md`.

## Doctrine

- **Code-first (D-1397 shape):** the page is a data file. Layout,
  balloons, tones, and lettering are all spec fields; the engine renders.
  Fix pages by editing the spec, never by hand-editing pixels.
- **Identity lock first (D-1410):** generation anchors on the
  character's admitted keeper portrait — img2img from keeper crops
  for close-ups; wide shots ride on the full identity-lock prompt +
  fixed seeds. Game/dataset art that conflicts with the cast record
  is theme evidence only, never a reference.
- **Generator is wai (D-1525)**, via the torogao-native manga route
  on primo (R-3 re-point, 2026-11-30): the torogao tree's
  `tools/manga-panels/generate_panels_native.py` (torogao
  **main**, landed at `6114d5e`, 2026-12-01 — the R-3 driver
  in the parity merge stack, each push read-back verified;
  ~~branch `pax/manga-lane-b-20261130`~~ is landed history,
  not the route's home. Correction 2026-12-01, U-MEDIA, per
  A-MEDIA D-F1), driving torogao-gen directly. The
  estate ComfyUI factory instance (:8191) is now the oracle/fallback
  route — torogao owns the workflow; ComfyUI remains a driven engine
  underneath for oracle comparisons and for the one named native gap
  (img2img + IP-Adapter combined, which the native driver refuses by
  name). Primo heavy-compute rules apply: one heavy job at a time,
  check the GPU is free before a run, never preempt another lane's
  jobs.
- **Template home — boudoir (ENROLLED 2026-12-01):**
  BOUDOIR NSFW TEMPLATE HOME (the Owner, 2026-12-01):
  templatable things from NSFW workflows go to boudoir
  (NTRanch/boudoir); `local-boudoir-templates` is the
  enrolment skill of record. Enrolment of this pipeline's
  templatable artefacts was ruled by the Owner 2026-12-01
  20:14 PT ("Enrol manga's templates into boudoir's
  catalogue") and executed the same day: boudoir's
  catalogue (169 entries, v0.5.0, main `a75415eb`) holds
  the **manga family** — `manga-page-structure`
  (`manga-template/1`, the page-spec field vocabulary,
  layout forms, and corpus devices; freeze `c5ef35f0…`),
  `manga-balloon-lettering` (`balloon-template/1`, the
  balloon types, tail styles, and geometry fit law;
  freeze `8a111dfe…`), and `pilot-page-spec`
  (`manga-page-spec/1`, the admitted pilot spec carried
  verbatim as an instance against the structure; freeze
  `ddf6071e…`). New page specs enrol as `manga-page-spec/1`
  instances against `manga-page-structure` — the
  relational pass checks every field the spec uses
  against the structure's admitted vocabulary. The
  pipeline procedure itself stays in this skill; the
  catalogue holds the structures and admitted specs.
  (Supersedes the not-yet-ruled note added 2026-12-01,
  U-MEDIA, per A-MEDIA D-F2.)
- **Determinism:** fixed seeds in the spec; composition is pure PIL —
  same spec + art = byte-identical PNG (verify by running twice and
  comparing sha256 before shipping a page). Lettering failures are
  named errors (`UnknownBalloonType`, `TextFitError`) and fail the
  render — a page that cannot letter does not ship.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-manga-pages/SKILL.md (~3801 est. tokens)
- pipeline/README.md — 11515 bytes
- pipeline/generate_panels.py — 9318 bytes
- pipeline/manga_page.py — 39687 bytes
- references/dialogue-devices.md — 5772 bytes
