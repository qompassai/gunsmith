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
metadata:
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

## 2. Census both surfaces completely before acquiring anything

Nothing is downloaded until both listings are exhausted.

- **(a) The live platform catalogue, in the browser.** Record the
  platform's own fields per entry: title, duration, platform id
  (PornHub: viewkey), and views as shown. Read-only. Age attestation,
  where required, is accepted under standing D-240 authorisation.
  Proven shape: the Anime Nyan PornHub channel is 27 videos on a
  single page (page 2 returns Page Not Found). Exhaust the pagination
  the platform actually has; fields it does not display are null,
  never guessed.
- **(b) archive.org, by creator / collection search.** Query the
  advancedsearch API by creator, by identifier prefix, and by
  title/description, and take the union, deduped by identifier.
  Proven shape: the creator set is 193 items (PornHub-* 22,
  youtube-* 170, other 1); the union with adjacent sets is 500 rows.
  Keep the wider union for the record — a twin the creator set missed
  can live there (the Headhack alternate copy did, §5) — but scope
  decisions run on the creator set.
- A census is complete only when both listings are exhausted.
  Partial coverage is reported as exact counts, never rounded
  into "done."

## 3. Dedupe into WORKS on title + duration, never on platform id

- The join key is **title + duration**, tolerance **±3 s**. Platform
  ids are locators, not identity.
- Channels re-upload under new ids — proven: *Strike Gold*: current
  PornHub viewkey `66d9ce6a0e06`, archive copy `PornHub-648eda1564ab0`
  carries the original viewkey `648eda1564ab0` in its info.json; same
  work, same 136:31. An id join would split it into two works.
- Title variants across platforms are expected (a twin may add a
  suffix or name the guest artist differently); the duration join
  confirms or rejects the match, and a provisional join is flagged
  as provisional in the matrix.
- Cross-platform duplication is systematic, not incidental: assume
  every live-catalogue work has an archive twin until the census
  proves otherwise. Proven run: 24 of 27 PornHub works had twins.

## 4. Classify scope by title-level evidence

- **In:** titles marking tutorial / technique / interview about the
  craft (proven run: Blender, DAZ, 3D and 2D animation, rigging,
  physics, fluids, rendering and post, HMV editing, the NSFW-art
  business — including a pipeline cluster's game-side enabling
  steps, flagged as such).
- **Out, by category:** gameplay / playthroughs, essays / commentary,
  catalogues / compilations, fanfiction readings, finished
  animations that teach nothing, off-topic tutorials. Proven run:
  123 of 193 creator-set items excluded this way, leaving **63
  unique works** (60 ARCHIVE route, 3 YTDLP route) from 71 items.
- Borderline inclusions are called out per-row, with the reason
  (proven: a Photoshop banner / watermark tutorial as artist-business
  craft; a sex-doll company interview as business, not artist).
- Exclusion is a **listing-level label, not a deletion**. Nothing is
  ever deleted by a census. Any category can be promoted into scope
  by re-running the classifier (`build_matrix_data.py` asserts full
  accounting: every item is in a named work or a named bucket).

## 5. Route per work, and choose one file per work

- **ARCHIVE (preferred):** an archive.org twin exists. **YTDLP:**
  only where no archive copy exists (proven run: exactly 3 works,
  all PornHub-only). Never source from the live platform when an
  archive twin exists.
- Per work, download **one file**: the largest original video file
  across the work's twin items. Resolve choice from the archive.org
  metadata API — `https://archive.org/metadata/<identifier>` —
  whose `files[]` carry `source`, `size`, `md5`, `sha1`, `length`;
  consider only `source=original` video files. Un-chosen twin files
  stay on archive.org; nothing is lost by not downloading them.
- **Exception — download BOTH when provenance genuinely differs.**
  Proven: *Basics - Headhack* — the 720p `videoplayback` MP4
  (creator's tutorials-pack upload) vs the 4K Sleepy Fish upload,
  runtimes differing by ~55 s. Provenance difference, not
  resolution difference, is the trigger.

## 6. Volume cap with tiers — compute before downloading

- Total the chosen-file volume from the plan **before** any download.
  Never discover the volume mid-download.
- Archive copies are routinely far heavier than the live platform
  suggests (proven run: mostly 4K WebM): planning figure ~30 GB,
  actual chosen volume **89.84 GB**, so the cap rule fired.
- Over cap, tier and download tier by tier: series spine first
  (tier 1), platform-catalogue works with twins second (tier 2),
  remainder **QUEUED-CAP** in the ledger (tier 3) until the Owner
  lifts the cap or frees volume. QUEUED-CAP is a state, not a cut.

## 7. Verification per file, in a ledger

- Verify every file against its archive.org metadata: **size + md5
  + sha1**, all three, recorded per file.
- The driver (`acquire.py`) writes on primo, under
  `~/.local/share/pax/anime-nyan-20261102/`: `plan.json` (per-work
  candidates, chosen job, tier totals, cap flag), `ledger.jsonl`
  (one record per job: title, tier, identifier, file, expected
  size, outcome), and `status.txt` (running log). A file not in
  the ledger as verified is not acquired, whatever is on disk.
- A failed route is recorded as failed, not routed around silently.
  Proven: item `PornHub-649e506de1beb` contains **no media file**
  (info.json + metadata only); its ARCHIVE route is recorded as
  failed. Size / hash mismatch is likewise a FAILED record.

## 8. Execution discipline

- Downloads run **on primo, detached and file-mediated** (the
  `acquire.py` pattern): `status.txt` plus the ledger are the
  evidence. Per D-567, background completion handoffs are not
  evidence — read the files.
- Dead sources are reported with the exact error and stopped on,
  never mirror-hunted on the agent's own initiative. Proven: the
  headhack full tutorial's YouTube original is terminated at
  source; the archive copies are the route, no substitute hunted.
- One heavy job at a time on primo, under the estate heavy-compute
  good-neighbour rules. The tier order is the download order, so
  an interrupted run resumes at a tier boundary from the ledger.

## 8A. Routes the current video work actually uses (added 2026-12-01, per A-RUNG D10)

- **hanime — the live-browser route is the normal route**
  *(origin_lane: ntranch · content_label: nsfw).* The
  text-fetch layer policy-blocks hanime.tv: DET-062's
  text-fetch attempt was refused ("Domain hanime.tv is
  blocked by policy"). That block applies to the **fetch
  route only** — it is not a block on the work. The
  programme's normal route is the **live browser**, and
  DET-063's live-browser sampling pass completed the same
  work the fetch route could not start. Do not report a
  hanime task as blocked on the basis of a text-fetch
  refusal. Records:
  `~/workspace/hypnosis-video-corpus-20261128/COMPLETION-LEDGER-20261130.md`
  (DET-062 / DET-063).
- **YouTube / SFM — a 429 is a hard stop for that scope.**
  A YouTube **429 stops that scope for that attempt**: no
  retry and no alternate route without a **fresh Owner
  ruling per attempt**. Proven by three reproductions, the
  latest the SFM Wave 2 second attempt stopped 2026-12-01
  13:31 PT on a fresh YouTube 429 (record:
  `~/memory/2026-12-01.md`; Wave-2 practice in
  `~/workspace/ptejack-sfm-tutorials-20261129/WAVE-2.md`).
  This is §8's dead-source discipline named for the case
  that governs current work: report the 429 with its exact
  scope and stop; resumption is the Owner's ruling, not a
  backoff timer.

## 9. Downstream

- Transcription is a separate skill (`local-chunked-transcription`);
  this skill ends at verified files plus the ledger.
- Dossiers summarise method in our words, with hash + locator
  evidence pointers (work, archive identifier, file, md5/sha1 from
  the ledger) — the pointer proves the study; the words are ours.
- Census and matrix files stay in the programme's working home, so
  a later phase (cap lift, promoted category, YTDLP run) re-derives
  from the same record instead of re-censusing from scratch.
- Census integrity: filenames are data — enumeration is NUL-delimited
  only, a filename never passes through an unquoted shell expansion,
  and where a coverage count is a gate figure it is reportable only
  after two mechanically independent enumerations agree (the
  local-census-reconcile driver or equivalent). A surprising count is
  a harness defect until reconciliation proves otherwise.
