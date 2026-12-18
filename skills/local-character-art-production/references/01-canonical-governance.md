# 01 — Canonical design governance

Why this stage exists: character art accumulates. Every generation
round, every tree copy, every "variant" leaves carriers behind, and
within months a character has three faces in circulation and nobody
can say which one she is. Governance is the audit that re-establishes
one truth per character — before any new generation spends money
anchoring on the wrong design.

## The two-model rule

Each character has exactly **two** canonical models:

1. the **chibi / base** form (small-proportioned model), and
2. **ONE adult form** — an early-20s adult portrayal. "Mature" means
   adult proportions and read, never *aged up*: no older, sterner, or
   more weathered features in the name of maturity, and no drifting
   younger either. The approved portrait fixes the exact age read.

Any additional adult design found in any carrier — portrait, sheet,
GIF, expression set, face set, picker frame — is non-canonical by
definition, however good it looks. Multiple takes of the *same* design
(same look, different render) are takes, not designs: one survives by
ruling, the rest are quarantined.

## Audit method

1. **Inventory every carrier.** Both asset trees if the game has
   more than one, plus staging dirs and reference folders. Include
   the quiet carriers: picker/select frames, profile icons, bust
   sheets, expression webps, face sets (classify a set through its
   identity reference + provenance record, not frame by frame).
2. **Classify by looking.** Open the image. Filename, directory, and
   commit history are claims; the pixels are the fact. Build a
   contact sheet per character (all carriers at matched height) —
   the split designs jump out immediately.
3. **Record per character:** canonical pair (with the exact files
   that carry it), extra designs (with their carriers), open
   questions. A design "fully carried" by shipping assets but absent
   from the user's memory is still a design — surface it, don't
   silently pick it.
4. **Route every conflict to a ruling.** The user picks, or names
   the governing reference ("the portrait governs"). Rulings are
   recorded with date + the user's words where practical. A
   documented design that loses to a shipped design is *superseded* —
   say so explicitly; don't let the doc keep ruling from the grave.
5. **Quarantine, never delete.** Non-canonical repo files move to a
   quarantine dir outside the tree with a manifest (sha256, origin
   path, character, design class, ruling reference). Staging copies
   of non-canonical refs may be deleted outright — they are the
   contamination vector for future generations. Code-loaded carriers
   (sprite sheets the engine loads today) are **flagged, not moved**:
   they stay live, visibly listed as known-stale, until a
   regeneration from the canonical design replaces them.

## Naming debt

Expect filenames to lie; log the lies rather than fixing names
mid-flight (renames have tooling dependencies). Recurring traps:

- A file named `*_base` holding the canonical **adult** design; the
  `*_mature` sibling holding a rejected older design.
- One filename, **different images in different trees** (per-tree
  takes of "the same" portrait file).
- `*_sheet_fullbody` that is actually the chibi sheet while `*_sheet`
  is the adult bust sheet — an inversion that invites mis-picks.
- A legacy alias convention (`*_animated.gif` = copy of mature) that
  holds for most characters and silently breaks for one.
- A doc link labeled "Current" pointing at the rejected file while
  the page *displays* the canonical one — the displayed art is the
  authority, not the link target.

> **Example (light-show, 2026-10-06).** The audit found FOUR adult
> designs for one character across her carriers (sheet design,
> brighter GIF variant, painterly still, cyan-braid portrait) — every
> one quarantined, canonical = the GIF design the user chose for its
> expression. Another character's canonical adult existed **only** as
> one README GIF, in a file named `*_base`; her portrait, sheets,
> picker, and faces all carried a second design. A third's shipped
> portrait and locked design doc described two different people; the
> user picked the shipped design and the doc design was recorded as
> superseded. Full record: `~/workspace/light-show-ux/two-model-audit.md`.

## Downstream discipline

- Face sets, expression sets, and strips **inherit** the audit: if a
  set was anchored on a design later ruled non-canonical, the whole
  set is non-canonical and regenerates from the new anchor — archive
  the old set in place, don't patch individual frames.
- When a ruling picks between two carried designs, re-place the
  winner **byte-identically in every tree** and verify by sha256.
- A chibi and adult that don't share a design language (different
  hair color family, different kit) are flagged as an observation
  for the user — the fix is a new chibi built from the canonical
  adult design, gated like any other artifact.
