# 08 — Consistency escalation: ladder, corrective guidelines, closest reference

Stages 0–6 run a programme top-down. This reference governs the
other direction: when one character's work keeps failing the same
way inside a stage, which *technique* do you reach for next, and
in what order. It exists so that "try harder" is never the plan —
escalation is a decision with criteria, not a mood.

Adapted 2026-12-07 from a mechanism review of an external
consistency workflow (register:
`~/workspace/style-consistency-review-20261207/ADAPTATION-REGISTER.md`).
Mechanisms only, re-expressed as estate procedure; the estate's
governance and gates are unchanged and outrank everything here.

## Triage (one-off requests outside a programme)

Four questions set the starting rung:

1. **What exists?** A description only · one accepted image · a
   keeper set · a curated dataset · a trained adapter.
2. **What is breaking?** One recurring detail · broad identity
   drift · pose/angle range failures · identity that holds alone
   but collapses in scenes · nothing yet (setup).
3. **What is the volume?** One-offs · an ongoing cast programme.
4. **Which routes are live?** Local edit route · origination ·
   local ComfyUI lanes · a training seat.

Map: one recurring detail → rung 1. Broad drift with any accepted
image in hand → rung 2. Range failures at production volume →
rung 3. Alone-fine / in-scene-collapse, or different routes
winning different stages → rung 4. Rungs 1–4 in place and a
specific error still surviving its gate → rung 5.

## The ladder (estate form)

| Rung | Technique | Estate machinery | Cost class |
|---|---|---|---|
| 1 | Corrective guidelines + solved wording | The corrective record below; decision rule 6 (solved wording is an asset) | Minutes |
| 2 | Anchoring + closest-reference selection | Stage 1 anchors; keeper portrait governance; the selection procedure below | An hour |
| 3 | Dataset system | Stage 0-governed reference sets; the identity-dataset pattern (frozen, hash-pinned) | Hours–days |
| 4 | Stage split + per-stage routing | Two-stage split below; routes of record per stage | Hours |
| 5 | Training | LoRA / fine-tune under the estate identity-gate programme; deterministic repair (Stage 4) is always tried before a *generative* post-pass | Days+ |

Rungs stack: a dataset programme still keeps corrective records;
a trained adapter still anchors and routes.

## Climb law

- **Climb only on demonstrated failure.** The current rung must
  have failed against its gate (Stage 3 order: human read first,
  structural audits, numeric floors) on a real use case, with the
  failure archived cause-named. Frustration, volume, and elapsed
  effort are not climb criteria.
- **Record the climb.** The staging record names the failure that
  justified moving up a rung. A climb with no named failure did
  not happen — the work stays at the lower rung.
- **Prompt discipline never outranks a gate.** A guideline, a
  better base, or a cleverer prompt is a hypothesis; the gate is
  the verdict. If the gate passes, the rung was enough, whatever
  the technique's reputation.
- **De-escalation is allowed and recorded** the same way, when a
  lower rung demonstrably holds after a fix (e.g. a cured anchor).

## Corrective-guideline records (rung 1)

A **trait lock** states what the character *is* — keeper-governed,
restated verbatim per the shared rules in `03`. A **corrective
guideline** states what a *route gets wrong about her* — a
behaviour fact about the model/route, not a design fact. The two
live in different places and are never merged: locks in the spec
and prompts; guidelines in a per-character section of the staging
record, headed as corrections.

- **Admission rule:** a line enters the record only after it has
  fixed an observed failure that is archived cause-named (in the
  staging record or `04`). No speculative lines, no style
  description, no restating what the references already show.
  One line per failure, as short as the failure allows.
- **Use:** the character's guidelines are read before generating
  for her, and her historically-wrong traits are checked *first*
  at verification — the checklist order is her failure history,
  not a generic trait list.
- **Retirement:** when a route change or a higher rung makes a
  line dead, strike it in place with the date and the reason
  (rule 13). A guideline that no longer earns its place is prompt
  weight, and prompt weight is drift pressure.

## Closest-reference selection (rung 2)

When several *accepted* assets could condition a generation or
serve as the edit base, choose deliberately instead of by habit:

1. **Candidates are accepted assets only** — keeper-chain members
   and approved derivatives. Never an unadjudicated candidate,
   never another character's art (template poisoning, `04`).
2. **Match in priority order:** pose/body position → camera angle
   and orientation → expression → action. Tag accepted assets
   with those four facts at keeper-chain time so the match is
   findable later.
3. **Governance fence:** closeness never overrides keeper-portrait
   governance. For a contested trait, the governing reference is
   the authority whatever its pose; closest-match selects among
   assets that already agree on governed traits.
4. **Single-conditioning routes:** identity-critical work (face,
   feature-heavy) takes the keeper/governing asset; pose-critical
   work takes the closest pose match. Multi-reference routes take
   the closest match plus the governing anchor.
5. **No close match is a finding, not an inconvenience:** record
   it as an anchor/dataset gap for that character (it is the
   rung-3 shopping list), rather than conditioning on a distant
   asset and hoping.

## Prompt shape by route

The change description is always minimal — say what changes, in
one focused change per attempt (Stage 2). Beyond that, shape
follows the route:

- **Strong reference-conditioned routes** (multi-reference
  editors): the reference carries identity; do not re-describe
  the design or the style in the prompt — re-description competes
  with the reference.
- **Estate local routes** (the edit route of record, origination):
  trait locks and the age lock are restated verbatim in every
  call, per `03` — on these routes the locks *are* the identity
  mechanism, and delta wording applies to the change, never by
  deleting the locks.

## Two-stage split (rung 4)

Failure signature: the character passes alone and collapses in
scene — or one route wins identity work and another wins scene
work. Split the generation:

1. **Identity stage:** generate the character alone, on the
   neutral/keying ground the class already uses, via the route
   strongest at identity, anchored per rung 2.
2. **Composition stage:** place her into the scene. Prefer the
   deterministic composite (keying, plates, measured placement —
   Stage 4 machinery) wherever the art form allows it; a
   generative composition pass is the second choice, run as its
   own gated edit, because it re-rolls pixels the identity stage
   already passed.

Route each stage on its own evidence: the winner of the identity
stage is not assumed to win composition. Stage winners are
recorded per character in the staging record.

## Fix order inside a rung (cheapest first)

When a generation drifts, work this order before climbing:

1. Sharpen or add a corrective guideline (admission rule above)
2. Swap the conditioning asset / edit base (selection above)
3. Deterministic repair (Stage 4) for measurable, local defects
4. Split the stage (rung 4) if the failure is scene-shaped
5. Change the route for that stage
6. Climb a rung — with the failed fix attempts named in the record

## What this reference does not change

Keeper-portrait governance, the Stage 3 gate order, refusal
handling (a refusal is a labeled gap, never prompt-gamed), and
the frozen-evidence discipline of estate datasets: datasets are
superseded by new versions, never curated in place — hash-frozen
evidence outranks a tidier folder.
