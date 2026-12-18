# 07 — Process discipline

The meta-rules that keep a multi-round, multi-agent art program
honest. Most were written after the failure they prevent.

## Rounds and budgets

- Work proceeds in **rounds with explicit attempt budgets**
  (e.g. 2 strip attempts, 2 half-generations). A budget that runs
  out closes the round; the record states the result, the best
  attempt, and the **prescribed next move** — written while the
  evidence is fresh, specific enough that the next round starts
  from it verbatim (the wording, the anchor, the one change).
- **One focused change per attempt.** When an attempt changes two
  things, its result teaches nothing. If a fix must be integrated,
  fold it into the proven text as a sentence — restructures are
  themselves a variable (and a documented suspect when things
  regress).
- **Never install a lesser result as a pass.** The standing asset
  stays, byte-untouched, until a full pass exists. "Better than
  nothing" is how rejected designs get shipped.

## Keeper chains and archives

- Every accepted file: one keeper-chain line —
  `path | snapshot <id> | sha256 <hash> | what changed`.
  For any step produced by snapshot resumption, add a lineage
  field before the change note —
  `… | predecessor <snapshot id resumed from> | what changed`
  (first/fresh steps record `predecessor none`). Without it the
  chain's lineage cannot be verified mechanically, only asserted.
  (Added 2026-12-01, cure lane cure-charart-20261201: a 3-step
  fixture chain was verified end-to-end — hashes recomputed,
  predecessor lineage checked — and both a tampered-hash entry
  and a broken-lineage entry were refused by name; evidence
  `~/workspace/skill-card-audit-20261201/buildout/CURE-CHARART.md`.)
- Every rejected attempt: kept on disk in a misses/archive dir,
  **cause-named** (`…_v6_attempt1_4groups-closedeyes.webp` style or
  with a cause note in the record). Rejected versions are never
  resumed from and never silently deleted — they are the evidence
  that a route was tried.
- Solved wording is preserved **as files** (full prompt texts in the
  work dir), not reconstructed from summaries. A round that had to
  rebuild its own winning prompt from record fragments lost time
  and nearly the wording; archive the exact text the day it works.
- Superseded passes are preserved byte-identical as rollbacks when a
  new pass installs over them.

## Verdicts and the reviewer's eyes

- **An agent's PASS is a claim, not a result.** The coordinator
  views the artifact personally — the assembled loop at deployment
  size, the contact sheet, the 2× crops — before relaying any pass
  to the user. Gate numbers accompany the view; they don't replace
  it. (The user's eye overturned relayed passes on motion,
  proportions, and hair color in a single evening; each time the
  measurement that would have caught it existed and hadn't been
  run, or had been aimed at the wrong reference.)
- Deliverables are **phone-readable**: attachments/sandbox links,
  pixel art as nearest-neighbor enlargements, comparisons at matched
  display height. Decisions are framed for one-word answers where
  the fork is real.
- **Disclosures travel with the artifact:** every surviving nit
  (a closed-eye figure, thin margins, a stance difference at a
  seam, an aspect inheritance) is stated in the delivery, with the
  overrule path named ("say the word and the next round's only job
  is X"). A pass with a hidden caveat is a miss that hasn't been
  caught yet.

## Refusals and gaps

- A service integrity refusal is **reported plainly** — what was
  asked, that the service declined, that per policy it was not
  retried in any form. No euphemism, no quiet re-roll with tweaked
  wording (that's prompt-gaming around a refusal).
- Undeliverable slots become **labeled gaps** in the manifest and
  the contact sheet (a GAP cell, not a filled one). Programs report
  totals with the gap named ("329/330, gap: angry_talk, service
  refusal, retry queued") — a clean-looking 330 that hides a
  substitution is a lie with good formatting.
- Refusals cluster and clear: identical wording refused in one round
  has delivered in a later one. The retry is a future round's first
  move, run verbatim from the archived prompt file.

## Coordination

- One editor per surface: when several agents work one program,
  each owns disjoint files (one staging record editor, one repo
  editor); parallel lanes report into the record, they don't
  co-write it.
- Takeover: when a worker dies mid-run (quota, session), verify on
  disk what it actually produced — artifacts routinely exist beyond
  its last report — then finish and deliver; never re-dispatch
  blind.
- Repo writes, commits, and pushes follow the user's standing
  authorization rules for that repo; staging work never implies
  landing permission.
