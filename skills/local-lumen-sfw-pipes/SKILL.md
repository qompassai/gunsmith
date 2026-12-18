---
name: local-lumen-sfw-pipes
description: Drive the Qompass lane's SFW content pipelines homed in lumen — genesis, canon census, content graphs, keeper chains, determinism+ship — on the Describe→Propose→Freeze→Emit→Prove spine, with lane stamping and typed refusals; plus the engine-era lumen — engine-session/1 freeze/replay, generation-record/1 provenance, CLI/MCP parity faces, and lumen as torogao's SFW sibling under the independence ruling. Use when producing or gating SFW game content (Niflheim, Versemend, future Qompass titles) through the lumen pipes, running a pipe gate, checking a run's conformance, freezing or replaying an engine session, or checking a generation record's provenance.
metadata:
  content_label: sfw
---

# Lumen SFW Pipes

The Qompass lane's content pipelines, homed in lumen as tooling
(definitions + gate scripts), driven by this skill. Definitions
of record: `docs/pipes/PIPES.md` in the lumen tree (commission
deliverable at `~/workspace/content-factory-20261103/sfw/PIPES.md`).
Gate scripts: `scripts/pipes/` in the lumen tree. Work on primo,
branch `pax/lumen-sfw-pipes` (worktree
`~/.local/share/pax/sfw-pipes-20261103/lumen-wt`).

## The spine

Every pipe is Describe → Propose → Freeze → Emit → Prove applied
to one kind of state. Generation against an unwritten record is
forbidden; a proposal is not an asset; canon is adopted or
changed only by the Owner's ruling on a numbered D-629 verdict
pack; emitters are named, versioned, deterministic; every stage
leaves a conformance run record or it did not happen.

## Lane law (never soften)

- Every run stamps `lane: qompass`, `origin_lane: qompass`,
  `content_label: sfw`.
- Intake accepts only `content_label: sfw`. `nsfw` →
  `lane_mismatch`; missing/other → `lane_unclassified`
  (unclassified defaults to the NSFW side, fail closed).
  Refusals are typed, name the offending ids, and happen before
  any mutation — a refused run leaves inputs byte-identical.
- Nothing NSFW is authored, stored, or processed in a Qompass
  tree. Content questions that arrive unclassified are refused,
  never investigated by processing them.
- No pipe declares a visual PASS: measurements are floors, the
  Owner's eye is the verdict (D-221/D-629).

## Running the gates

All scripts are Python 3, stdlib only, run from the lumen tree.

- Lane gate: `python3 scripts/pipes/check_lane.py <file.json>...`
  — exit 0 accepted, 3 refused (typed code per file).
- Canon census (`lumen-canon-census 1.0`):
  `python3 scripts/pipes/canon_census.py <manifest.json> --out <census.json> --record-out <run-record.json>`
  — exit 0 iff canon verifies. Staleness:
  `canon_census.py --check-stale <census.json> <manifest.json>`.
- Conformance: `python3 scripts/pipes/run_record.py verify <run-record.json>`
  — CONFORMS (exit 0) or REVIEW (exit 4). REVIEW means
  unverified, not failed; downstream gates treat it as
  not-yet-run.
- Variant sweep (Stage 1): `scripts/pipes/sweep_variants.py`.
  Full form:
  `python3 scripts/pipes/sweep_variants.py <rig.inx> <import-dir> <out.json> --render-bin <puppet_render> --record-out <run-record.json>`.
  **Prerequisites — all three, in this order (undocumented
  before 2026-12-01, V1 lane F2; skipping any one fails with
  an unhandled traceback, not a typed refusal):**
  1. **Build the two rig-core example binaries** — the sweep's
     renderer and its importer are examples of the
     `lumen-rig-core` crate, not workspace binaries.
     `lumen-rig-core` carries its own `[workspace]`, so a
     root-level `-p lumen-rig-core` matches nothing; build by
     manifest path from the lumen tree root:
     `cargo build --manifest-path crates/lumen-rig-core/Cargo.toml --example puppet_import --example puppet_render`
     (binaries land in
     `crates/lumen-rig-core/target/debug/examples/`).
  2. **Author the `.inx` fixture** (the Stage-1 fixtures are
     generated, not checked in):
     `python3 scripts/pipes/author_fixtures.py <fixture-dir>`
     writes `props-stratum1.inx` and `outfit-pupil.inx` into
     `<fixture-dir>`.
  3. **Import the `.inx` first** — the sweep's `<import-dir>`
     argument is NOT the fixture directory; it is the
     imported-puppet directory (`model.json` + `puppet.json` +
     textures) produced by the importer over the same `.inx`:
     `crates/lumen-rig-core/target/debug/examples/puppet_import <rig.inx> <import-dir>`.
     Only then run the sweep, pointing `--render-bin` at the
     `puppet_render` binary built in step 1.
  Driven in that order the sweep passes 5/5 parameters with
  the rest-frame double-bake byte-identical (V1 evidence,
  re-validated cold in F19).
- Effects (Stage 2): `scripts/pipes/fx_eval.py` over
  `lumen-fx/1` records (format: `docs/pipes/FX-FORMAT.md`) —
  replay hash + photosafety flash gate.
- Enemy genesis (Stage 3): `scripts/pipes/enemy_genesis.py`
  over a family record — canonical variant table + pinned
  genesis hash.
- Asset records: `scripts/pipes/asset_record_check.py stamp
  <sidecar.json> [--lane qompass|ntranch]` enforces the D-865
  metadata law (status born candidate, auditable history,
  keeper only with its gate ref; made_by in the girl-name
  roster in all three layers — an unnamed model is refused)
  and `chain <chain.json> [--asset <file>]` enforces
  keeper-chain completeness (art bible §1.1): an asset without
  a complete chain is not a keeper.

## Hard lessons (codified 2026-11-03, mcp-codify pass)

- **A parameter sweep cannot see layering.** The evaluator
  paints descending zsort (smallest = frontmost); the first
  outfit sweep "passed" with the cloak in front of the body.
  Every visual gate carries centre-pixel / layering probes
  alongside its sweep — a sweep alone is not evidence about
  what covers what.
- **Malformed input is a typed refusal, never a traceback.**
  Local models author the records these pipes eat: missing
  fields, zero weights, float seeds, NaN-adjacent shapes are
  the normal case, not an edge case. Every pipe validates
  structure before it computes (`genesis_family_invalid`,
  `fx_record_invalid`, `fx_unbounded`, `fx_unreadable`), and
  the conformance verifier returns REVIEW on structural
  anomalies — a verifier that crashes converts unverifiable
  into unhandled, and D-713 routes unverifiable to REVIEW.
- **Bounded work is part of the format.** Variant counts,
  duration steps, emitter counts, and total particle-steps
  carry named caps; oversized is refused (`fx_unbounded`),
  never run. A data file must not be able to exhaust the host.
- **Refusals are pre-mutation, including checks.** The
  genesis pin is compared before the variant table is
  written, so a refused run leaves no artifact a downstream
  step could consume by mistake.

## Tutorial-derived SFW technique transfer (2026-11-30)

Adapted by tutorial-adaptation lane D from the estate's YouTube
Blender-tutorial extraction corpus (public tutorials; SFW
technique). Sources of record:
`~/workspace/tutorial-extraction-20261125/youtube/DISTILLED.md`
and the build-out map in
`~/workspace/tutorial-value-buildout-20261125/PLAN.md` (whose
items target torogao-side hosts; this section is the SFW/lumen
transfer of the same techniques — grammar transfers, assets
never do). These are codified design/spec guidance for lumen
and SFW game work, **not implemented code**; implementation
status is stated per item and owed as named follow-on work.

- **Cadence transform (adopts-as-data).** Held keys with
  Constant interpolation as a pure curve transform over a spec
  field {hold: N, channel ranges} — the held-cel / drawn-pose
  cadence skills' authoring counterpart on the data side.
  Twin-provable by construction. Not yet implemented in
  lumen-rig-core; highest determinism-per-effort in the corpus.
- **Three-chain FK/IK/deform contract (cross-reference).**
  When lumen exports a character to the canonical rig, the
  compiler-facing contract is: FK curves, IK targets + poles,
  a per-limb `fk_ik` channel, deform chain resolved at compile
  time. Verified 2026-11-30: no `fk_ik`/three-chain surface
  exists in the lumen tree yet — this section is the standing
  pointer so the contract is not re-derived when the export
  work is scoped.
- **Toon/render grammar for SFW titles.** Parameterised
  inverted-hull outlines (thickness, noise scale/strength) with
  the outline as a separate pass so lines are independently
  tintable downstream; channel-keyed multi-ramp lighting (each
  light routed to its own ramp in one material); Bayer-matrix
  dither as the standing cure for banding in quantised light;
  two-Kuwahara mix (~50/50 anisotropic + broad) as the
  painterly-post candidate. Design guidance for lumen/SFW
  rendering decisions; no shader code is claimed landed.
- **Garment convention (adopt now, no build).** SFW garments
  are authored as named pieces with piece-shaped UVs from the
  start — this keeps both the pattern route and the extrusion
  route open for later garment work.
- **Retopo protocol (checklist).** Landmarks first → fill →
  Shrinkwrap Project/Negative apply cycles → Slide Relax.
  Complements the `lumen.retopo-bench` discipline recorded in
  `local-blender-rigify`.
- **Curve-chunk hair as data.** Hair chunks generated from
  curve data (spine + per-point radius/tilt + shared circle
  profile) — deterministic, no bespoke geometry-nodes hair
  system (the corpus's ~44 h + flicker cautionary case is the
  counter-evidence).
- **Timing-law parameters.** Per-part timing offsets (+1–2 f
  settle) and head-lag (the head's extreme lands on the body's
  largest-spacing frame) as first-class scene-spec parameters;
  squash deforms shape, never pivot scale. Pairs with
  `local-sprite-acting` and `local-game-feel-juice` (hit-stop
  and impact grammar already live there).

## Placement discipline

Procedures start as this skill + scripts. The three graduation
candidates (genesis ledger, canon census, keeper-chain
registry) move server-side only on demonstrated enforcement
need, recorded in PIPES.md §0 — never preemptively, and never
as a new MCP server without an Owner ruling.

## Engine-era lumen (added 2026-12-01, skill-card audit U4)

The Nov-3 pipes above are the content layer. Lumen is also an
engine, and the engine era is now the larger surface. **Lumen's
version of record is 0.2.0** (dev register; the surface may move
within 0.x — no register crossing without an Owner act).

### Lumen is torogao's SFW sibling — and independent of it

- **SFW sibling (Owner ruling, 2026-11-29):** lumen is the
  estate's SFW game engine, torogao's SFW sibling — the shared
  animation core (deterministic evaluator semantics,
  motion-clip/2 freeze format, rig/constraint model, facestate)
  is carried into lumen as SFW mechanism under Bloch law;
  torogao's NSFW-pure content, assets, and worked examples
  never cross. The lane wall in "Lane law" above is this
  ruling's intake face and is unchanged.
- **Independence (Owner ruling, 2026-12-01):** lumen and
  torogao must each be usable independently of the other —
  both are published as free desktop/phone apps. Shared
  mechanisms therefore land as **self-contained shared-core
  crates that each app bundles and consumes on its own;
  neither engine may become a runtime dependency of the
  other.** A design that makes lumen call torogao at runtime
  (or the reverse) violates the ruling, however convenient.

### `engine-session/1` — freeze / replay (29 tools)

Lumen's in-process `engine_*` tools (host
`lumen_engine::eval::EngineSession`) log every call against
its session as it executes. Two tools, added 2026-12-01,
took the registered surface **27 → 29 tools**:

- **`engine_session_freeze`** `{session_id, path}` — freezes
  the session log to a project-relative `.json` record in
  format **`engine-session/1`**: session id, rig path +
  document SHA-256, the rig document and every loaded clip
  document embedded (each with canonical SHA-256 and freeze
  hashes), the ordered `calls[]` (gapless `seq` from 1, full
  args, outcome evidence — frame, pose hash, delivery
  provenance receipts), `final_state` (frame, pose hash,
  canonical pose body), the named determinism `residue[]`,
  and `record_sha256` over the canonical record. Freezing
  neither closes nor alters the session.
- **`engine_session_replay`** `{path}` — read-only, opens no
  live session. Verifies in order: format tag → record hash
  → embedded document hashes → rig parse → per-call
  re-application with outcome comparison → residue equality
  → final state. Divergence is a typed refusal
  (`LMN-REPLAY-DIVERGED`, `LMN-RECORD-HASH`, …), never a
  partial success.
- **Residue, named per record:** exactly one call class is
  non-replayable — `engine_deliver_asset`, whose canon-gate
  verdict and `engine/deliveries.jsonl` ledger append are
  external state. It is provenance-logged, not replayed
  (counted in `calls_skipped`); everything else replays
  deterministically — evaluation is a pure function of
  (rig, clips in load order, frame).
- Freeze and replay are themselves not logged
  (self-reference exclusion). Bounds are typed refusals:
  100 000 calls, 128 clip documents, 64 MiB record size.
- Record of record:
  `~/workspace/dual-usability-rewrites-20261201/SESSION-RECORDS-RECORD.md`
  (landed lumen main `9755650`; gates incl. tamper and
  removed-call controls TRIPPED both directions).

### The G-1 bridge — GLB → `lumen-rig/1` (`gltf_rig`)

The engine session opens **only** a `lumen-rig/1` JSON
document (`engine_session_open` refuses a GLB by name,
`LMN-PATH`). A factory GLB enters through the bridge:
**`gltf_rig <file.glb> [out.json]`** (lumen-factory bin,
beside `gltf_ingest`; exit 0/1/2 as there). The lowering
follows the Owner's G-1 rulings (2026-12-01, adopting the
F20 proposal in
`~/workspace/skill-card-audit-20261201/buildout/F20.md`):
nodes are the **skin joints only**, rest transforms
re-expressed relative to the nearest joint ancestor;
per-mesh morph target names flatten to unique rig ids
(collisions qualified `<mesh>#<name>`, empties synthesised,
ids capped at 64 B); **`Fac_`-prefixed morphs are declared
face channels**; **one parameter is synthesised per
morph** (id = morph id, default `[0, 0]`, bound to the
morph) — drive bridged morphs through parameter channels
in clips, since the parameter apply pass overrides
face-composed morph weights in the pose (the composed
values still land in `engine_face_state`); a GLB over the
**64-morph ceiling is refused whole**, naming cap and
count; the rig's name is the GLB's **file stem**.
Admission of record: the X2a hop-4 re-run on the Cordelia
GLB (54 joints / 36 morphs) — open → clip → step → pose /
face → freeze → replay `matches_record: true`, with the
GLB-refusal and record-tamper controls tripped.

### `generation-record/1` — provenance on every generation

Every generated artefact's output record carries one uniform
`provenance` block in format **`generation-record/1`**,
written by the broker/service that ran the generation —
never by the caller: seat, models (id, role, version,
sha256 — the hash is the identity of record), workflow
(id + sha256), resolved seed, the full effective parameter
set, a reproducibility class with its named residue
(`byte_exact` reserved / `same_seat` / `external_engine` /
`unclassified`), lane stamps, and the artefacts' hashes and
byte counts. Lumen's seat stamps the block into every
generation manifest (txt2-img and img2-img share the one
manifest path); `verify_manifest` re-checks a manifest's
provenance against the admitted checkpoint hash, template
hash, resolved seed, and output bytes on disk, refusing by
field name. Lumen's ComfyUI backend class is
`external_engine` — byte equality of a re-run is bounded to
the same engine build and device, and the residue says so
on the artefact. Record of record:
`~/workspace/dual-usability-rewrites-20261201/GEN-REPRO-RECORD.md`.

### CLI / MCP parity faces

One shared face function per operation serves both the MCP
tool method and the CLI subcommand — same library calls,
same request structs, same rendered result string; the CLI
prints the same string and maps `Err` to exit 1 (argument-
syntax failures are usage errors, exit 2). CLI faces:
`lumen canon resolve|gate|generate|convert`,
`lumen ingest clip`, `lumen gen status|models|txt2-img|img2-img`,
`lumen discover`. **Single-face ruling:** there are **12**
`engine_*` tools, and they split by state, not by blanket.
The **11 stateful verbs** (`engine_session_open`,
`engine_session_close`, `engine_session_status`,
`engine_session_freeze`, `engine_clip_load`, `engine_seek`,
`engine_step`, `engine_pose`, `engine_face_state`,
`engine_capture`, `engine_deliver_asset`) stay MCP-only by
design — a session id names state inside one server
process and a fresh-process CLI cannot honour the
open → step → capture conversation; parity for that domain
lives in the shared `lumen-engine` evaluator core, which
code callers drive directly. **`engine_session_replay` is
the stateless exception:** it takes only `{path}`, is
read-only, and opens no live session, so the session-state
rationale does not cover it — a CLI face for it has
since landed under this build-out (lane F7):
`lumen engine replay <path>`, on branch
`pax/buildout-f7-parity-20261201` @ `73593183`,
pending merge to main. Record
of record:
`~/workspace/dual-usability-rewrites-20261201/LUMEN-PARITY-RECORD.md`
(parity suite 8/8, incl. four adversarial identical-refusal
cases).

### Lumen's own faces — and the torogao toolbench is not one

Lumen's surfaces are its own, and are censused as such
(D2, `~/workspace/skill-card-audit-20261201/buildout/D2.md`
§1): the **MCP registry** (29 tools at the D2 census;
**32 tools** on the live /opt binary, probed 2026-12-16
— the count of record is the live probe, `src/main.rs`), the
**CLI faces** in the same binary (the pipeline commands
plus the parity faces above), the **A2A registry** (next
section), and the standalone crate binaries (garment
surface, below). Do not describe lumen through torogao's
surfaces: torogao has its own hand surface — the Slint
**toolbench** crate (`crates/torogao-toolbench`), a generic
form renderer over torogao's registry — and it is **not**
a lumen dependency, a lumen surface, or evidence about
lumen's registry shape. The two engines' benches are
separate artefacts under the independence ruling above.
Record of record for the torogao side only:
`~/workspace/dual-usability-rewrites-20261201/TOROGAO-TOOLBENCH-RECORD.md`.

### The A2A face — 58 skills, loopback, off by default

Lumen carries a third face the MCP/CLI parity story does
not cover: the **A2A registry** in `src/a2a/registry.rs` —
**58 skills**, served over loopback HTTP, **off unless
`LUMEN_A2A_PORT` is set**.

- **Dual-registered with MCP (7):** `sprite_info`,
  `validate_atlas`, `style_apply`, `style_list`,
  `vrm_grade`, `vrm_inspect`, `bevy_discover`.
- **A2A-only beside those:** `bevy_call` and `bevy_status`.
- **Not carried on A2A:** the `canon_*` domain, the
  `lumen_*` generation domain, the `engine_*` domain, and
  ingest — none of them has an A2A skill.
- The remaining **~49 skills are sprite-op verbs**
  (`new_sprite`, `crop`, `draw_*`, `dream_*`, `export_*`, …)
  with **no MCP counterpart** — the sprite pipeline's
  CLI-only commands (`split`, `pack`, `clean`, `watch`,
  `upscale`, `split-tags`, `policy`) are their nearest
  relatives, not faces of the same verbs.

### The garment surface — standalone binaries, no MCP face

Landed on lumen main `f549790` (2026-12-01); none of it is
a subcommand of the `lumen` binary and none has an MCP face.

- **`lumen-garment-build`** (crate
  `crates/lumen-garment-build`, standalone binary,
  CLI-only): the G-W1 clothing foundry builder, lumen side.
  Four subcommands — **`draft | build | verify | hash`** —
  over `--resolved / --resolved-freeze / --body /
  --body-glb / --anchors [--anchors-freeze] / --out |
  --out-dir / --station-bar (default 0.040) / --candidates`.
  `draft` emits a `garment-draft/1` document; `build` emits
  the garment GLB + draft + `garment-fit-report/1`;
  `verify` checks a built GLB against its fit report;
  `hash` freezes a JSON document. It is pinned to the
  torogao-side `garment-build` CLI (same four verbs) by the
  **T-G6 byte-agreement gate, PASS of record** — a
  source-level counterpart under the independence ruling,
  not a runtime dependency.
- **`lumen-garment` catalogue** (crate
  `crates/lumen-garment`): parametric garment and hair
  templates (`garment-template/1`, `hair-template/1`) with
  catalogue verbs **list / get / validate / freeze-census /
  resolve**, driven by the crate's `garment-cat` CLI
  (`garment-cat <catalogue-dir> list|get <id>|validate|census|resolve <id> <body.json> [assignment.json]`,
  plus `hash <document.json>`).
- **`lumen-factory` bins** (crate `crates/lumen-factory`,
  its own workspace): **`gltf_ingest`, `gltf_rig`,
  `pmx_census`, `pmx_convert`** — a **PMX/glTF conversion
  factory**. `gltf_rig` is the G-1 bridge (below).
  This is **not** the D-654 parametric character builder
  (`build_character.py`); the two factories share only the
  word. The D-654 builder's invocation lives in
  `local-fleet-parametric-builds` and
  `local-lumen-sprite-to-3d`.

### Bundled canon-core parity (added 2026-12-02, parity-update lane)

Lumen bundles `canon-core` as a workspace member + root
dev-dependency at `crates/canon-core/` — the mechanism is shared,
the canon **data** never is: the bundled registry
(`canon/demo-canon.json`, sha256 `1eb12e7f…`) carries exactly one
synthetic fixture entry, and that hash must not move in a parity
update. Current pin (strengthened statistic — palette presence +
histogram distance beside coverage): tree hash `e64fa2bd…`,
superseding `d83a5c1a…` (kept visible as superseded in
`canon/README.md`). The parity gate is `tests/canon_parity.rs`
(7 tests: pin, fixture hash, strengthened witness terms through
the bundled copy). A parity update touches exactly the vendored
`PARITY.md` / `src/lib.rs` / `src/main.rs`, the gate, and
`canon/README.md`; verify from a pristine export of the landed
main (tree hash, `--locked` suite, CLI battery through the
bundled copy — amend without `--ruling` refuses, exit 3).
Record of record:
`~/workspace/canon-lock-fleet-20261202/PARITY-UPDATE-RECORD.md`
(lumen landing `3abdc363`; suite at that head 1170/0/8 — re-measure
before citing, main has since advanced). Meister carries the same
bundled copy under the same pin — see `local-meister`.
