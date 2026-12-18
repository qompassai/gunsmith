---
name: local-img-video-mesh-pipeline
description: >-
  Convert a locked design view, a TRELLIS.2 blockout, or video frames into a
  gated, animatable canonical GLB through torogao-meshfit: S0 fail-closed
  intake/freeze, per-part topology disposition, skeleton fitting by hash-bound
  anchor sets, weight transfer, canonical morph carry-over, and the gate
  battery (identity, Chamfer, bend battery, export census, twin-run).
content_label: sfw
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-img-video-mesh-pipeline/SKILL.md (~6695 est. tokens)
- skill.yaml — 1147 bytes
