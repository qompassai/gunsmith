---
name: local-character-art-production
description: >-
  Produce a game's full character-art set to a verified keeper standard:
  canonical design governance (two-model rule, governing-reference rulings,
  quarantine), anchor construction, and gated generation of portraits, face
  sets, whole-body expression portraits, chibi sheets, and idle animation
  strips — with deterministic pixel repairs preferred over regeneration for
  measurable defects. Trigger when starting, auditing, regenerating, or
  extending character art for any game: new character art, design
  convergence, expression/face sets, idle strips, or 'make the art
  consistent'.
metadata:
  content_label: sfw
---


# Character Art Production

The umbrella process for taking a cast of characters from "art exists"
to "every asset shows the same approved person, at production quality,
with the receipts." It exists because AI generation drifts: designs
multiply, filenames lie, prompts that solved a defect get lost, and
plausible-looking output fails the user's eye. Every stage below was
paid for by a real failure; the references carry the evidence.

Plain-English version: settle who each character IS (her keeper
portrait governs each trait in specs of record), build one trustworthy reference picture of her,
derive everything else from that picture in small gated steps, fix
measurable defects with pixel math instead of re-rolling the dice,
write down every keeper and every rejection, and never call anything
done until a human has actually looked at it.

## Parameters (set per game before Stage 0)

| Parameter | Meaning | Light-show values (example) |
|---|---|---|
| `CAST` | character list + their disciplines/roles | 10 companions |
| `CANON_DIR` | where canonical refs live in staging | `~/workspace/light-show-readme-idles/refs/` |
| `STAGING` | per-program staging dir + its record file | `~/workspace/<program>/` + `README.md`/`MANIFEST.md` record |
| `FACE_SPEC` | face-set shape: emotions × variants, delivery size | 11 emotions × base/talk/blink, 512×512 WebP |
| `STRIP_SPEC` | idle strip geometry + deploy size/timing | 3840×640 strip → 144×288 frames @ 200 ms |
| `DEPLOY` | in-repo destinations + naming convention | per `readme-media-refresh` |

Sibling skills own the mechanics this one orchestrates:
`art-direction-loop` (single-image iteration discipline),
`companion-idle-animation` (strip generation/assembly mechanics),
`readme-media-refresh` (README deployment), `mature-avatar-pipeline`
(deterministic sprite-sheet variants), `sprite-acting` (motion
principles), `lumen-sprite-to-3d` (2D→3D).

## The pipeline

### Stage 0 — Canonical governance audit
Inventory every carrier of every character's design (portraits,
sheets, GIFs, picker frames, expression sets, face sets, staging
refs). Classify each by LOOKING at it, never by filename.
**Spec governance is per-trait keeper-portrait governance**
(Owner ruling, 2026-12-01; supersedes the two-model rule as the
spec-governance mechanism — the two-model counting survives only
as 2D asset hygiene, not as how specs are governed): the keeper
portrait governs each trait in specs of record; pin measurements
are artefact evidence; conflicts are reported and the portrait
governs the canon entry, including cross-keeper rulings (Alma's
hair is governed by the D-064 keeper, not the cow-maid keeper).
Route conflicts to an explicit ruling (user pick or a
named governing reference), quarantine the losers (recoverable,
manifested), and log naming debt instead of trusting names.
**NO-EVIDENCE / no-keeper path:** where no keeper exists (Sloane:
no keeper admitted — candidates only), the spec stays pin-derived,
cannot be portrait-based, and carries no portrait fill; unlocking
act is an Owner eye admission of a keeper portrait.
→ [references/01-canonical-governance.md](references/01-canonical-governance.md)
→ Governance of record: `~/workspace/keeper-portrait-canon-20261201/RECORD.md`

### Stage 1 — Anchors
Per character, establish the approved **portrait** as identity
authority and, where full-body work needs it, a **pre-composed
full-body anchor** that already embodies every ruling (pose family,
contested traits resolved). Gate the anchor by eye before anything
derives from it: a bad anchor mass-produces a bad fleet.
→ [references/02-anchors.md](references/02-anchors.md)

### Stage 1A — Parts before derivatives (the parts-assembly method)
The keeper anchor governs identity, but production art is built as
**separable pieces assembled into a whole** — the method behind
industry part-based construction (3D mesh parts on a skeleton,
Live2D drawn parts under deformers, sprite part sheets, pixel part
sheets). Before Stage 2 derives anything, record a **part inventory**
for the character from the anchor: every piece that must move,
swap, or be re-dressed independently (head/face features, hair
sections, torso, arm and leg segments, garment shells, held props),
each with its **pivot or seam** (where it joins and rotates), its
**draw order** among neighbours, its palette entries, and the
proportion reference it answers to. Pieces are drawn **complete
under their overlaps** — the surface hidden by a neighbouring part
exists, with margin, so the assembled figure shows no gap at pose
or parameter extremes. The flattened keeper remains the identity
authority; the separated-part source is a production derivative of
it, never a rival design. Gates: a **solo check** (each part
renders alone, complete at its seams) and an **assembly check**
(the assembled whole, judged at deployment size against the
anchor) — a part set that only reads well flattened has not
passed. For pixel work the same inventory is a part sheet under
palette discipline: one palette of record, parts on the declared
grid, no off-palette colours introduced per part.

### Stage 2 — Gated generation, per artifact class
Generate one class at a time, one character at a time, trial first:
portraits → separated-part source (Stage 1A) → face sets
(base/talk/blink derivation chains) →
whole-body expression portraits → chibi sheet → idle strip (story
arc, two-halves). One focused change per attempt; chain only from
accepted snapshots; budget attempts per round and record every miss
cause-named.
→ [references/03-generation-tactics.md](references/03-generation-tactics.md)
Failure modes and their counters: [references/04-failure-taxonomy.md](references/04-failure-taxonomy.md)

### Stage 3 — Measurement gates
Judge in this order: (1) the human read at deployment size
(strip-read + loop-read for animation; contact-sheet read for sets);
(2) structural audits (component counts, count of figures, framing);
(3) numeric measurements (landmarks, sampled colors) as sanity
floors — never as the primary verdict. A metric pass with a failed
read is a FAIL.
→ [references/05-measurement-gates.md](references/05-measurement-gates.md)

### Stage 4 — Deterministic repair before regeneration
If a defect is measurable and local (proportions off by segments, a
color grade off target, residue/speckle, a wrong emblem, background
defects, off-grid slicing), fix it in pixels with a diff audit —
regeneration re-rolls identity. Escalate to regeneration only when
the defect is structural (wrong design, wrong pose family) or the
deterministic route has failed its own visual gate.
→ [references/06-deterministic-repairs.md](references/06-deterministic-repairs.md)

### Stage 4A — Reskin variants: repaint → re-slice → same rig (added 2026-12-07)
A variant of an already-rigged character (new outfit, new
colourway, restyle) is produced by **repainting the assembled
character and slicing the repaint back into the rig's
existing per-slot regions** — the rig, the draw order, and
every animation survive untouched; only the skin changes.
The identity-preserving discipline is the **silhouette
constraint**: the repaint is generated and then masked per
slot by the *original* region silhouettes (from the atlas
geometry), so the new surface can change anything inside a
part's outline and nothing about the outline itself.
Repaint runs on the estate's local edit route (Qwen edit
route of record) — never a hosted repaint API. Two hard
limits: (1) identity-bearing features (face, eyes, hair
silhouette) are keeper-governed — a reskin that repaints
them is a new anchor candidate through Stage 1 governance,
not a variant; (2) a part whose repaint cannot be contained
by its silhouette (the look needs a different shape) is a
new part through the parts-assembly method, not a reskin.
Gate: the re-sliced skin re-composites to the repaint at
judged size, per-slot alpha matches the original region
masks exactly outside the silhouette, and the variant is
recorded in the keeper chain as a derivative of its anchor.
Mechanism adapted clean-room from the spine-animation-ai
review (its Gemini repaint route was mechanism-reading
only; register in
`~/workspace/spine-animation-ai-review-20261207/`).

### Consistency escalation (cross-stage)
When a character's work keeps failing the same way across
attempts, do not keep re-rolling inside one technique: escalate
on the ladder — corrective guidelines → anchoring /
closest-reference → dataset → stage split / routing → training
— climbing only on a demonstrated, gate-shown failure at the
current rung, with the failure that justified the climb recorded
in the staging record. The same reference carries the
per-character corrective-guideline record (route-behaviour
corrections admitted only by fixing an observed failure —
distinct from keeper-governed trait locks) and the
closest-reference selection procedure (accepted assets only;
closeness never overrides keeper governance).
→ [references/08-consistency-escalation.md](references/08-consistency-escalation.md)

### Stage 5 — Records: keeper chains + staging record
Every accepted file gets a keeper-chain line (path, snapshot ID,
SHA-256, what changed); every rejection is archived cause-named; the
staging record carries per-character sections, gate numbers, rulings,
and the prescribed next move. Refused generations are recorded as
**labeled gaps** — never substituted, never prompt-gamed around.
→ [references/07-process-discipline.md](references/07-process-discipline.md)

### Stage 6 — Deployment handoff
Staging is not the repo. Landing art into a game repo (and deleting
the stale carriers it replaces) is its own authorized step, with its
own diff/stat review. Until then, standing older assets stay
installed: **never install a lesser result as a pass.**

### Downstream — keeper portraits feed foundry specs and builds
Keeper portraits are not only 2D references: they now feed
foundry-spec minting (18 specs of record — the principal minting
plus the second cast; `foundry-spec-minting-20261201/RECORD.md`,
`second-cast-minting-20261201/RECORD.md`), landing as a
`portrait_characteristics` fill per spec, and from there the
parametric builds that author skeleton + weights + panel from the
spec. A keeper admission (or a cross-keeper ruling) is therefore a
spec event, not just an art event: record its downstream effect on
the specs it governs.

## Decision rules (the hard ones)

1. **Classify by looking, never by filename.** Names lie in both
   directions (a "base" file held the canonical adult design; a
   "mature" file held a rejected one).
2. **One governing reference per contested trait.** When two
   canonical references disagree, generation follows the stronger
   full-body one — get a ruling and compose an anchor that embodies
   it instead of re-rolling against the conflict.
3. **Chain from accepted snapshots only.** Rejected versions stay on
   disk, cause-named, and are never resumed from.
4. **A resumed snapshot bundles content + layout.** Edit wording
   cannot renegotiate a bad layout inside a resume; regenerate fresh
   (halves from the anchor) when composition is the defect.
5. **Never use another character's art as a layout template.** The
   generator steals the design, not the layout. Each character's
   recipe uses her OWN references only.
6. **Solved wording is an asset.** When a sentence finally fixes a
   defect, preserve it verbatim in a file; rebuilds from memory lose
   rounds.
7. **Refusals are reported plainly.** A service integrity refusal
   closes that call: no rewording around it, no substitution, a
   labeled gap, retry in a later round.
8. **The reviewer's eyes are the final gate.** An agent's PASS is a
   claim, not a result — the coordinator views the artifact (at
   deployment size, crops at 2×) before relaying any pass, and every
   disclosure (closed eyes, thin margins, a nit) travels with it.

## Output contract

Per program: a staging record containing the governance verdicts and
rulings, per-character keeper chains, gate results with numbers,
archived misses with causes, labeled gaps, and the next prescribed
move — plus the artifacts themselves, phone-readable, one per line.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
