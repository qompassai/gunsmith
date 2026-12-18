# Local route rubric — which estate route runs which job

The routing half of the consistency workflow, expressed entirely
against estate routes. Hosted provider APIs are **not** routes of
record: under the self-sufficiency doctrine they are optional
accelerants with their fences named, never load-bearing, and a
lane that uses one records the reason. Adapted 2026-12-07 from a
mechanism review of an external model-integration skill whose
provider matrix was hosted-only (register:
`~/workspace/style-consistency-review-20261207/ADAPTATION-REGISTER.md`);
the decision structure is what was adapted — every route named
below is an estate route.

## Decide by capability class, in this order

Ask the questions in order; the first match owns the job.

1. **Is there an accepted image to preserve or edit?**
   → The primo-local Qwen instruction-edit route (route of record
   for still edits; see SKILL.md's route-of-record section).
   *Fence:* Qwen Research License — internal / non-commercial
   use only; nothing produced through it is shipped or monetised.
2. **Is it an origination (no canvas yet)?**
   → wai on primo (txt2img of record, D-1525).
3. **Does the job need several references conditioning at once**
   (a reference pack, turnaround + plates)?
   → The local ComfyUI lanes. Workflow definitions are owned by
   torogao on the NSFW side (Owner ruling 2026-11-29) and by the
   img2video skill's local lanes for motion stills; SFW stills
   use the local ComfyUI seat's own workflows. Feed the pack per
   `local-img2video-pipeline` step 3: consistency comes from the
   pack, not from seed discipline.
4. **Is the defect local and measurable** (a region, a colour, a
   proportion segment)?
   → Deterministic repair first (`local-character-art-production`
   Stage 4). A generative masked edit is the second choice, run
   as a gated edit on route 1 or 3 — never the reflex.
5. **Does the image need legible text inside it?**
   → **Named gap:** no local route of record holds this at keeper
   grade. Typography is locked as artwork per SKILL.md §5, not
   generated in-image. If a job truly needs generated in-image
   text, it is a hosted-accelerant job with the reason recorded —
   or it waits. Do not quietly route it to a local model and
   present the result as on-brief.
6. **Is it motion?**
   → `local-img2video-pipeline` owns it: local LTX / Wan /
   SkyReels lanes per that skill's provider matrix, chosen per
   shot. This rubric does not restate its matrix.

## Routing rules are narrow, with negative conditions

A standing routing rule (in a skill, a staging record, or a
programme's parameters) names four things: the **job class**, the
**route**, the **fallback**, and its **NOT-conditions** — the
requests it must not fire on. "Use the edit route for character
work" is too broad to be a rule. Estate form:

> For <character / art class>, <job class> runs on <route>;
> fallback <route>; this rule does not fire when <an input image
> must be edited / several characters appear / the output is a
> shipped asset under the route's licence fence>.

Default-plus-exceptions: one default route per job class for the
programme; per-character or per-class exceptions recorded where
the evidence supports them. A stage winner is per stage — the
route that wins identity work is not assumed to win composition
(the two-stage split, `local-character-art-production`
reference 08).

## Record what ran

Estate provenance already exceeds "name the model": keeper chains
carry path + snapshot ID + SHA-256, and broker-run generations
carry a `generation-record/1` block (seat, model, workflow hash,
resolved seed, reproducibility class). The rubric's only addition:
when a job is routed *away* from the route of record (accelerant
use, fallback, licence-fence reroute), the keeper-chain line or
staging record says which route ran and why, in the same entry as
the result.

## Failure classes → cheapest fix (estate mapping)

| Symptom | Reading | Cheapest fix |
|---|---|---|
| Output ignores the conditioning image | Wrong route class, or the edit base was a distant asset | Re-route to the reference-conditioned class; swap the base per closest-reference selection — before touching the prompt |
| Service integrity refusal | The call is closed, not failed | Labeled gap; retry verbatim in a later round. Never reword around a refusal |
| Dead snapshot token (`invalid_resume_id`) | Hosted-chain fragility | File-to-file edits from finished on-disk bases |
| Accelerant quota / rate limit | The fallback fired, not the plan | Return to the local route of record; an accelerant outage never blocks a programme |
| Identity holds alone, collapses in scene | Composition is the failing stage | Two-stage split (identity stage, then deterministic composite before any generative composition) |
| Same defect on every route | The asset or the anchor is dirty | Audit the anchor (zoom, per `04-failure-taxonomy.md`) before blaming any route |
