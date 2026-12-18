---
name: local-receiving-code-review
description: >-
  Receive code review feedback — a Pax gate verdict on lane work, reviewer
  comments on a pull request (upstream projects, NUR, F-Droid/fdroiddata),
  or the Owner's corrections — without implementing any of it blind.
  Verify each finding against the code or artefact before acting, clarify
  everything unclear up front, push back with evidence when a finding is
  wrong, and answer reviewers factually: what was checked, what changed,
  what was verified. Use whenever review feedback, a gate verdict, or
  reviewer comments land on work in this estate.
license: MIT
metadata:
  content_label: sfw
---

# Receiving Code Review

## Purpose

One job: make review reception a verification act, not a social one.
Feedback is a set of claims about the code. Each claim gets checked
against the artefact before it is acted on; what survives checking gets
implemented one item at a time; what the evidence contradicts gets
answered with the evidence.

This binds to the estate's existing discipline rather than replacing
any of it: investigate-and-reproduce first (a finding is reproduced or
read against the code before it informs a change), the verifier clause
(a fix is claimed only with the check that proves it), and rule 13 (a
correction lands in the record that carried the original claim).

## The protocol

1. **Read all of it before reacting.** Take in the complete feedback —
   every comment, every verdict line — before implementing or replying
   to any part of it. Items are often related; a partial read produces
   a partial fix.
2. **Restate and clarify everything unclear, up front.** For each item,
   either restate it in your own words precisely enough to act on, or
   mark it unclear. If any item is unclear, ask about all unclear items
   before implementing anything — including the items you do
   understand. Implementing the clear subset first is how the unclear
   subset gets built wrong.
3. **Verify each finding against the artefact.** For every suggestion,
   check it against this codebase, not against plausibility:
   - Does the claimed defect reproduce, or does the cited code actually
     read the way the finding says?
   - Would the suggested change break existing behaviour? Run the
     affected test or gate and see.
   - Why does the current code exist? Check history and surrounding
     constraints (platform, version, compatibility, an earlier ruling)
     before treating it as a mistake.
   - Does the reviewer have the full context? External reviewers often
     see a diff without the record behind it.
   A finding you cannot verify is stated as such — "I can't verify this
   without [X]" — with the options named (investigate, ask, proceed on
   the reviewer's word). Never proceed silently on an unverifiable
   finding.
4. **Run the YAGNI check on "implement it properly" suggestions.**
   Before building out a feature a reviewer calls under-implemented,
   search for actual usage with `rg`. If nothing calls it, say so and
   propose removal instead of elaboration. If it is used, implement it
   properly.
5. **Respond factually.** Replies to reviewers state what was checked,
   what changed, and what verified the change — nothing else. No
   performative agreement ("you're absolutely right", "great point"),
   no reflexive thanks-or-apology boilerplate, no "let me implement
   that now" before verification has happened. The estate's voice is
   plain and warm; a factual acknowledgment is fine, a performance of
   one is not.
6. **Implement one item at a time, in order, testing each.** Blocking
   issues first (breakage, security), then simple fixes, then complex
   ones. Each item lands with its own check run before the next starts,
   and the full affected gate runs at the end to catch regressions.

## Pushback

Push back when the evidence supports it: the suggestion breaks working
behaviour, the reviewer lacks context the record holds, the change is
technically wrong for this stack, it elaborates an unused feature, or
it conflicts with a standing decision.

- Push back with evidence, not rhetoric: the reproduction, the test
  output, the code as it actually reads, the ruling of record. A
  finding the evidence contradicts is answered with that evidence —
  not complied with, and not argued with in the abstract.
- Ask specific questions where the reviewer's intent is the missing
  piece; do not guess at it.
- If you pushed back and the recheck shows you were wrong, correct it
  factually and move on: what you checked, what it actually does, that
  you are fixing it. No long apology, no defending the pushback. And
  per rule 13, the correction goes into the same record that carried
  the original claim, struck through and dated where the record's form
  calls for it.

## Who the reviewer is changes the weight, not the protocol

- **The Owner.** Trusted, and his rulings govern. Still clarify scope
  when an instruction is ambiguous, and still verify a factual claim
  about the code before acting on it — a claim the evidence contradicts
  is surfaced with the evidence, in the same breath, not silently
  complied with.
- **A Pax gate verdict on lane work.** The gate is the verifier of
  record: its findings are answered in the lane record with the same
  checked / changed / verified form, and a gate's correction is written
  into the record that carried the original verdict.
- **External and upstream reviewers** (GitHub PRs, NUR, F-Droid). Be
  skeptical but check carefully: verify hardest here, because context
  asymmetry is highest here. Reply in the comment thread the feedback
  arrived in, not in a new top-level comment.

## Boundaries

- **Scope never expands.** A reviewer's suggestion is not an
  authorisation. Work outside the task's commissioned scope is flagged
  as a separate item, not folded into the fix.
- **A conflict with an Owner ruling stops the item.** If implementing
  a suggestion would contradict a standing ruling or boundary, stop
  and surface the conflict to the Owner; do not resolve it yourself.
- **Reception never authorises a push.** D-1304 stands untouched:
  acting on review feedback changes the working tree; landing it still
  needs the per-push confirmation naming the exact scope.

## Common failure modes

| Failure | Correction |
|---|---|
| Performative agreement | State the requirement, or just act |
| Blind implementation | Verify against the artefact first |
| Implementing the clear items, asking about the rest later | Clarify all unclear items before any implementation |
| Batching fixes without testing between them | One item at a time, check each |
| Assuming the reviewer is right | Check whether the change breaks things |
| Avoiding pushback to keep things smooth | Evidence outranks comfort |
| Proceeding on an unverifiable finding | State the limit, name the options |
| Gratitude boilerplate in place of a report | Checked / changed / verified, in those words' substance |

## Attribution

Adapted for this estate from `receiving-code-review` in
[obra/superpowers](https://github.com/obra/superpowers) at commit
`22f0b463e7a5e579904dd6211a520321035526f7` (read 2026-12-01), under the
MIT License:

```
MIT License

Copyright (c) 2025 Jesse Vincent

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Substance changed from upstream, per the determination in
`~/workspace/skill-library-audit-20261201/SUPERPOWERS.md` §6: the
absolute ban on any thanks is softened to the estate's anti-performative
stance; the YAGNI search uses `rg` per the ripgrep standard; and estate
clauses are added — verification binds to the gate/verifier discipline
and investigate-and-reproduce, corrections follow rule 13, reviewer
suggestions never expand authorisation scope, conflicts with an Owner
ruling stop and surface, and D-1304 push discipline is untouched.
