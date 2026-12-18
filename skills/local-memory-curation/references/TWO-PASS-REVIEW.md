# Weekly two-pass review — shape of record for the self-improvement loops

**Provenance.** Adopted under D-1065 (Owner, 2026-11-06), adapting
§8.2 of the estate's Harness2 review
(`~/workspace/harness2-review-20261106/REVIEW.md`). The source is one
practitioner's production loop, reported in a video and transcribed
by the estate whisper lane — testimony, not measurement. His
"654 signals → at most three proposals" figure is his own
unverified report: take the shape, not the number.

**Applies to.** Pax's self-improvement loops: the skill-review loop
and the memory-curation loop. Each loop runs this shape on its own
records, weekly. Inputs are what the loop accumulated since its last
cycle — friction entries, failures, findings — not a fresh trawl of
the estate.

## Pass 1 — Drift

A backstop scan for decay in the standing material itself:

- **Conflicting rules** — two standing instructions (in skills,
  memory, or standing files) that cannot both be followed as
  written. Cite both texts.
- **Bloated skills / entries** — material that has grown past its
  trigger's need: length, duplicated content, sections nothing
  routes to anymore.
- **Broken pointers** — references to files, decisions, tools, or
  people that moved, were renamed, or no longer exist.

Output: a findings list. Every finding names the artifacts involved;
a finding that cannot point at both ends of the conflict or the
pointer is not a finding.

## Pass 2 — Friction

Inputs: the friction log (entries filed under the D-1064 end-of-job
trigger — anything that cost time, forced a guess, or forced a
workaround), failed jobs and runs in the window, and non-blocking
review findings.

**Group by cause before proposing.** Twelve signals with one cause
are one proposal candidate, not twelve. A signal that groups with
nothing is recorded as ungrouped, not inflated into a proposal.

## Proposals — capped at three per cycle

Each cycle produces **at most three proposals**. A proposal carries:
the cause group, its evidence (signal count + pointers to the
records), the specific change proposed, and the expected effect.

- If the evidence isn't there to back a change up, the cycle does
  nothing on that cause. **Zero proposals is a valid cycle outcome**
  — the same discipline as the paper reflector's NO_ENTRY. A review
  pass that must produce a lesson will eventually invent one.
- Proposals beyond the cap are not queued silently; the cap is the
  forcing function. If a fourth cause looks real, it is named in the
  cycle record as deferred-by-cap, with its evidence, for the next
  cycle or the Owner's call.

## Application boundary

The auto-apply tier is defined by **file type, not by the reviewing
agent's confidence** (§8.3 of the review):

- A cycle may auto-apply only clear-cut fixes to pointer-class
  files: broken-pointer repairs, reference updates after a rename,
  typo-level corrections in the loop's own records.
- Anything bigger — and **any** change to guardrails, permission
  boundaries, or safety policy, without exception — becomes a
  proposal for the Owner/Pax gate and is never auto-applied.

## Review of the cycle's own changes

Every change a cycle lands is reviewed by a different agent than the
one that wrote it (the source loop's standing rule). For Pax's loops
this is satisfied by the morning gate or a next-session check; the
cycle record states how it was satisfied for that cycle.

## Cycle record

Filed where the loop files its records:

1. Passes run (drift findings count, friction signals by cause
   group).
2. Proposals (≤3), each with evidence and disposition.
3. Auto-applied fixes, listed by file.
4. NO_ENTRY lines for any pass that found nothing it could back
   with evidence.
