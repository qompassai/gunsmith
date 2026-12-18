---
name: local-memory-curation
description: "Curate the estate's durable memory: decide what earns long-term storage, promote validated findings from daily notes and inbox files into the curated record, propagate corrections so superseded claims stop being cited, and keep provenance on every promoted fact. Use when a work session produced decisions or findings worth keeping, when a correction lands, when daily notes are reviewed for promotion, or when a stored claim is challenged. Do NOT use to store secrets, transient status, or anything the user has asked to forget."
metadata:
  content_label: sfw
---

# Memory Curation

**Gated and installed 2026-10-21** (Pax personal gate; drafted
under the mcprush skills adoption, Owner-approved 2026-10-21).

## Purpose

Memory is the estate's continuity: what was decided, what was verified,
what the Owner ruled. This skill is the hygiene discipline for that store
— what earns a place in it, how findings get promoted from working notes
to the curated record, and how corrections propagate so an old claim
never quietly outlives its replacement. It codifies the estate's existing
practice; it invents no new store and moves no files on its own.

## When to use

- End of a work block that produced rulings, verified findings, or
  commitments.
- A correction arrives (the Owner corrects a record, a gate overturns a
  status, a source supersedes a claim).
- A periodic pass over daily notes / inbox entries to promote what has
  been validated.
- A stored claim is questioned and its provenance must be shown.

## What earns durable storage

Store a fact durably only when at least one holds:

- It is a **decision or ruling** by the Owner, with its date.
- It is a **verified finding** — checked against a primary source or on
  the machine — with the evidence named.
- It is a **commitment or deadline** someone is relying on.
- It is a **preference or convention** the Owner has stated as standing.

Do NOT store: transient run status, unverified worker reports (they are
ungated until checked firsthand), speculation, or anything whose only
source is another summary. A claim that later proves wrong is corrected
(see below), never silently deleted — the supersession is itself a fact
worth keeping.

## Hard exclusions

- **Secret values never enter memory.** Credential entry *names* may be
  recorded (e.g. which pass entry holds a token); values, never.
- Personal identifiers follow the estate's handling rules; a fact the
  user asks to forget is removed through the forget path, not curated.
- Repo-facing artifacts follow the name rule: the Owner is referred to
  by role in project artifacts; the personal name belongs only where the
  Owner's own profile material puts it.

## Procedure

1. **Search before writing.** Search the existing memory for the claim
   first. If it is already stored, update or supersede that entry; never
   create a parallel copy that can drift from the original.
2. **Land in the daily note first.** New findings enter through the dated
   daily note / inbox with their source attached (who said it, what
   evidence, what date). Nothing jumps straight into the curated record
   on first sight.
3. **Promote on validation.** A claim is promoted to the curated record
   when it has been verified (primary source, machine check, or the
   Owner's own confirmation) — or explicitly marked as the Owner's word,
   which is its own kind of verification. Promotion keeps the provenance:
   source, date first learned, and the evidence pointer travel with the
   claim.
4. **Propagate corrections.** When a claim is corrected: write the
   replacement, mark what it supersedes, and sweep the places the old
   claim propagated to (curated record, person/group pages, project
   notes) in the same pass. A correction that lands in one file while
   three others still cite the old claim is a failed curation.
5. **Show provenance on demand.** Any stored claim can be explained:
   where it came from, what it replaced, what replaced it. If provenance
   cannot be produced, the claim is demoted to unverified in place, not
   defended.

## Weekly two-pass review

The curation loop's periodic pass runs the estate's weekly two-pass
review shape (D-1065): a **drift pass** over the memory store
(conflicting claims, bloated entries, broken provenance pointers)
and a **friction pass** over the window's curation friction and
failures, grouped by cause before anything is proposed, capped at
**three proposals per cycle**. Zero proposals is a valid outcome
when the evidence isn't there. The full shape — pass definitions,
the proposal cap, the auto-apply boundary (pointer-class files only;
guardrails and permission boundaries are never auto-applied), and
the cycle record — is in
[references/TWO-PASS-REVIEW.md](references/TWO-PASS-REVIEW.md).

## Bounds and gates

- One topic per curation pass; a pass touches only the files its claims
  live in.
- Every promoted claim carries source + date. A pass that produces a
  claim without either fails its own gate and is redone.
- Destructive edits to the memory store (bulk rewrites, deletions beyond
  an explicit forget request) are out of scope for this skill, full stop.

## Stop rules

- Two sources conflict and neither is the Owner's word: store the
  conflict as the state, flag it, and stop — do not pick a winner.
- A claim's only provenance is a chain of summaries: demote it and say
  so in the pass report.
- The user corrects a record: accept the correction as the new state
  (the user's word about their own affairs outranks the store), record
  only what they confirm, and propagate per step 4.
