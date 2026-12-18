---
name: local-headhack-modelled-heads
description: >
  HISTORICAL record skill: the retired headhack route — grafting a modelled
  donor head onto a Daz Genesis 8 body in Blender, fusing armatures with
  Fuse-Skeletons, and fixing face, jaw, and eye bones. The route is RETIRED:
  the standing route is parametric, and donor/statue material is measurement
  evidence only, never a registration target. Load this only for the history
  of why donor grafting was abandoned and the grafting failure modes it
  taught (stray donor bones, UV-name join failure, the priced correspondence
  choice, the crease hunt) — not to build a head. Trigger keywords: headhack
  history, modelled head route retired, donor head grafting, armature fusion,
  Fuse-Skeletons, why not donor heads.
metadata:
  content_label: sfw
---

# Headhack Modelled Heads — HISTORICAL record (route retired)

Terminology: platform terms follow the estate register at
`~/workspace/engine-terminology-20261103/TERMINOLOGY.md` (D-655) —
Blender's object is the armature; "Fuse-Skeletons" is the add-on's
proper name and is exempt.

## Status — retired route, kept as history (2026-12-01)

**This skill no longer describes a standing route. Do not build a head
with it.** It is kept, rewritten as a historical record, because the
failure modes it priced are reusable knowledge for any future grafting
or conforming work.

- **Standing route is parametric.** Heads and bodies are produced by the
  parametric factory from the character's foundry spec (see
  `local-lumen-sprite-to-3d`: identity lock → foundry spec →
  `build_character.py` → panel completion → springs → A10 gates).
- **Donor/statue material = measurement evidence only, never a
  registration target.** For Alma — the character this route was last
  aimed at — the donor routes were REFUSED and retired: statue
  registration was refused and the statue body route retired by the
  statue lane, and her body was built on the parametric/one-import route
  with `alma-base.glb` used as measurement evidence only, never as a
  registration target (`~/workspace/fleet-buildout-20261201/
  PRINCIPALS-RECORD.md` §2.1).
- **The old blocking open item was overtaken by events.** This skill
  previously blocked on "ZERO Daz test assets on primo — the first
  end-to-end run needs an explicit test-asset decision from the Owner
  (which Daz figure, which donor head)". That decision is moot: the
  parametric route produced the fleet's heads and bodies (the two
  second-cast rig batches and the principals, 2026-12-01 records) with
  no Daz asset involved. No Owner decision is outstanding on this route.

Lane: NTRanch lane (adult-lane character work). Studied game rips are RE
evidence only — technique transfers into estate work, ripped assets never
ship in estate products.

## Why this route existed — and why it ended

The estate's portrait-projection head line was closed first. Owner
verdict D-598: "nightmare fuel" — a projected portrait plate on an
egg-smooth shell. H-3 closed read as "eyelid balls"; H-5 closed had eyes
absent. The H-3/H-5 ranking was WITHDRAWN and ranks nothing. Do not revive
the projection route, re-rank its outputs, or patch its plates.

Headhack was the successor hypothesis: a MODELLED head — real head
geometry with its own bones, grafted onto a rigged body — would carry
what projection could not. It was never run end-to-end as the production
route. What ended it was not a single failure but supersession: the
parametric factory matured into the production route (identity carried
by the foundry spec and the Step 0 lock, not by donor geometry), and the
donor route's own test case, Alma, was explicitly refused donor
registration and built parametrically (PRINCIPALS-RECORD.md §2.1, §2.6 —
her face identity is carried by the estimator record and the Step 0
lock; the donor transfer remains halted on its machinery precondition).

## Evidence status of the historical method

- Method of record for the route was a LABELLED RECONSTRUCTION:
  `~/workspace/headhack-20261102/DOSSIER.md` §3, reconstructed from the
  tutorial description's own asset inventory, with `LEARN-INVENTORY.md`
  and `MANIFEST.md` in the same tree. The 85-second teaser carries no
  procedure; the full tutorial it pointed to is gone from YouTube
  (account terminated). Nothing below claims to be a transcript of that
  tutorial.
- The recovered full tutorial, D-609, is archive item
  `videoplayback_20250817_2121` (508.4 MB, ~6,224 s). Its seam method —
  separation, fitting, and weighting — was distilled and gated by
  Night School Plan 28 (both joins rebuilt and bend-measured) and
  landed as `references/HEADHACK-METHOD.md` on 2026-11-08 (per
  D-1088). For those steps HEADHACK-METHOD.md remains the method of
  record — as a historical document.
- Primary source for the fusion mechanics is the repository, not the
  dead video: `github.com/AnimNyan/Fuse-Skeletons`.

## The historical method — five steps (do not run as a production route)

### 1. Base body — Daz Genesis 8 (Victoria 8)

The route started from a Daz Genesis 8 figure as a ready `.blend`, via
the Diffeomorphic importer (`import_daz`) plus the MHX runtime
(`mhx_rts`), installed on the official Blender build for interactive
use. Headless gates stayed vanilla `bpy` per the `custom.blender`
connector law.

### 2. Head donor — game model import

The donor was a modelled game head (the tutorial's case: Dead by
Daylight), imported via the PSK/PSA importer plus the author's
UEShaderScript. Donor meshes and shaders were study material only;
nothing ripped was ever to ship.

### 3. Armature fusion — Fuse-Skeletons (the core step)

The donor head's bones were grafted onto the body rig with the
Fuse-Skeletons add-on (bone mapping, parent reassignment, weight
handling). This fusion — not the import, not the fix pass — was the
headhack.

### 4. Fix pass — face, jaw, and eye bones

After fusion, a dedicated correction pass over the FACE, JAW, and EYE
bones. The tutorial's distributed end state was labelled "Finished
Blender File (with Fixed Face, jaw and eye bones)" — the fixed state,
not the raw fusion, was the deliverable worth sharing.

### 5. What steps 2–4 evidenced

Separation, fitting, and weighting between steps 2–4 are EVIDENCED by
the D-609 source itself, via `references/HEADHACK-METHOD.md`:
separation = delete-above-a-ring with the donor neck left deliberately
long; fitting = snap-to-active ring correspondence after a ring-parity
check; weighting = the donor's vertex groups renamed onto body bones,
then repeated smoothing plus low-weight hand touch-ups modelled on the
body's own painting. The steps outside the seam (import paths, the fix
pass's eye specifics) were never evidenced beyond the labels above.

## Reusable craft — the grafting failure modes (the reason this file survives)

These lessons are route-independent: any future fusion, graft, or
conforming step should price them in advance.

- **Post-fusion stray-bone sweep (Plan 28, C-10).** After any armature
  fusion — add-on or manual — enumerate the bones whose names belong to
  the donor rig but which drive no graft vertices, and delete them. The
  source tutorial's own final failure was exactly this: a leftover
  donor torso bone (`joint_torso_C_01`, plus clavicles) destroyed neck
  deformation until removed.
- **Join precondition (C-04).** Where a graft joins objects (Ctrl+J),
  the UV-map names must match across the joined objects first —
  mismatched names, textures gone, join redone.
- **Correspondence is a priced choice (C-12, priced by Plan 28 Pass 3
  on one donor pair).** **Global scale** (the route's default): the
  donor head is scaled so its ring lands on the body ring (residual
  snap ≤ 0.45 mm) — cheap and clean at the seam, but the head is
  resized (−8.6%/−8.9% on the measured pair), a quiet identity change.
  **Snap-to-active**: per-point snapping keeps donor proportions exact
  and pays at the ring instead — weld strain ~88× the scaled route at
  flexion, kink concentrated at/above the weld, shading normal-step
  excursion 36–39° vs 8–11°. Snap is the right call when the donor
  head's identity *is* the product. Name the choice per graft.
- **Pose-check crease hunt (Plan 28, C-08).** Pose the graft → find the
  crease ("cracking") → repaint → re-pose, until the posed seam shows
  no crease. Where a template weight field exists it stays the primary
  mechanism; the crease hunt is the inspection that catches what the
  field's assumptions miss.
- **Cavity and correction discipline still applies.** Any conforming
  work feeding the current pipeline passes the Wrap contract in
  `local-lumen-sprite-to-3d` (W-4 exclusion subsets for cavities, W-8
  correction layer, W-10 blend-don't-swap).

## Acceptance — unchanged, and it binds any head however built

- Every head, by whatever route, goes through
  `local-face-plausibility-gate` §2.1–§2.8 on the FINAL delivered
  artifact: singularity, layer order, positional and state possibility,
  temporal consistency, and the closed-state purity checks (§2.6–§2.8).
- Eye specifics: both eyes ganged (they move, roll, and close together),
  baseline aperture 0.85, and the closed state reads CLOSED — one lash
  arc per eye, no ghost silhouette, no placed-on region.
- One impossibility fails the head outright. There is no averaging, and
  a self-assessed PASS is only "no impossibility found in the frames
  read" — the Owner's eye is the final gate.

## Historical review checklist (for reading old headhack records, not for new builds)

- [ ] Record predates the 2026-12-01 retirement, or explicitly cites this
      skill as history.
- [ ] Evidence status stated per step: reconstruction vs evidence vs
      `HEADHACK-METHOD.md`.
- [ ] Fusion records show the stray-bone sweep (C-10), UV-name match
      before join (C-04), and the correspondence choice named per graft.
- [ ] No record presents a donor head, statue, or Daz figure as a
      current registration target or production input.
