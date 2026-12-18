# 02 — Anchor construction

An anchor is the single image a whole artifact class derives from.
Generation models weight attached references heavily and
inconsistently — when two references disagree, the model picks one
per trait, per figure, per call. The anchor's job is to remove the
disagreement *before* the expensive calls start.

## The authority stack

1. **Approved portrait = identity authority.** Face, age read,
   expression character, hair design, signature traits. The portrait
   is user-approved by definition; if it isn't approved yet, getting
   it approved is the work — nothing downstream starts.
2. **Full-body anchor = pose/outfit authority.** Derived from the
   portrait plus the canonical full-body carrier (sheet frame 0 or
   canonical still). It shows the whole outfit, the working pose
   family, and every contested trait *as ruled*.
3. **Class anchors.** A strip anchor, a chibi template, a face-set
   neutral — each class may compose its own anchor from 1+2, gated
   the same way.

## Pre-composing an anchor when references conflict

When the portrait and the sheet disagree on a visible trait (hair
placement, kit, proportions), do **not** attach both and hope.
Compose one full-body anchor that embodies the ruling:

- Generate (or deterministically assemble) a single full-body image:
  portrait's identity + the ruled trait values, sheet's outfit where
  the sheet governs, working pose of the class it will feed.
- Record in the staging record which reference governed which trait,
  so the next session doesn't re-litigate.
- From then on, that class attaches **the anchor alone** (plus its
  own keeper halves/files as prescribed) — the conflicting original
  is retired as a reference for that class.

> **Example (light-show).** Ondine's portrait wears her braids as two
> front falls over her shoulders; her sheet gathers them into one
> rear fall. Twelve strip generations attached both and followed the
> sheet every time — braids consolidated in every figure. The fix was
> a pre-composed full-body two-falls anchor
> (`refs/ondine_strip_anchor.png`, gated on attempt 1): the next half
> generated from the anchor alone was the first in five rounds to
> carry two front falls in every figure.

## Anchor gating (before any derivation)

View the anchor at full size and at 2× crops. All must hold:

- Identity matches the approved portrait (face, age read, hair).
- Every ruled trait reads as ruled — unmistakably, not arguably.
- Outfit/kit complete and correct; signature props present.
- Clean rendering: no residue, speckle, or matte contamination that
  derivation would amplify (clean deterministically first if needed —
  see `06-deterministic-repairs.md`).
- Framing suits the class (full body with margins for strips;
  tight face framing for face sets).

An anchor that fails is fixed or regenerated — never "good enough,"
because every downstream file inherits it. Record the anchor's path,
snapshot ID, and SHA-256 in the keeper chain; it is a permanent refs
asset for the character.

## Canonical stills

Where a character's canonical full-body still is itself a low-res or
contaminated source (e.g. a small GIF frame), establish the still
first: deterministic deep-clean, and if the source hits its quality
floor, a **clean redraw at production resolution** anchored on the
approved portrait + the pixel still — presented as a pick, never
silently substituted. The pre-clean and pre-redraw files stay
preserved under their own names; promotion to the canonical path
happens only on the user's pick. Any directed fix on the pick
(emblem, flag, color) is applied deterministically and diff-audited
(`06-deterministic-repairs.md`), and the promoted file is re-verified
against the rework it must match (hair color sampled, expression
read) — a redraw can silently darken hair or flatten expression
below the recorded targets.
