---
name: local-manga-pages
description: Produce manga/doujin pages with the estate's deterministic page pipeline — a structured page spec (JSON) drives panel-art generation (wai on primo; identity anchored on the admitted keeper — img2img from keeper crops for close-ups, identity-prompt + fixed seeds for wides) and a PIL composition engine (RTL/LTR layout, focal cover-crops, procedural screentone, balloons + lettering) that renders a finished page with no hand steps and byte-identical re-runs. Trigger when the Owner asks for a manga page, doujin page, comic page, or a paginated sequence for an estate character.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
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

## Corpus style vocabulary (doujin corpus, provenance-cited)

Style descriptors mined from the doujin corpus's per-work
STYLE.md records (60 works, census 2026-11-29:
`~/workspace/doujin-style-consumer-20261129/REPORT.md`). These are
vocabulary for spec authoring and page judgment — names for looks
a spec can deliberately target or avoid. They add no rules; the
doctrine above still governs. Counts are works-of-60 whose filed
record carries the trait. Works are cited by corpus slug
(`~/workspace/hypnosis-doujin-corpus-20261027/corpus/<slug>/`).

- **Speaker colour channels** (19/60): balloon fill or text
  colour as a per-speaker — or per-state — attribution channel,
  independent of balloon shape/type. Flagship:
  `using-hypnosis-to-reform-a-lousy-married-woman-and-turn-her-into-a-mom`,
  where colour is the *only* speaker cue (pink = the women's
  speech, grey = the protagonist's speech/thought/narration,
  white boxes = system). In spec terms: a balloon's colour is a
  channel assignment, not decoration.
- **System-exposition box** (strict pattern 3/60; diegetic-screen
  sibling 12/60): a rectangular caption class that carries
  counters, rules, and world facts as *system output* ("HYPNOSIS
  LEVEL +1", character introductions, location/time labels),
  distinct from narration. Sibling channel: **diegetic screens** —
  app/phone screens inside the art carry the exposition
  (`housewife-hypnosis-app`). Name the class in the spec when a
  page's exposition is system output rather than a narrator.
- **Splash-dominant layout** (13/60): one large central image
  (full-body or close-up splash) with 2–4 smaller panels and a
  bottom strip of 3–4 small panels (`bride-manya-fps`). A layout
  target the row grid can express only if the spec author names
  it: splash row + satellite row + strip row.
- **Borderless / diagonal panels** (3/60): panels with no border
  or diagonal divisions, against the rectangular grid default.
- **Cover-colour reservation** (11/60): colour spent only on
  cover pages; the interior is monochrome + screentone as a
  deliberate production pattern, not a budget accident.
- **Heart-mark punctuation** (39/60): ♡ appended to a lettered
  line as a state marker (arousal/affection) — a lettering-level
  device, distinct from heart *pupils*, which are an identity
  trait (see Known work item 1).
- **Variant-frame set** (12/60): one composition held constant
  while expression/state/fluid deltas vary across frames
  (`okaa-san-ga-ippai`) — the face-set derivation device at
  full-frame scale; for CG-set pages, generate the base once and
  derive, don't recompose.

- **Line register** (harvest delta, R14 2026-12-04; the
  2026-11-29 style-consumer report §2(b) named this axis but
  it never landed in this skill — census re-run mechanically
  over the same 60 STYLE.md records this lane): a named spec
  target, one of **clean line** (4/60; `demon-swordswoman-celestia`),
  **pencil-soft line** (1/60; `heavenly-bride` — a single-work
  attestation, treat as a deliberate exception register, not a
  default), or **heavy-black pen** (5/60; `bride-manya-fps`).
  Line work is described at all in only 8/60 records — the
  corpus under-records this axis, so a spec that cares names
  its register explicitly rather than inheriting one.
- **Shading register for colour work** (same R14 delta):
  **soft shading / gradients** (12/60), **cel shading** (4/60),
  **glossy skin highlights** (4/60; `maki-saimin-paizuri-witch`),
  with **blush detailing** as the near-universal colour-work
  accent (22/60). Name the register in the panel `gen` prompt;
  in B&W work the B&W tone doctrine above still governs and
  these registers do not apply.
- **Text-over-art channel** (same R14 delta, 7/60 by the
  strict no-balloon pattern; the 2026-11-29 census counted
  12/60 for the broader text-overlaid-on-art pattern):
  lettering overlaid directly on the art with no balloon,
  speaker carried by text colour/weight/outline
  (`maki-saimin-paizuri-witch`). A deliberate channel choice
  for single-composition pages, not a fallback when balloon
  placement fails — if a page uses it, the spec names it per
  panel and the colour key is recorded like a speaker colour
  channel.

Reference-only names (corpus production forms, **not** page
targets for this pipeline):

- **Composite collage page**: sub-scenes collaged on one panel-less
  image, before/after juxtaposed, non-linear reading order. A
  real CG-set form in the corpus — and this pipeline's own named
  failure mode ("does the page read as a manga page or a
  collage?"). Avoid-descriptor.
- **Untranslated-SFX state**: Japanese SFX left in the art is a
  scanlation artifact; estate pages letter in English (D-472).
  What transfers is the *treatment* — oversized decorative SFX
  overlapping the art (35/60) — not the untranslated state.
- **Censorship rendering** (mosaic 8/60, black bar 5/60): a
  JP-market legal artifact of the source works, never a style
  target.

## Workflow

1. **Write the script** (short, English — estate rule). One character
   per page for the pilot shape; declare `reading_direction`
   (`rtl` is the doujin standard). When the page's genre matches a
   censused corpus work, read that work's `DIALOGUE.md` (doujin and
   video corpora) and script against the device vocabulary in
   `references/dialogue-devices.md` — attribution, interiority,
   narration, silent-page economy, repetition/escalation — instead
   of inventing the page's dialogue craft per page.
2. **Author the spec**: rows top→bottom, panels in reading order,
   `width_frac`/`height_frac` layout, a `gen` block per panel (prompt
   carrying the full identity-lock tag set from the cast record, fixed
   seed, panel-aspect size), balloons with `tail_to` aimed at the
   speaker, tone regions where the page needs screentone.
3. **Phase the art**: if the GPU is contended, compose a phase-1 proof
   from existing admitted art (keeper crops via `focal`/`zoom`) to lock
   layout + lettering first.
4. **Generate** on primo with the native driver (torogao checkout,
   **main** at `6114d5e`; see Doctrine):
   `python3 tools/manga-panels/generate_panels_native.py SPEC
   --out-dir art/phase2` — same SPEC in, same panel PNGs +
   `gen-log.json` out; it shells to `torogao-gen-proof` (on PATH, or
   `--proof` / `TOROGAO_GEN_PROOF`). Check the GPU is free first;
   one run at a time. The oracle caller
   (`pipeline/generate_panels.py`, ComfyUI :8191) is fallback and
   comparison only.
5. **Compose**: `pipeline/manga_page.py SPEC out/page.png`, twice;
   compare sha256.
6. **Judge honestly, per panel**: does the character read as the locked
   identity (hair, eyes, signature props)? Does the page read as a manga
   page (flow, balloons, tones) or a collage? Report drift panel by
   panel; keepers are the Owner's eye.

## Dialogue craft input (added 2026-11-29)

The corpora's `DIALOGUE.md` records are a named input to this
pipeline (census + mapping:
`~/workspace/dialogue-consumer-20261129/REPORT.md`). The lettering
engine already renders every channel the census names (speech /
thought / narration / internal / shout / sfx balloon types); the
device vocabulary for *authoring* with them — including silent-page
economy, repetition and escalation structures, and attribution
discipline — lives in `references/dialogue-devices.md`,
provenance-cited by corpus slug. That reference carries a walled
NSFW-lane section (scope wall, per the face-states precedent);
lane-neutral devices are the default vocabulary. Corpus text never
leaves the corpus trees — only the device descriptions travel.

## Gotchas (learned at the pilot)

- **Font ligature trap:** primo's M+ Nerd Font builds have a broken
  GSUB table — RAQM shaping renders `ff`/`fi` as junk. The engine loads
  fonts with PIL's BASIC layout engine. Keep it that way. Fonts in use:
  M+ 1c Bold (dialogue), M+ 1p Heavy (SFX) — a genuine manga-trade
  family, but a rounded lettering face would be a better balloon fit
  and is installed on neither machine yet.
- **SFX auto-fit:** SFX text auto-shrinks to 92% of panel width; long
  SFX strings in narrow panels will still look small — write short SFX.
- **Balloon tails** are spec-styled (`tail_style`:
  straight/curved/dots/none); aim `tail_to` at the speaker's mouth.
  Balloon placement is focal-assisted — the engine nudges a balloon
  off its panel's art focal and reports the move (`nudge` /
  `nudge-failed`) on the build log — but keep balloon `center` off
  the face where the art allows; that stays authoring guidance for
  the cases the assistant cannot clear (`nudge-failed`).
- **img2img denoise** is the identity/expression dial: 0.45–0.5 keeps
  the keeper's face; ≥0.6 starts re-casting the character.
- **IP-Adapter saturation trap (wai v170):** conditioning with
  ip-adapter-plus_sdxl blew out saturation (neon fringing) at weights
  0.5–0.75 under both embeds scalings, and the PLUS FACE preset's model
  isn't installed. Wide panels currently ride on prompt + seed; test
  ~0.35 weight before re-adopting it.
- **B&W tone doctrine (Owner's eye, 2026-11-23, two verdicts):**
  automatic dot screens are OFF by default — both tone bands render
  flat greys; screens exist only as an explicit per-panel opt-in.
  Measured against 12 real doujin pages: tone in the references is
  regional and skin is always flat; our screened versions read as
  sand over every surface no matter how the gate was tuned.
- **Composition focals are per-art:** `focal`/`zoom` tuned on one image
  mis-crop another. After generating a panel, re-check its crop in the
  composed page and retune the spec — never hand-edit the page.
- **ComfyUI instances on primo (oracle route only):** generation
  defaults to the native driver above; ComfyUI is cold-started only
  for oracle comparisons or the img2img+IP-Adapter gap. When an
  oracle run is needed: the factory instance (port 8191,
  matched-libs) is the oracle; the AUR instance (port 8188) died
  at startup with CUDA Error 803 (620.73 userspace vs 620.70.06 kernel)
  as of the pilot — and shut the oracle down and verify the port
  dark when the comparison is done.
