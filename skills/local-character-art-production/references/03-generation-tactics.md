# 03 — Generation tactics per artifact class

Shared rules for every class: one focused change per attempt; chain
from the last **accepted** snapshot only; per-round attempt budgets
with cause-named archives; the age lock in every prompt ("adult in
her early twenties, adult proportions — not a teenager, not older");
per-character trait locks restated verbatim in every call (the model
does not remember them between calls); solid flat magenta `#FF00FF`
background for anything that will be keyed. Class specifics follow.

## Portraits

- Generate anchored on the character's style authority refs; the
  portrait is the identity contract, so iterate it with the
  `art-direction-loop` discipline until the user approves it — fleet
  work waits for this approval.
- Watch the two drift directions: aged-up (sterner, weathered) and
  chibi-drift (oversized head/eyes). Name the intended read in the
  prompt and gate by eye against it.

## Face sets (close-up dialogue faces)

Shape (parameterize): one directory per character; per emotion, a
triple — **base** (eyes open, mouth closed), **talk** (mouth open),
**blink** (eyes closed) — delivered at a fixed square size on a
uniform dark background, framing a hard contract (tight head close-up
that still reads at the small in-game mugshot size).

Derivation chain — the whole tactic is *edit, don't generate*:

1. Build the **neutral anchor** from the approved portrait
   (reframe/edit). Gate it: identity, age read, any directed
   identity-clarity traits, and the character's resting expression
   character (e.g. a soft resting smile where directed).
2. Each emotion **base** is a single-change edit of the anchor (or
   of an existing approved expression asset mapped to that emotion,
   with background/framing restored to contract — counted honestly
   as *edited*, not *reused*, when so much as a background changes).
3. Each **talk/blink** is a single-change edit of *its own emotion's
   base file*. Variants are never independently generated — identity
   cannot drift inside a triple that way.
4. Prefer file-to-file edits from the finished on-disk base over
   snapshot resumption for fleet work: snapshot tokens can die
   mid-run (`invalid_resume_id`); files don't.

Expression rules that gate:

- **Eyes-open talk:** a talk frame must keep the eyes open (mouth
  open ≠ happy squint). The recurring failure is talk collapsing
  into a closed-crescent smile — reject and redo.
- **Blink keeps the emotion:** a blink changes only the eyes — brow
  angle and mouth from the base survive untouched. The recurring
  failure adds a whole-face scrunch; reject.
- **Neighbor distinctness:** check the confusable pairs on the
  contact sheet (sad/worried, determined/angry, annoyed/angry) —
  each emotion must read as itself at delivery size.
- Assemble a per-character **contact sheet** with labeled GAP cells
  for anything undelivered; verify it cell by cell.

> **Example (light-show).** 10 characters × 11 emotions × 3 variants
> = 330 files, all derived by the chain above; trial on one character
> approved before the fleet ran. Two sets later regenerated wholesale
> when governance ruled their anchors non-canonical — archived in
> place, rebuilt from the new canonical portraits through the same
> chain. Record: `~/workspace/light-show-faces/MANIFEST.md` +
> per-character provenance files.

## Whole-body expression portraits

- One generation per emotion, from **two authorities**: the portrait
  (face/finish) + a full-body outfit authority (sheet frame 0 /
  canonical still), with the emotion's canonical recipe text in the
  prompt.
- **Whole-body uniqueness is a hard gate, not a nicety:** every
  emotion carries unique body language — posture, stance, hands,
  weight, props. Work from a shared pose table (one row per emotion:
  e.g. angry = planted-wide forward lean + fist; embarrassed =
  neck-rub + knees in; worried = clasped hands + hunched lean-in)
  adapted to each character's discipline props, and check
  **pairwise** on the contact sheet: any two portraits sharing a body
  = regeneration of one.
- Trial on one character first; the fleet waits for the user's
  verdict on the trial, including any binding amendments (the
  whole-body rule itself arrived as one).

> **Example (light-show).** Trial: 9/11 first-pass, 2 service
> refusals left as labeled gaps. Fleet: 106/110 delivered; the four
> outstanding slots (two characters × angry/sad) are all refusals,
> standing as labeled gaps for a future-session retry. One character's
> special-slot portrait was redone after the user caught chibi drift
> — re-anchored on her keeper scene art, **not** chained from the
> rejected trial; the rejected file is preserved, named as a trial.

## Chibi sheets

- Build the chibi from the **canonical adult design** (never from a
  superseded sheet design the chibi happens to resemble).
- Proportion gate = **landmark audit**, not bbox: measure head /
  torso / legs / arm / face segments on the idle row and compare
  against the governing reference's measured plan (see
  `05-measurement-gates.md`). A sheet can match total height exactly
  and still read wrong.
- Segment defects are repaired deterministically
  (`06-deterministic-repairs.md`) in preference to regeneration —
  generators given the governing character as a proportion reference
  have bled her design into the result before.

## Idle strips

The strip is a class of its own; mechanics live in the
`companion-idle-animation` skill. The production-level tactics:

- **Script a story, not a sway.** Each strip is a small readable job
  in the character's discipline, beat by beat across the frames
  (test → validate; seat plug → squeeze → inspect; poor signal →
  booster up → bars filling → happy full-signal close), closing back
  to the start pose. Looped stills with micro-shimmer fail the
  standard however clean they are.
- **Expression is half the deliverable.** Faces need a journey
  (rest → attentive → concentration → release → satisfied), with
  range from *variety*, inside the character's directed register
  (soft ≠ flat; beaming is also a miss when the register is soft).
- **Two-halves method for count control:** generate 6 + 6 and
  concatenate; full-strip generations have unstable counts
  (10, 13, ~18 all observed against a 12 spec).
- **Amplitude lives inside the pose family.** Feet planted, figure
  standing; motion = a named part traveling a designed arc + head/
  weight life. Overshoot wording produces crouches, jumps, and dance
  steps — the generator leaves the idle entirely.
- When generation can't reach a character at all, a **procedural
  derivation** (masked warp of the locked still: breath confined to
  torso/shoulders/head, face and props rigid) is an honest interim —
  labeled as derived in the record, and understood to be a looped
  still by the liveliness standard: it stands until a drawn strip
  passes, and is never described as the final answer.
