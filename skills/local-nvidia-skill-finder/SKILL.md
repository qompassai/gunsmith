---
name: local-nvidia-skill-finder
description: >-
  Find the right skill for an NVIDIA-domain task (CUDA, GPU kernels,
  serving, training, Jetson, Omniverse, RAPIDS, cuOpt, TensorRT,
  DeepStream) — searches the estate's installed skills first, then
  the pinned NVIDIA reference library, and returns ranked
  recommendations with review verdicts and safety flags.
  Recommend-only: never installs, never fetches the live catalog,
  never adapts on its own. Use when a task touches an NVIDIA product
  area and a skill might already cover it, or when asked "is there a
  skill for X" in an NVIDIA domain.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `nvidia-skill-finder` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43), licences CC-BY-4.0 AND Apache-2.0. Re-authored in estate form with a defining inversion: the source skill searches NVIDIA's live catalog and installs matches (approval-gated `npx skills add`); this estate version searches LOCAL corpora only and RECOMMENDS ONLY — no install path, no `npx` invocation, no live-catalog fetch, no automatic adaptation. Owner-directed adaptation (ruling 2026-12-17 15:27 PT); the review's original verdict on the vendor skill was SKIP (installer front-end), recorded in LANDING.md. -->

# NVIDIA skill finder (estate, recommend-only)

Given a task in an NVIDIA domain, answer "what skill covers this?" from local
corpora, in this order. Stop at the first step that produces a strong match.

## Step 1 — the estate's own skills, always first

Search the installed estate skills (primo `~/.local/share/skills/`, the
home of record; hatch `~/workspace/custom-skills/`, the authoring set; and
the platform-bundled set at hatch `/opt/muse/skills/`: names and
descriptions; `muse.skill_search` covers the hatch sets).
If an estate skill covers the task, that is the answer — say so and stop.
Never recommend a vendor skill, drafted or not, for something the estate
already has; the review's conflict map (REVIEW.md) records the known overlaps
(cccl vs `local-tiger-style-cuda`, cuTile vs `local-tiger-style-triton`, …).

## Step 2 — the pinned NVIDIA reference library

Search the local study clone only (it lives on hatch):
hatch `~/workspace/nvidia-skills-review-20261217/study/skills/<name>/SKILL.md`
and `skill-card.md` beside it. The library is pinned at commit
`1c25de31e8c7b7beadace9a26f6d733c0cb90b43`; say so when recommending from it —
it may lag the live catalog, and checking the live catalog is not this skill's
job. Name only skills you actually found in the clone; never fabricate a
catalog entry or guess a slug.

## Step 3 — attach the estate's verdict before recommending

Every candidate carries its review verdict from
hatch `~/workspace/nvidia-skills-review-20261217/REVIEW.md` (+ CENSUS.md and
the `notes/batch-*.md` record for detail):

- **ADAPT** — an estate draft exists under the review home's
  `drafts/<name>/`; recommend it as
  "adaptation drafted; landing is a ruled step", never as installed.
- **REFERENCE** — recommend as a read-only oracle: study the vendor text,
  adopt nothing wholesale, install nothing.
- **SKIP** — surface as a warning only, with the recorded reason and any
  safety flag (installer behaviour, firmware risk, hosted-data transmission,
  autonomy conflicts). A SKIP skill is never presented as an adoption
  candidate, however well it matches the task wording.
- Primo gating facts ride along: a skill the review found gated off primo
  (e.g. CompileIQ needs CUDA 13.3+ and sm_90/sm_100; primo pins CUDA 13.0,
  sm_86+sm_89) is recommended, if at all, with that gate stated.

## Output

At most three candidates, ranked by confidence (clean product/intent match >
taxonomy-lane match > generic wording). Each carries: skill name, one line on
what it does, source corpus (estate / pinned library), verdict, and safety
flags where any exist. Close with the proposed next step in one line —
adaptation, oracle read, or nothing — as a decision for the Owner or the
commissioning agent. This skill executes none of those steps itself.

## Hard boundaries

- No installs, ever: no `npx skills`, no `hermes skills install`, no copying
  vendor skills into the estate tree.
- No network catalog checks: the pinned clone is the corpus; a failed local
  lookup is reported as "not in the pinned library", not retried online.
- No silent triggering on generic work: "route", "optimize", "deploy", "AI"
  without an NVIDIA/GPU signal is not a match — do the task, mention nothing.
