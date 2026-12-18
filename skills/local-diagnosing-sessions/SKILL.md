---
name: local-diagnosing-sessions
description: >-
  Post-mortem a Muse/Pax session that went wrong — repeated work,
  ignored plans or briefs, stumbles and dead lanes, poor results, a
  skill that never fired, "it took too long", "why is it so
  expensive", "what was it doing" — for the current session or a past
  one identified by id, chat, or workdir. Pin a problem statement with
  the partner first, locate the session's records, dispatch parallel
  analyst subagents per dimension, and report with citations: every
  finding carries a record citation, every number comes from the
  records, never from memory. Ends — unlike its upstream — at a
  diagnosis and a recommended cure. Use whenever the Owner asks why a
  session, lane, or run went the way it did.
license: MIT
metadata:
  content_label: sfw
---

# Diagnosing Sessions

## Purpose

One job: turn "that session went wrong" into an evidence-backed
account of what happened, why, and what to change — a post-mortem, not
a vibe. The session's own records are the only evidence. Memory,
plausibility, and the agent's self-report are not.

This binds to the estate's existing discipline rather than replacing
any of it: investigate-and-reproduce first (the confirmed cause, not
the symptom, informs the cure), the verifier clause (countable things
counted mechanically against the records, never tallied from
recollection), and rule 13 (a correction lands in the record that
carried the original claim).

**Core principle:** every finding cites its record — a `path:line`
in a transcript or record file, or a named `muse_db` query result
(table, filter, and the row's identifying fields). No citation, no
finding. Every number comes from the records or from a command run
during the diagnosis, never from memory.

## Where the records live

Estate sessions leave records in more than one place; discovery
establishes which apply before any analysis starts.

- **`muse_db`** — the runtime's database-backed records: chats and
  messages, agent sessions and executions, subagent spawns,
  compactions, token usage, tool calls and their outputs. Read the
  `muse_db` skill's schema guide before composing queries; use
  bounded, read-only SELECTs. A citation to a query names the tables,
  the filter, and the row identifiers so the result can be re-run.
- **Workspace records** — the lane or goal workdir of record: briefs,
  gate records, STATUS / RECORD files, run logs, transcripts or
  exports the work itself wrote. These carry the plan the session was
  supposed to follow and the verdicts it claimed.
- **Session files on disk**, where a harness keeps them (transcripts,
  JSONL): read-only, and read under the context-safety rules in
  `references/case-and-report.md` — measure before reading, extract
  bounded fields from specific lines, never print a whole record
  (one record can exceed a megabyte).

Record meanings are established during discovery, not assumed: which
records are the human's own words (hook output, system reminders,
injected context, and tool results are not), how tool calls match
their results, whether a usage counter is incremental or cumulative,
and what a compaction record means. In a subagent's records, "user"
is the parent agent's dispatch, not the Owner.

## The protocol

1. **Problem intake first.** Ask one question at a time until you can
   write a statement naming the session(s) or lane(s), the turn or
   time range if known, what the partner expected, what happened, and
   the observable they care about (wall-clock, tokens/cost, repeated
   actions, one specific action, a missed gate). "It took too long"
   is a complaint, not a problem statement. Nothing below starts
   until the partner has answered — if they are away, write the
   questions and stop; a statement you reconstructed for them is not
   an answer. An already-scoped request (one specific event, what is
   running now, a named analysis) is itself the statement: answer it,
   then ask.
2. **Locate and build the case file.** Resolve each session to
   verified records: confirm a past session by quoting its first
   prompt and timestamp, list every candidate you rejected with the
   reason (or "none"), and enumerate associated sessions (subagents,
   lanes, retries of the same attempt). Recency alone is not
   confirmation. Write the case file — problem statement, sessions,
   environment, discovered record meanings and the exact queries or
   commands that extract them — following
   `references/case-and-report.md`. Analysts work from the case file,
   not from repeated discovery. Session records are never modified,
   moved, or deleted.
3. **Triage: read the problem region yourself, then fan out.** Read
   the records around the reported problem first. Then dispatch one
   analyst subagent per dimension in parallel, each given the case
   file path, the common analyst brief, and one dimension from
   `references/analyst-dimensions.md`: timeline (skills, tools,
   subagents invoked — and triggers that never fired), plan
   adherence, repeated work, stumbles, quality evidence, request
   conflicts, cost and time. All seven always run; split a dimension
   by turn range when the records are long. Pass absolute paths and
   session ids — a subagent's "current session" is its own. Discard
   any returned finding without a citation.
4. **Report.** Fill every section of the report template in
   `references/case-and-report.md`, in order: problem statement,
   verdict, environment, sessions examined, timeline, findings per
   dimension, coverage notes. Write it to the workdir of record (the
   diagnosed work's workdir, or a named post-mortem workdir when
   there is none), show it, and give the path. Check that each cited
   record actually proves the claim made from it — a citation's
   existence is not support.
5. **Diagnose and recommend the cure.** This is where the adaptation
   departs from its upstream, deliberately (see Attribution). The
   report does not stop at what happened: it names the confirmed
   cause — the mechanism the evidence establishes, reproduced or
   read directly against the records — and recommends the cure that
   cause informs. A cause the evidence cannot confirm is labelled a
   hypothesis, with the check that would confirm or kill it named.
   No fix is recommended from symptoms or plausibility alone.
   Diagnosis and recommendation are the end of this skill: applying
   the cure is separate work, under its own authorisation (a brief,
   a gate, D-1304 where a push is involved), never a side effect of
   the post-mortem.
6. **Similar sessions — only when asked.** Turn confirmed findings
   into a signature (an error string, a repeated command or file, a
   skill/tool sequence, a compaction-then-behaviour pattern), list
   candidates, and dispatch one matcher per candidate in parallel.
   Each marker resolves to hit (with citation), miss (with what was
   checked), or unknown (with the missing field named). Append the
   results to the report.
7. **Evidence bundle — only when asked, never unprompted.** If the
   partner wants the evidence to leave the estate (an upstream bug
   report, a shared post-mortem), build a scrubbed bundle per
   `references/scrubbing.md`: agree the redaction level first
   (skeleton / evidence / full), scrub with one agent, audit with a
   second, independent agent, and repeat both until the audit
   returns CLEAN. Show the scrub log and file list before any
   archive is made, and state plainly that scrubbing can miss
   things: the partner reviews every file before sharing. Filing or
   sending anything externally is an outward act under its own
   approval — the exact text is shown and approved first, and no
   bundle is attached or uploaded on the strength of this skill.

## Quick reference

Which region to read yourself in step 3, and which findings lead the
verdict:

| Complaint | Read first, lead with |
|---|---|
| "It took too long" | cost-and-time, stumbles |
| "Why did it do this extra work?" | repeated-work, plan-adherence |
| "Why is it so expensive?" | cost-and-time |
| "What is it doing?" (still running) | timeline; note in-progress in coverage |
| "It ignored the plan / brief" | plan-adherence, compaction records first |
| "Skill X never fired" | timeline |

## Hard rules

- **Citation or no finding.** The dispatcher discards uncited
  findings; an analyst that found nothing returns "none found" plus
  what it checked.
- **Numbers never from memory.** Token prices, durations, counts —
  computed from the records or dropped. A missing counter is
  reported as absent, never turned into a zero.
- **Read-only on the evidence.** The diagnosis never modifies the
  records it examines. Corrections the post-mortem establishes are
  written into the post-mortem report and, per rule 13, into the
  record that carried the original claim — as a dated correction,
  not a silent edit of history.
- **Human prompts only.** Hook output, system reminders, injected
  context, and tool results are not the partner's words, and are
  never quoted as if they were.
- **Content labels travel with the evidence.** Records from an
  NSFW-labelled lane keep their bloch label in the case file and the
  report; a bundle that would carry such material across the bloch
  wall is not built — the scrubbing discipline in
  `references/scrubbing.md` includes the label check, and a conflict
  stops the export, not the post-mortem.
- **Approval gates.** No archive before the partner has seen the
  scrub log and file list. No external filing, issue, or message
  before they approve the exact text. No bundle built unprompted.

## Red flags

| Thought | Reality |
|---|---|
| "The problem is obvious, skip intake" | The problem statement scopes everything. Ask. |
| "They're away, so I'll reconstruct the statement" | You cannot reconstruct what they wanted. Write the questions and stop. |
| "I'll sweep everything now and ask at the end" | An unscoped sweep spends their budget on the wrong question. Ask first. |
| "I remember roughly how long / how much it cost" | Numbers you did not compute from the records are invented. Cite or drop. |
| "The evidence is clear, so I'll just apply the fix" | The post-mortem ends at diagnosis + recommended cure. The cure is separately authorised work. |
| "They want a bug report, so I'll build the bundle now" | The bundle is their session data, packaged. Build it only when they ask for it. |
| "This citation is close enough" | Check what the cited record actually proves. Existence is not support. |

## Attribution

Adapted for this estate from `diagnosing-superpowers` in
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
`~/workspace/skill-library-audit-20261201/SUPERPOWERS.md` §2: the
upstream hard rule that the investigator must *never* diagnose the
cause or propose a change is **deleted** — it directly contradicts
the estate's curative doctrine (investigate-and-reproduce first; the
confirmed cause informs the fix; corrections are volunteered), so
this adaptation adds protocol step 5 and *ends* at diagnosis plus a
recommended cure, with unconfirmed causes labelled hypotheses. The
skill is generalised from superpowers-framework sessions to any
Muse/Pax session: session discovery runs over `muse_db` records
and workspace records as well as on-disk transcripts; the timeline
dimension covers skills, tools, subagents, and MCP use generally,
not superpowers skills specifically; the `~/.superpowers/` case home
and the superpowers GitHub-issue machinery (issue template,
repo-specific search and filing) are dropped — case and report live
in the estate workdir of record, and any external filing is a
separately approved outward act. The scrubbing discipline is kept
and extended with estate rules: no credentials or personal data in
any bundle leaving the estate, and bloch content labels checked
before export. Upstream supporting files were read in full at the
pin (eleven analyst prompts, four references, four templates); the
surviving material is carried, generalised, in `references/` —
analyst dimensions, case/report templates with context safety, and
the redaction policy with the scrub/audit loop.
