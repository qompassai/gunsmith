---
name: local-img-video-mesh-pipeline
description: >-
  Convert a locked design view, a TRELLIS.2 blockout, or video frames into a
  gated, animatable canonical GLB through torogao-meshfit: S0 fail-closed
  intake/freeze, per-part topology disposition, skeleton fitting by hash-bound
  anchor sets, weight transfer, canonical morph carry-over, and the gate
  battery (identity, Chamfer, bend battery, export census, twin-run).
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# Image/Video to Mesh Pipeline

The conversion middle between generation and the canonical
rig: given a generated or captured mesh, produce an animatable
GLB on the estate's canonical skeleton, with the canonical
expression set, that passes the same gates as a hand-built rig
— or refuse, by name, at the stage that cannot do its work.

The tool is the crate **`torogao-meshfit`** in the torogao tree
(`crates/torogao-meshfit`, CLI binary `meshfit`). The design of
record is `~/workspace/img-video-mesh-pipeline-20261129/PIPELINE-DESIGN.md`
(Phase 0, 2026-11-29); Phase 1 built the machinery and proved
it on synthetic controls. This skill documents the proven
procedure, not the plan.

Plain-English version: a generator proposes a shape; nothing
about the proposal is trusted. The proposal is frozen and
hashed, taken apart part by part, conformed to the canonical
base, fitted with the canonical skeleton by measured anchors,
given the base's weights and expressions through hash-bound
correspondence, and measured against both the base (identity)
and the frozen proposal (shape fidelity) before anything
exports. Every number in the gate record is reproducible:
run the pipeline twice and the exports are byte-identical.

## Doctrine — the non-negotiables

- **The generator is a proposer (D-106), never an authority.**
  Its output is frozen + hashed at S0 intake; everything after
  the freeze is byte-reproducible and twin-run proven (M5).
- **Torogao owns NSFW media workflows** (Owner ruling,
  2026-11-29 14:05 PT). The live TRELLIS.2 generation step
  on torogao main is the crate's ComfyUI client:
  `meshfit generate --comfy <url> …` drives the
  torogao-owned TRELLIS.2 workflow through ComfyUI's API
  (the embedded workflow JSON in `generate.rs`,
  `trellis2-image-to-glb/3`); ComfyUI is the execution
  engine underneath, per that ruling — see Front ends §1
  for the invocation of record. A Tier B Phase 4 deletion
  of that transport (ComfyClient → native-runner
  `RunnerClient`, embedded workflow JSON deleted,
  `--comfy` refusing with a pointer) **exists built and
  gated but UNLANDED** on the local-only branch
  `pax/trellis2-native-20261130` (Phase 4 commit
  `025085f`, Phase 5 cure `713c8c6`) in the primo lane
  clone `~/.local/share/pax/trellis2-native/torogao/` —
  it is not on main and not pushed anywhere; landing it
  is a named Owner act (Owner item, F22). Until it lands,
  the live route remains ComfyUI. Evidence:
  `~/workspace/skill-card-audit-20261201/buildout/F22.md`.
  There is no ad-hoc path around the driver.
- **Intake law is the Wrap contract** (from lumen, W-1…W-10):
  named interchange switches, numeric pre-alignment, named
  sets only, geometry-hash-bound correspondence (W-5 —
  mismatch refuses), correction layers as shape keys (W-8),
  texture after geometry (W-9), blend-don't-swap (W-10).
  W-2 carries **Amendment A (RATIFIED 2026-11-29)**: a
  part-separated donor registers by body composition
  (`body-composition/1`); bounds-min remains the rule for
  unseparated donors. Amended text of record:
  `local-lumen-sprite-to-3d` SKILL.md, W-2.
- **No silent whole-mesh keep.** Every part gets a named
  disposition; a repair-and-keep must carry a face budget that
  actually reduces the part. Undecided is a refusal, not a
  default.
- **A gate without its positive control in the same session is
  UNVERIFIED** (verifier clause). The crate's controls:
  truncated and NaN-injected GLBs refused at S0; planted 10%
  widening drops front IoU by the planted amount; planted
  translation recovered by Chamfer; stale W-5 hash refused
  end-to-end. They run in `cargo test -p torogao-meshfit`.
- **Not-run is a status, never a pass.** M3 (deformation)
  reports `not-run` until the A10.1 bend battery has run on
  the batteried rig in Blender; the gate record says so in
  plain words.
- **Generated meshes are construction-class** until the
  Phase 2 gate set passes (locked-panel proof + Owner eye on
  the final-form verdict pack, per the 2026-11-29
  presentation rule: near-final form for his call, blockouts
  as measurement evidence only).

## The stages (what the crate runs)

| Stage | Module | What it does |
|---|---|---|
| S0 intake & freeze | `census` | Fail-closed GLB parse + census (parts, edges, degenerate faces, joints, morphs); SHA-256 + per-part geometry hashes frozen. Corrupt input refuses here. Degeneracy is judged scale-relatively — squared area against the part's own median (`census::degenerate_area2_eps`); the absolute 1e-12 epsilon was retired 2026-12-05 (D1 epsilon fix, see the generalisation section below). For grid-tessellated donors the intake record also carries the component and area reads beside the census, so S1 does not have to re-derive them. |
| S1 disposition | `disposition` | Per-part plan: `conform-to-base` (default for body/face), `repair-and-keep` (budgeted; hair, garments, props), `reject`. A single-part donor is never a repair-and-keep candidate — the validator refuses it structurally (one part kept = whole mesh kept); plan such donors conform-to-base vs reject at intake (D1 generalisation, 2026-12-05). Execution of the conform is the Blender stage `tools/blender/conform.py` (Shrinkwrap, W-1 switches in its sidecar, W-2 numeric pre-alignment — as amended 2026-11-29: body-composition registration for part-separated donors, bounds-min for unseparated). |
| S2 skeleton fit | `skeleton` | The canonical skeleton (measured from the estate base; ratios in `BONE_RATIOS`) placed by a named anchor set bound to the part's geometry hash. **Joint and morph-target counts are per-artefact, never canonical constants** (corrected 2026-12-01, audit U5): Alma's produced artefact carries **162 bones / 339 morph targets** (`fleet-buildout-20261201/PRINCIPALS-RECORD.md` §2.5); the panel-completion rigs carry 54–59 joints with per-girl target counts. Per-bone residuals = \|actual − expected\| / expected, anchored pairs only — a ratio-placed endpoint never scores itself. |
| S3 weight transfer | `transfer` | Canonical base → conformed mesh through the correspondence (nearest-surface seed); correspondence carries both geometry hashes (W-5). Per-joint weight-mass deltas recorded. Blender-native route: `tools/blender/transfer_weights.py`. **Transfer caveats (ledger L-157 / L-159, added 2026-12-01):** (L-157) Blender's Data Transfer operator **reports success while writing NOTHING when the target mesh lacks pre-created vertex groups** — create the groups explicitly and verify coverage by count, never by the operator's return; and nearest-surface correspondence is valid only where the two bodies' rest poses coincide — verify by **per-joint weight-mass comparison against the source** (the tell: Hand+finger mass 0.0 on the target while coverage reads "0 zero-weight verts"), curing by region-scoped deterministic segment-proximity weights. (L-159) **A parametric build has no transfer step at all** — the builder authors skeleton, weights, and panel from the spec in one pass, so the L-157 failure modes cannot occur; the fit-lane gates run instead as the verification surface (A10.2 census, A10.1 battery, planted controls, L-157 tells as census checks). |
| S4 morph carry | `morphs` | The canonical expression panel re-derived per conformed vertex from the base's morph deltas. **The panel of record is the base's 56 `Fac_` keys, completed on each rig by panel algebra** (corrected 2026-12-01, audit U5): every girl rig carried a 35-name shared core + per-girl additions, and the same 21 base-only keys were derived from each girl's **own** stored deltas by measured panel-algebra relations (no vertex data crossed between girls or from the base) — `panel-completion-cure-20261201/RECORD.md` §§1–2. (Meshfit's 28-name semantic namespace is a different namespace, not the panel count.) A missing expression refuses by name. Hand corrections land in a `Correction` shape key (W-8), never in Basis. |
| S5 gates | `gates`, `measure`, `ceiling` | M1-C donor ceiling (pre-conform, mandatory: the donor body in the rig's frame — registered when separated, bounds-min otherwise — read aligned against the rig body; judged on the S1 screen floors; a refused donor halts the run and the conform entry points will not run without an accepted, hash-bound ceiling record), M1-F identity fidelity (post-conform orthographic silhouette IoU front/side/back + landmark deltas vs the base), M2-Cov coverage (symmetric Chamfer p95 vs the frozen donor, computed after per-segment rigid pose correction of the candidate), M2-Pose pose residual (the fitted per-segment rigid displacements themselves, RMS — **report-only, ratified 2026-11-30**: measured and recorded always, never a verdict), M3 deformation (Blender battery evidence; `tools/blender/bend_battery.py`), M4 export census (A10.2: joint + morph census of the export itself), M5 twin-run byte equality. |
| S6 export | `pipeline`, `glb_build` | Deterministic GLB: fitted skeleton, skinned conformed body, the 56-key `Fac_` panel as completed per §S4 (per-artefact target counts, §S2). Manifest records every freeze hash, the plan, residuals, and every substitution in plain words (e.g. a conform stage that did not run). **S6 is not the end of the line — see the finish handoff below.** |

**Retirement note (2026-12-01, one-import programme §8
as executed under the Owner's re-scope ruling):** for
**cast characters**, the one-import route is the
production route and these construction uses are
RETIRED — **S2 as construction** (the skeleton is the
template's; S2's residuals remain the estimator's
measurement read), **S3's body arm**, and **S4's body
arm**. Still in force, untouched: **S3 for face/head
conform** and **S4 for the face donor path** (the face
transfer is a named remainder, unblocking on a
skinned/armatured donor), and all stages as verification
instruments and for genuinely foreign rigs. Full record:
`~/workspace/one-import-pipeline-20261201/L6-L7-RECORD.md`
§L7.5; list of record: that programme's PROGRAMME.md §8.

Thresholds live in named places, per gate (split
2026-11-30): M1-F's floors are ◊ proposals in
`measure::proposed_thresholds` (IoU ≥ 0.90 front/side,
≥ 0.85 back; landmark ≤ 0.03 of height) until the blockout
proof's measured distribution files; every gate record
carries `thresholds_from_measured_distribution: false`
until then. M1-C's screen floors are RATIFIED
(2026-11-29): front/back ≥ 0.65, side ≥ 0.40, in
`regions::SCREEN_IOU_*_MIN` — the like-for-like S1 screen,
not the M1-F floors. M2-Cov keeps the ratified Chamfer
p95 ≤ 5 mm bar. M2-Pose is a ratified report-only
diagnostic (Owner ruling 2026-11-30): no bar applies at
any magnitude, permanently — its gate entry reports the
measurements with status `not-run` (measured, never
judged) and never contributes a verdict.
Folding the M1-F distribution in is a one-module change.

## One-import correspondence — version of record: v1.8.0 (added 2026-12-01, audit U5)

Cast exports import through the one-import correspondence
table `strobe-to-import1-correspondence/1`, whose version of
record is **v1.8.0** — the **measurement-supersession
carriage**: a ledger entry carrying `superseded_by` is
carried as history and not checked; the superseding entry
governs and is validated as before (mirroring the
palette_slot precedent). Version sequence, stated plainly:
v1.7.0 was the pin_admission extension; v1.8.0 adds the
supersession carriage its cast exports now import through
(first use: Maren's cup D ESTIMATED superseded by MEASURED
under the governed `supersedes_measurement` claim). Source:
`~/workspace/one-import-pipeline-20261201/L5-EXTENSION-RECORD.md`
§9. Name the correspondence version in every run record
that imports through it — an unversioned import claim is
not reproducible.

## Finish handoff — exports are not terminal (added 2026-12-01, audit U5)

An S6 export is **construction-class until the finish
tranche runs**. The finish stage, per the finish
programme's Prima pilot (transfers to every girl as a cast
template; per-girl inputs are her pin GLB, her keeper
portrait, her material list):

1. **Lightmap UV authoring** — an append-only authored
   lightmap set. On Prima the pin's TEXCOORD_1 proved to be
   a live toon data channel (multi-claim 0.9124 as a
   lightmap set), so the authored set lands as
   **TEXCOORD_2** and the AO binds at texCoord 2; gate:
   multi-claim ≤ 1% of covered texels per surface group,
   coverage ≥ 8% per group (Prima's Face coverage measured
   0.0499 — a named shortfall, not waived).
2. **AO bake** — baked occlusion on that UV set, bound as
   `occlusionTexture` on the bare-factor materials by
   append-only GLB surgery; the baked AO must contain real
   contact structure (covered-texel mean in (0.45, 0.97),
   ≥ 2% of texels below 0.60).
3. **Toon integration** — the finished artefact renders
   through torogao-render3d's toon model; toon-on vs
   toon-off matched frames must differ materially (≥ 5% of
   pixels by > 0.05 luminance), and the baked AO must be
   consumed by a named shipping render path.
4. **Rig preservation** — finish is a surface act: the
   finished GLB's geometry, skins, joints, morph targets,
   and weights are byte-identical to the pin's, accessor
   for accessor; only appended texture data and material
   fields may differ.
5. **Per-girl hair audit (D-H1)** — every girl's
   front-lock/fringe set is measured against her own
   keeper's hairline before her finish tranche; the defect
   lives in each hair build, not in the shared pipeline.

The finish tranche itself is owned by the sibling skill
**`local-finish-tranches`** (being authored in parallel);
this pipeline's duty ends at naming the handoff and the
gates above. Sources:
`~/workspace/finish-programme-20261201/PROGRAMME.md`
(gates §1, amendments) and `PRIMA-RECORD.md` (per-surface
verdicts; Prima skin/garment/lightmap PASS, hair PARTIAL
with the D-H1 blocker named).

## Front ends

1. **Still image → TRELLIS.2** (character route). Input is the
   character's *locked* design view (identity lock Step 0
   governs — the pipeline never improvises a design view).
   `meshfit generate --comfy <url> --image <name>
   --seed-structure 56 --seed-shape 42 --prefix <p> --out
   donor.glb` — the torogao-owned TRELLIS.2 workflow driven
   through ComfyUI's API (Owner ruling 2026-11-29: torogao
   owns NSFW media workflows; ComfyUI is the execution
   engine underneath). The call returns `{prompt_id,
   workflow_sha256, freeze}`. (The direct-runner invocation
   this section previously documented — `--trellis2-runner`
   / `--cond-fixture` / `--dinov3-dir`, a lane-environment
   runner subprocess, and a `definition_sha256` provenance
   pin — is retired; corrected 2026-12-01 from the live
   `cmd_generate` surface at torogao `d452f9b9`, drift item
   S1 in `skill-card-audit-20261201/buildout/D1.md`. The
   stage-shape and memory-contract prose below describes the
   workflow graph's internals, which the ComfyUI route
   executes.) Stage shape (the oracle graph replicated
   at stage level): BiRefNet → crop-to-mask 1024² pad 1.0 →
   conditioning → sparse structure 12 steps (seed 56) →
   shape SLat LR 512 20 steps (seed 42) → upsample +
   quantize at the pinned 1536 grid → shape SLat HR 1024
   12 steps → shape decode → GLB output adapter.
   Provenance of the embedded ComfyUI workflow asset and
   the oracle graph is recorded in
   `tools/workflows/WORKFLOW-NOTES.md`;
   the generation record pins the workflow's
   `workflow_sha256` and the output freeze hash (the retired
   runner-era `definition_sha256` pin is superseded — see
   the correction above).
   **Memory contract (Phase 5, 2026-11-30 — measured on
   the unlanded Tier B native runner named in the
   Doctrine note above, not on the live ComfyUI route):**
   the runner holds upstream's no-grad contract over the whole stage
   section — never call the pipeline stages grad-enabled:
   autograd retention across the ~36-block shape decoder
   cost 43.32 GiB at 19,573 HR tokens (OOM on the A6000),
   vs a 5.10 GiB decode peak under `no_grad` at the same
   scale. Production token counts fit the A6000 with ~39 GiB
   headroom (whole-runner peak 7,338 MiB at 19,573 tokens);
   decode memory is ~0.25 MiB/token over the decoder
   weights, so token count is a budget line, not a wall.
2. **Video → frame-selection view donor** (character route).
   `meshfit frames <dir> --select N`: Laplacian-variance
   sharpness census over PNG frames; the sharpest frames above
   the blur floor become the view donors for front end 1.
   Deterministic (sharpness, then name). Too few sharp frames
   refuses — a blurred donor is not repaired by optimism.
3. **Video → Meshroom photogrammetry** (rigid subjects ONLY —
   props, sets, artefacts). The fence is in the type system:
   `RigidSubject` is the only subject type; no character
   constructor exists. `meshfit meshroom-probe` reports install
   state honestly (NOT RUN until Meshroom lands on primo).
   VGGT/DUSt3R/MASt3R stay excluded (non-commercial weights).

## Running a conversion

```text
meshfit intake donor.glb                      # S0 freeze record
meshfit ceiling --rig rig.glb --donor donor.glb \
  --donor-body donor-body.glb \
  [--registration registration.json] \
  --out ceiling.json                          # M1-C: mandatory pre-conform diagnostic; exit 2 = refused, run halts
meshfit conform ... --ceiling ceiling.json    # refuses without an accepted, hash-bound record
meshfit run --donor donor.glb --base base.glb \
  --anchors anchors.json --plan plan.json \
  [--conformed conformed.glb] [--ceiling ceiling.json] \
  [--units-per-metre 1.0] \
  [--twin] --out export.glb --manifest m.json --gates g.json
```

- Anchors JSON: `{name, geometry_hash, anchors: [{joint,
  position}]}` — the hash must equal the conformed part's S0
  geometry hash or the run refuses (W-5). The 20 required
  anchors are named in `skeleton::REQUIRED_ANCHORS`.
- Plan JSON: one row per census part. Get the part names from
  the intake record (`<mesh>#<primitive>`).
- Exit code 2 = a gate FAILed; artefacts are still written —
  a failed gate is a record, not a crash.
- `--twin` runs the pipeline twice and fills M5; use it for
  any run whose export will be cited.

## Failure modes this pipeline exists to catch

- **Licence-shaped holes**: TRELLIS.2's upstream repo carries
  non-commercial components; the unlanded Tier B native
  route (Doctrine note) is the clean-room shape (nvdiffrast
  fail-closed stubbed, BRIA RMBG-2.0 never intaken —
  BiRefNet instead). Hunyuan3D's community
  licence has a 1M-MAU termination clause — not the default
  route.
- **Silent acceptance of generator output**: raw TRELLIS.2
  topology is a blobby multi-part soup (the blockout donor was
  218 MB). Disposition + conform + census or it does not move.
- **Hash drift**: any edit to a frozen input invalidates its
  anchor sets and correspondences. That is the point.
- **Ratio laundering**: S2 residuals score anchored pairs
  only; an unanchored joint placed by ratio continuation
  reports `anchored: false`, never a zero residual.
- **The conform substitution**: when no Blender-conformed
  artefact is supplied, the frozen donor stands in and
  M2-Cov reads 0 *by construction* — the manifest says so in plain
  words. Never cite such an M2-Cov as evidence of conform quality.
- **Threshold theatre**: M1 ◊ constants are proposals until
  the measured distribution lands; the gate record carries
  the flag. Do not present a ◊-threshold PASS as a settled
  verdict.
- **Strip-by-epsilon as repair**: on a grid-tessellated
  donor, deleting the faces under an area epsilon is shape
  destruction, measured on the D1 donor (99.81% of surface
  area destroyed, the remainder in 3,171 disconnected
  fragments). A repair path for such donors is grid-aware
  decimation / welding of the full shell, budgeted against
  the shell — and for a body part it remains subordinate to
  conform-to-base (D1 generalisation, 2026-12-05).

## Estate links

- Serves the ANIMATION-FOR-ALL priority: its export is the
  input `local-animate-a-character`'s model workflow expects
  (A10.1 battery + A10.2 census are S5's M3/M4).
- Identity lock (D-1410) precedes generation; the generation
  input is a locked view, and M1 measures the result against
  the canonical base — the lock is enforced numerically, not
  by eyeball alone.
- Bloch: this pipeline is NTRanch-lane tooling (torogao tree);
  the generic measurement instruments (IoU/Chamfer/census)
  are SFW mechanisms if ever extracted, per the standing
  classification rule — the extraction is a gated act, not a
  side effect of using this skill.

## Factory-line run record (appended 2026-11-29)

The full new-character line (intake → TRELLIS.2 blockout → this
crate's S0–S6 → proportion dials → softbody declarations →
reaction profile → scene proof) ran end-to-end once, subject
"Vela" (candidate-class). Procedure of record:
`~/workspace/factory-line-proof-20261129/PIPELINE.md`; run record
+ hand-off checklist beside it. Findings that bind future runs of
THIS skill's stages: TG-1 (no runnable torogao-comfy driver for
`trellis2-blockout/1`; proven direct route is the standing
fallback, substitution recorded), TG-3 (canonical export carries
only the largest skinned part — headline gap; drives M2 reverse
error and Rule-10 facestate failure), TG-4 (no pivot-grade
anchors for posed donors; centroid anchors fail the landmark
sub-check by design of the instrument). Four crate defects found
by the run were fixed on `pax/factory-line-vela-20261129`
(suite 73/73; merge is the Owner's act).

**Promotion (2026-12-06, extraction→creation adaptation):** TG-3
and TG-4 are not run trivia — they are **named blockers for
multi-part assembly** in this pipeline. A canonical export that
carries only the largest skinned part cannot assemble a character
from pieces, and centroid anchors cannot seat posed parts. Any
multi-part assembly work commissioned against this pipeline
treats curing TG-3 (multi-part export) and TG-4 (pivot-grade
anchors) as prerequisites, named in its brief — not as defects to
rediscover at the assembly gate.

## Fitting review — the hand surface (added 2026-12-01, dual-usability rewrite #10)

The S1 plan and S2 anchor set now have a hand surface inside
the record, replacing hand adjustment in Blender (which left
no trace in the hash-bound documents). The crate's `review`
module defines **`fitting-record/1`**: an envelope over the
unchanged anchor-set and plan documents carrying an
adjustment log that is a command stack — named data commands
(`set-anchor`, `remove-anchor`, `set-disposition`,
`remove-disposition`, `set-anchor-set-name`,
`record-acceptance`), each capturing the prior state it
replaced (value **and vector index**, or undo cannot restore
the document byte-for-byte — rig-lessons L-156). The hash
chain is SHA-256 in the W-5 style: the record hash covers the
documents plus the whole log, each adjustment carries its
step hash, and verification **replays the chain from the
genesis state** — a top-hash re-seal after a log edit is
convicted at step replay (`FittingRecordMismatch`), as is any
anchor nudged outside the surface.

Driver (the `meshfit` bin): `review-init` wraps code-authored
anchors + plan into a record; `review-show [--height H]`
presents anchors, dispositions, the stack, and the S2 fit
recomputed against the current anchors; `review-adjust
--command C.json` executes one command; `review-undo`;
`review-verify`; `review-export` writes back the exact
`--anchors` / `--plan` files `meshfit run` consumes — a
reviewed fit re-enters the pipeline with no caller change,
and a hand adjustment landing exactly on the code value
exports byte-identical documents (no surface fingerprint;
provenance lives in the envelope only). Record of the build:
`~/workspace/dual-usability-rewrites-20261201/MESHFIT-HAND-RECORD.md`.
A Slint visual front end over the same session core is named
follow-on work, not built.

## D1 TRELLIS generalisation — adopted 2026-12-05 (Owner ruling, decision walk item 34)

Adopted from the D1 smoke donor's S1 disposition record
(`~/workspace/pure-onyx-audit-20261204/D1-TRELLIS-SMOKE-S1.md`
§6; the instrument fix's record is
`D1-TRELLIS-EPSILON-FIX.md` beside it). The four points bind
future runs of this pipeline:

1. **Single-part TRELLIS.2 blockout donors are never
   repair-and-keep candidates.** The S1 validator refuses
   the disposition structurally at every budget (one part
   kept = whole mesh kept). At intake, plan such donors
   directly as conform-to-base vs reject; do not author
   repair rows for them. (S1 record §2.)
2. **Do not read the S0 degenerate fraction as a quality
   measure for grid-tessellated donors.** For a donor in a
   normalised ~1-unit frame, the fraction measured grid
   resolution against an absolute epsilon, not surface
   coherence. The scale-free reads that carried the D1
   disposition: total surface area vs bounding box, full-mesh
   component structure (largest component's face and area
   share), boundary/nonmanifold fractions. Intake records
   for TRELLIS.2 donors carry the component and area reads
   beside the census. (S1 record §4.)
3. **Never strip-by-epsilon as a repair on a grid donor.**
   Measured cost on the D1 donor: 99.81% of surface area
   destroyed, remainder in 3,171 fragments. Any future
   repair path for such donors is grid-aware decimation /
   welding of the full shell, budgeted against the shell —
   and for a body part it remains subordinate to point 1.
   (S1 record §§3–4.)
4. **The census degeneracy epsilon is scale-relative.**
   The absolute `DEGENERATE_AREA2_EPS = 1e-12` read every
   TRELLIS.2 donor at the pinned 1536 grid and ~1-unit frame
   as ~99.9% degenerate. The census now thresholds each face
   at `DEGENERATE_AREA2_REL_EPS` (1e-4) × the part's median
   squared face area (`census::degenerate_area2_eps`);
   repeated-index and exactly-zero-area faces still count at
   any scale. Landed on primo local branch
   `pax/meshfit-scale-relative-eps-20261205` @ `69a44da5`
   (gate: 88 lib + 14 controls; smoke donor re-census
   99.9477% → 0.0056% degenerate, geometry hash unchanged);
   merging to main is a separate act.
