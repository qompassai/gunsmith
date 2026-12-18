---
name: local-hotel-tales-grammar
description: >-
  Apply the Hotel Tales visual grammar as MoonDeep's whole-game art
  direction: painterly airbrushed anime rendering, glossy skin
  highlights, ornate costuming, blurred warm interiors, the dollhouse
  cross-section map, and the duality chromatic law (warm register =
  parchment dialogue UI; teal register = minimal-bar UI; flattened
  painting is a defect). Grammar-level reverse engineering only —
  the negative test guarantees no character, composition, or costume
  from the reference survives. Use when generating, editing, or
  art-directing MoonDeep art, ardor keeper chains in this grammar,
  or any surface that must read in the warm/teal duality.
  Trigger keywords: Hotel Tales grammar, duality chromatic law,
  parchment register, minimal bar register, dollhouse cross-section,
  MoonDeep art bible, warm amber burgundy teal-glow palette.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: ntranch
  content_label: sfw
---

# Hotel Tales Grammar — MoonDeep's art direction

> **Source of record:** the MoonDeep art bible
> `docs/art-bible-hoteltales-grammar.md` on primo, MoonDeep repo
> branch `pax/moondeep-slint-design-20261126` @ f062af7 (design lane
> landed 2026-11-26, local, no push). The repo stays canonical;
> this skill carries the working extract. Full grammar:
> [references/hotel-tales-grammar.md](references/hotel-tales-grammar.md).
> Naming discrepancy (Odette/Odile vs Solenne/Umbra) is flagged,
> not silently resolved, in
> [references/naming-discrepancy.md](references/naming-discrepancy.md).

Plain-English version: paint everything like a warm, candlelit,
airbrushed anime illustration — glossy skin, ornate costumes, soft
blurred interiors — and let colour tell the story of two selves:
warm amber/burgundy/parchment for the outer self, black/teal-glow
for the inner self. One rendering grammar, two lightings. If a
painting arrives flattened into a single layer, it is a defect.

## The grammar in one screen

- **Rendering:** painterly airbrushed anime; soft airbrushed
  shading with smooth value transitions; glossy specular
  highlights on skin — skin reads lit and slightly luminous,
  never flat-cel.
- **Faces:** large expressive eyes, saturated coloured irises,
  heavy lash lines; coloured eyeshadow/blush washes are state
  instruments, not just makeup.
- **Costume:** ornate by default — gold trim, gems, layered
  fabrics, small worked details (clasps, chains, embroidery)
  carrying identity. Applied to MoonDeep's own costume lines only.
- **Framing:** full-screen visual-novel framing — character large
  in frame over a softly blurred painterly interior; depth-of-field
  separation between the character plane and the world plane.
- **Space:** the map is a dollhouse cross-section — cutaway rooms
  stacked in one tall composition (v1: the town only, Decision 10).
- **Palette:** warm amber / burgundy / cream base world, lit like
  candlelight and old wood; teal-cyan glow accents reserved for
  magic, signage, and eyes — and, in MoonDeep, rationed to the
  uncanny (see the chromatic law).
- **Motion:** animated scenes are the norm, including animated
  background characters; stillness is a choice, never a default.

## The duality chromatic law (the heart of the grammar)

The warm-base-with-teal-glow palette structure is split into two
registers that share one world. The scene's grade — which register
it leans toward — is a readout of who is ascendant, driven by game
state (Depth tier, live clauses, subspace, the Succumb band)
through the shell's grade parameter. Art supplies the graded
layers; it never decides the mix.

| Element | Warm register (outer self) | Teal register (inner self) |
|---|---|---|
| Light | Warm amber, candlelight, daylight through shrine glass | Cool shadow, moonlight, teal-cyan glow sources |
| Base palette | Cream, burgundy, candle gold | Black-plum, deep violet shadow, ink |
| Accent | Gold trim, warm gems (amber, garnet) | Teal-cyan glow (eyes, motes, moonwell light), silver |
| Skin | Airbrushed warm, soft specular | Same airbrush grammar, cooler key light, stronger glow rim |
| Costume | Ornate rule in gold: worked trim, layered fabric, heraldic detail | Same silhouette re-dressed: darker fabrics, silver and teal work, details loosened or re-purposed |
| Where it rules | Town by day, the church, standing dialogue, the vow's surfaces | Subspace, the moonwell, night, close-up scenes, Depth's surfaces |

Naming: this skill follows the **primary commissioning log**
(2026-11-26) — **Odette warm / Odile teal**. The synthesis and the
art bible's later rename amendment say Solenne/Umbra. Both
citations are carried in references/naming-discrepancy.md; do not
rename in this skill without an Owner reconciliation.

## The two UI registers (chromatic law applied to UI)

- **Parchment register = warm register.** A parchment panel with
  torn ornate edges, serif text, a dark nameplate. Default for
  standing scenes and town dialogue — and the contract ledger's
  native surface: clauses set as numbered articles with §
  citations, the proposer's name in the nameplate position, a
  seal-space where the signing mark lands.
- **Minimal-bar register = teal register.** A minimal translucent
  bottom bar — name and one or two lines, nothing else — that gets
  out of the art's way. Reserved for close-up framing: trance and
  subspace scenes, clause-signing moments, Succumb-band beats,
  mirror moments. A signing scene plays in the minimal register
  over the close-up; the signed clause then appears in the ledger
  in the parchment register.

## Production rules

1. **Masters at the texture ladder's top.** Every plate, portrait,
   and layer authored and banked at full master resolution,
   lossless; step-downs are measured derivatives, never new
   masters.
2. **Layered authoring from the first stroke.** The layer stack —
   background plate / mid props / body base / costume layer / hair
   (back, then front) / expression overlay set / state-wash overlay
   (blush, eyeshadow) / glow FX / foreground vignette — each layer
   a separate master. **A flattened painting is a defect**, not a
   shortcut: it cannot breathe, blink, sway, or change expression.
3. **Layered grade, not two painted grades** (Decision 11): one
   plate per location plus grade-mixed layers (glow, shadow,
   accent, atmosphere) whose mix the grade parameter drives; the
   grade can move mid-scene.
4. **Palette tokens are estate values.** Named tokens shared by
   art and UI (warm set: cream, burgundy, candle gold, warm amber;
   teal set: black-plum, deep violet, teal-cyan glow, silver;
   shared neutrals: parchment, ink). Hex values are tuning —
   proposed at first use, adjusted at the keeper gate, recorded in
   the art bible when they settle. **Never sampled from the
   reference.**
5. **Teal-cyan glow is rationed.** Glow marks the uncanny: the
   inner self's eyes, Whisper Motes, moonwell water, trigger
   moments. If everything glows, nothing does.
6. **Dollhouse markers are miniature figures** in MoonDeep's own
   proportions (Decision 12) — not chibi heads; the estate's chibi
   form is a separate canonical model line, never UI shorthand.
   The dollhouse also carries a circular day/time medallion HUD.
7. **Identity lock still governs.** This grammar sets the
   *rendering* grammar, never a new face: silhouette, palette, and
   face/body proportions lock against the canonical references
   (keeper-portrait governance) before detail work.

## Consistency escalation in this grammar

MoonDeep art production runs the estate consistency ladder
(mechanism of record: `local-character-art-production`
reference 08) with grammar-native corrections:

- **Corrective lines here are grammar-failure lines** — a
  painting arriving flattened into one layer, teal glow spent on
  an ordinary moment, the warm register bleeding into a
  minimal-bar surface, skin reading flat-cel instead of lit. A
  line is admitted to the scene's or character's record only
  when it has fixed an observed, archived failure; it is never
  a restatement of the grammar itself (the grammar above already
  says what the art is — a corrective line says what the route
  keeps getting wrong about it).
- **Closest reference means closest accepted keeper in this
  grammar** — same register first, then framing, then pose — as
  the edit base. The reference work is never an edit base, a
  conditioning image, or a closeness candidate (negative test).
- **Climbs are recorded** in the MoonDeep staging record with
  the gate failure that justified them. The acceptance gate
  below remains the verdict: no corrective line, base swap, or
  ladder position overrules a failed grammar test.

## Dual usability

**Agent surface (generating/editing art):** put the grammar in the
prompt/edit instruction as named elements, not vibes — rendering
(airbrushed, glossy skin specular), eye grammar, ornate costume
detail, depth-of-field framing, the target register's palette
tokens, and the layer-stack requirement. Chain edits per
`local-art-direction-loop`; judge per the acceptance gate below;
record keepers per `local-character-art-production`.

**Human surface (art-directing by hand):** work the checklist in
references/hotel-tales-grammar.md §"Hand checklist" — one pass per
element, at judging size, before any keeper call.

## Acceptance — the style gate

A scene, portrait set, or UI surface is admitted when all three
tests pass, judged at judging size, item by item against the
grammar (never by numeric proxies alone):

1. **Grammar test** — airbrush + specular rendering, eye grammar,
   ornate costume detail, depth-of-field framing, palette
   structure, correct UI register for the scene type.
2. **Two-register test** — the same scene in both registers reads
   as one world under two lights: same geometry, same girl,
   different ascendancy.
3. **Negative test (clean-room boundary, binding)** — nothing in
   the frame is the reference's: **no character, composition,
   costume, or location design survives** comparison with the
   reference's screenshots. Grammar yes; artefacts no. No frame of
   the reference is traced, rotoscoped, or used as an underdrawing.

Plus layer completeness: the asset arrives as the full layer
stack, at master resolution, with measured step-down derivatives.

## Consumption of record

- MoonDeep whole-game art direction (the art bible) and the
  MoonDeep mobile/Slint rebuild.
- Ardor keeper chains — commissioned 2026-11-26 as MoonDeep's
  authoring front-end, starting with the outer self's anchor chain
  in this grammar.

## Bloch note

This skill carries visual grammar only — rendering, palette, UI
registers, framing. The negative test is its boundary: no content
from the reference, and no NSFW content, lives here.
