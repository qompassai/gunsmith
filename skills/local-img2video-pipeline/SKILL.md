---
name: local-img2video-pipeline
description: >-
  Produce short anime-style clips the way Sky's "Zucker Wars" was made:
  styled stills first, image-to-video second, disciplined finishing
  third, across paid APIs, free tiers, and local models, with the
  provider chosen per shot instead of by habit.
metadata:
  evidence:
    strength: independent
    supporting-families: 1
    maturity: provisional
  category: animation-motion
  content_label: sfw
---



# Image-to-Video Pipeline (skyebrows workflow)

## Purpose
Produce short anime-style clips the way Sky's "Zucker Wars" was made —
styled stills first, image-to-video second, disciplined finishing
third — across paid APIs, free tiers, and local models, with the
provider chosen per shot instead of by habit.

## Tooling
All CLIs live in `bin/` (Python 3, stdlib + `requests`; Tiger Style:
bounded retries/timeouts, fail-closed keys, `--dry-run` everywhere).

| Stage | Command |
| --- | --- |
| STILL (free) | `bin/pollinations_still.py --prompt "…" --out still.jpg [--seed N]` — no key |
| STILL (API) | `bin/xai_imagine.py still --prompt "…" --out-dir stills/` |
| MOTION — MiniMax | `bin/minimax_img2video.py --image-url URL\|--image-file F --prompt "…" --out clip.mp4` |
| MOTION — Runway | `bin/runway_img2video.py --image-url URL\|--image-file F --prompt "…" --out clip.mp4` |
| MOTION — Grok | `bin/xai_imagine.py video --image-url URL --prompt "…" --out clip.mp4` |
| MOTION — fal (any model) | `bin/fal_img2video.py --model <fal-model-id> --image-url URL --prompt "…" --out clip.mp4` |
| MOTION — local | `bin/local_i2v.py --image still.png --prompt "…" --out clip.mp4` (run on primo with `~/img2video-smoke/.venv/bin/python`) |
| FINISH | `bin/assemble_clips.py clip1.mp4 clip2.mp4 --out master.mp4 --contact-sheet sheet.png [--aberration PX]` |

Every script's `--dry-run` prints the exact request (credentials
redacted) or the exact ffmpeg commands, and sends/runs nothing.

## Auth
Keys come from the environment, or from a `pass` entry whose **path**
(not value) is in the paired variable. Nothing else is supported; a
missing key is a hard failure before any request is sent.

| Provider | Key env | Pass-path env |
| --- | --- | --- |
| Runway | `RUNWAYML_API_SECRET` | `RUNWAYML_PASS_PATH` |
| MiniMax | `MINIMAX_API_KEY` | `MINIMAX_PASS_PATH` |
| fal | `FAL_KEY` | `FAL_PASS_PATH` |
| xAI | `XAI_API_KEY` | `XAI_PASS_PATH` |

Accounts and top-ups are the Owner's hands only — never sign up, purchase,
or request a key on his behalf. State which account a route needs and
stop there (see `references/cost-ledger.md` for what each unlock costs).

## Workflow
1. **Shot list first.** One clip = one subject, one motion, one camera
   move. Write prompts from `references/prompt-style-library.md`
   (subject + light + composition + one motion + finish).
2. **Still.** Free drafting: Pollinations. Finals or identity-critical
   frames: an existing canonical asset (e.g. a character portrait) or
   an API still. Pin seeds; save the winning prompt with the file.
3. **Reference pack (multi-shot or consistency-critical work).** Before
   motion, build the pack: a character turnaround sheet (face
   front/profile/back + full body front/side/back in one composite),
   a turnaround sheet for any hero prop, and clean background plates
   (empty, no character) — all pre-graded to the target look so the
   model inherits style and lighting from the references instead of
   prompt adjectives. Feed 2–3 pack pieces per shot in varying
   subsets and reuse the same pack across every shot: consistency
   comes from the pack, not from seed discipline. This is strictly
   stronger than the single canonical still of step 2 wherever a
   route accepts multiple references (Grok reference-to-video,
   Hailuo via fal, MiniMax API). Generate shots separately and trim
   bad stretches in the edit rather than regenerating whole shots.
   Method source: the 2026-10-26 MiniMax H3 bundle review
   (`~/workspace/minimax-h3-20261026/SUPPORT-REVIEW.md`) — the pack
   pattern is adopted; the local H3 weights route is not (license —
   see `references/local-models.md`).
4. **Motion.** Pick the route from `references/provider-matrix.md`:
   Hailuo (MiniMax direct or fal) for anime fidelity, Grok
   reference-to-video for character consistency, local LTX when the
   budget is zero or the output must be reproducible. Dry-run first,
   always.
5. **QA.** Contact sheet via the FINISH step; judge motion on the
   sheet + full-size stills at beat points, per the trailer pipeline's
   existing discipline. Re-roll by changing seed (local) or take
   (API), not by stacking more prompt.
6. **Finish.** `assemble_clips.py` — fixed canvas/fps/codec, silent
   master by default (audio is muxed from the separate audio master,
   as in the trailer harness), optional uniform chromatic-aberration
   pass, contact sheet out.

## Operating Rules
1. **Dry-run before any paid submission.** A real run spends the Owner's
   money; the dry run is free and shows exactly what will be sent.
2. **Keys fail closed.** Never work around a missing key, never print
   one, never write one to a file.
3. **Prices are volatile.** `references/cost-ledger.md` is dated
   2026-10-12; re-verify a row against its source before any run over
   ~$5, and update the ledger's date when you do.
4. **"Free" is usually a signup grant or a watermark.** The ledger says
   which; do not promise a recurring free API tier that is not in it.
   Veo has **no** free API tier — verified against Google's pricing.
5. **Local claims are hardware claims.** Both GPUs are present on
   primo: RTX 4070 Laptop 8 GiB **and** RTX A6000 46 GiB (Dec-1
   records run live work on the A6000 — GEN-REPRO live seat smoke;
   Wan parity runs). Enumeration traps: torch enumerates the
   A6000 as `cuda:0` — the opposite of nvidia-smi order — while
   plain-CUDA lanes pin `CUDA_DEVICE_ORDER=PCI_BUS_ID` (then
   mask 1 → A6000, matching nvidia-smi/PCI order). Verify the
   device with a direct probe before promising any model from
   the A6000 rows of `references/local-models.md`.
6. **Non-determinism is the API routes' nature.** Same prompt ≠ same
   clip. Anything that must re-render identically (in-game assets,
   regression-checked scenes) goes local or goes through the
   deterministic trailer engine instead.
7. **Watermarks and licenses are part of the deliverable.** Consumer
   free tiers watermark and restrict commercial use; several local
   models carry community licenses (Hunyuan, MiniMax H3, LTX,
   CogVideoX-5B) — check `references/local-models.md` before a clip is
   used commercially.
8. **Adopted local lanes (Owner ruling 2026-10-26, on the H3-parity
   Phase 2 evidence in ~/workspace/minimax-h3-parity-20261026/).**
   Plate and prop shot classes run **SkyReels-V3-R2V-14B** (official
   ReferenceToVideoPipeline, lane sampler 8 steps) — it beat the
   TI2V-5B baseline on both classes and is the first local lane that
   binds multiple references. Portrait stays on Wan2.2-TI2V-5B (tie
   adopts nothing). SkyReels carries the Skywork Community License
   CAUTION riders (revocable, non-sublicensable, "based on Skywork
   Model" labelling duty on derivatives): internal production use;
   decide the labelling posture before any shipped derivative.
   Wan2.2-VACE-Fun-A14B has no viable route on primo-class hardware
   (offload OOM / ~307 s per step sequential) — closed unless the
   hardware changes.

## Provenance — generation-record/1

Every torogao/lumen generation output now carries a
`generation-record/1` provenance block, written by the
broker/service that ran the generation (never by the caller):
seat, models (id/role/version/sha256), workflow (id + sha256),
resolved seed, the full effective parameter set, a
reproducibility class (`byte_exact` / `same_seat` /
`external_engine` / `unclassified`) with its residue named, lane
+ content label, and per-artefact hashes. A clip or still with
no block, or whose block fails verification against the
artefact, is not a reproducible generation of record. Record:
`~/workspace/dual-usability-rewrites-20261201/GEN-REPRO-RECORD.md`.

## Wan native parity — pointer

Native Wan parity (the estate's own route measured against the
ComfyUI oracle by hypothesis lanes — H8 sigma-schedule confirmed
2026-12-01; parity verdict NOT ESTABLISHED) is owned by the
sibling skill **local-wan-native-parity**, authored in parallel.
This skill's Wan remains the external/local-model route; do not
conflate the two. Record of record:
`~/workspace/torogao-native-parity-20261130/LANE-I-RECORD.md`
(§§11–12).

## Annex — SFM image-sequence output (M-6, added 2026-11-30)

Source Filmmaker's native render is an **image sequence**, not
a video file: encode is a separate, losable step, and the
sequence is the master. When SFM material enters this pipeline
(the animate-a-character SFM route's output), it enters as a
sequence and is finished by this skill's existing ffmpeg
finishing + the media-QA gate — no new finishing route is
adopted. The community routes are recorded, not adopted:
VirtualDub assembly (programme extraction A-25) and Blender's
Video Sequencer (A-28, 2.7x/2.8x variants; H.264/MP4 render
settings) are what SFM community documentation points newcomers
at — useful when reading community advice that assumes them.
Records: `~/workspace/ptejack-sfm-tutorials-20261129/extractions/A-25.md`
and `A-28.md` (Bloch: SFW mechanism).

## References
- `references/provider-matrix.md` — providers, endpoints, route choice
- `references/cost-ledger.md` — dated prices and free-tier facts
- `references/prompt-style-library.md` — the skyebrows style grammar
- `references/local-models.md` — HF inventory and per-GPU verdicts
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
