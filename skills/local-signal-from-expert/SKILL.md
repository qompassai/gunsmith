---
name: local-signal-from-expert
description: "Diff the user's own corpus on a topic against a named expert's public work on the same topic: exact verbatim expert quotes with source links, the user's corresponding practice quoted from their own files, and at least one concrete named gap presented as an adopt, adapt, or reject decision item. Use when the user asks to compare their thinking, decisions, code, writing, or gate reports against an expert's published position, or says 'signal from expert', 'diff me against', or 'what would X say about my approach'. A run that finds no gap is a failed run, never a compliment."
metadata:
  content_label: sfw
---

# Signal from Expert

## Purpose

One job: measure the distance between what the user actually does on a
topic and what a named expert's public work says about the same topic —
with receipts on both sides.

The user's side comes from their own corpus: decisions, code, writing,
gate reports. The expert's side comes from primary public work: essays,
papers, talks, interviews, books. The output is a diff, not a book
report. Every expert claim is a verbatim quote with a source link; every
user-side claim is a verbatim quote with a file citation; every gap the
diff exposes becomes a decision item for the user — adopt, adapt, or
reject with a reason. Nothing is ever applied automatically.

Origin: adapted 2026-11-10 under Owner ruling D-1158 (adaptation 6 of 7)
from davidondrej's `signal-from-expert`. The process is his; the
research leg is not. His version routes all searching and scraping
through DeepAPI, a paid vendor router with a standing API key. The
estate version uses only estate research routes and says so in Rule 1.

## Inputs

Three inputs are required; ask for all missing ones in a single
plain-text question before doing any work:

1. **User corpus** — the files or folders holding the user's own work on
   the topic (decision logs, code, essays, gate reports, notes).
2. **Expert** — one named person whose public work is the comparison
   side. See `references/choosing-an-expert.md` before accepting the
   pick: the expert's work must be checkable against primary sources.
3. **Topic** — the specific question or practice area being diffed. A
   topic broad enough to match everything matches nothing; narrow it
   with the user if needed.

URLs for specific expert pieces are optional and always welcome — a
user-supplied URL outranks a search result.

## Workflow

1. **Read the user corpus in full.** Every named file, end to end. Do
   not skim, and do not read other files for context — the corpus the
   user named is the user's side of the diff. Note the exact lines you
   may later quote; paraphrase of the user's position is forbidden at
   every later step.
2. **Gather the expert's pieces through estate routes only** (Rule 1).
   Search with browser search and read with browser open; use the
   user's connected sources (for example the arXiv, OpenAlex, and
   Semantic Scholar connectors for scholarly experts) and any local
   corpora already in the workspace. Prefer primary pieces — the
   expert's own essays, papers, talks, interviews — over summaries of
   them. Aim for 5–8 relevant pieces; fewer than 3 usable primary
   sources means stop and say so (see Failures).
3. **Approval gate before saving anything.** Show the chosen pieces as
   titles plus URLs, one per line, and wait for the user's go. No
   fetching-to-disk, no corpus writes, before that approval.
4. **Save the pieces verbatim.** One file per piece under
   `~/workspace/signal-from-expert/<expert-slug>/`, named
   `NN-<slug>.md` in reading order, each starting with a header: title,
   source URL, author, retrieval date, and the route used. The body is
   the piece's text, unedited — layout junk (nav, ads, footers) may be
   stripped, prose may never be altered, trimmed, or summarized.
   Verbatim text is what makes later quotes checkable.
5. **Read every saved source in full** before writing a word of
   analysis. Work from line numbers so every quote can carry a
   location: `NN-<slug>.md:START-END` plus the public URL.
6. **Write the diff** using the template in
   `references/output-template.md`. Structure: one item per claim;
   each item carries the expert's exact quote, the user's
   corresponding words quoted from their corpus, and the connection in
   1–2 lines. At least one item must be a **Gap:** item (Rule 3). End
   with a decision list: every gap as adopt / adapt / reject-with-
   reason, for the user to rule on — never pre-decided, never applied.
7. **Save and show.** Save the analysis as
   `signal-<expert-slug>.md` in the user corpus's folder (a single
   file's parent folder). Show the full analysis in chat. Do not
   commit anything.

## Output Contract

- Every expert statement is a **verbatim quote** (1–4 sentences) with
  its source URL and saved-file line range. Paraphrase presented as a
  quote, or a quote without a location, fails the run.
- Every user-side statement is a **verbatim quote** from the named
  corpus with a file citation. The user's reasoning is never
  paraphrased, tidied, or strengthened.
- **At least one concrete named gap is required output.** A run that
  finds no gap is reported as a failed run (Rule 3).
- Every gap ends as a decision item — adopt / adapt / reject with
  reason — addressed to the user. The skill proposes; the user rules;
  nothing changes in the user's work as a side effect of the run.
- Provenance per D-713: every number or factual claim in the analysis
  cites the artifact it came from. A claim that cannot be cited is
  dropped, not softened.

## Operating Rules

1. **Estate research routes only.** Browser search/open, the user's
   connected sources, and local corpora — nothing else. No paid
   research or scraping API (DeepAPI or any successor), no vendor
   router, no standing API key for this skill, and nothing in this
   workflow installs, schedules, or runs a background self-updater of
   any kind. If a source cannot be reached through an estate route,
   name it and ask the user for the URL; never route around the rule.
2. **Quotes are verbatim or absent.** If the exact words cannot be
   recovered from a saved source, the claim does not appear. Short
   quotes in the analysis, full passages reachable through the line
   citations.
3. **The gap is the product.** A Gap item shows where the expert's work
   challenges the user's thinking or names something the user's corpus
   does not contain at all. If a full, honest diff surfaces no gap,
   report the run as failed and say why — a corpus too thin to diff, a
   topic too broad, an expert too close to the user's own sources. A
   compliment is not a deliverable.
4. **One claim per item, plain English, no hedging.** Where the expert
   disagrees with themselves across pieces, say so and cite both.
5. **Private matters stay out.** User-corpus material unrelated to the
   topic is excluded even when it sits in a named file.

## Failures

- **Truncated source:** re-fetch with a wider read; if the full text
  cannot be obtained, drop the piece and say which one and why.
- **Poor search results:** ask the user for URLs instead of guessing.
  Never fill the source list with weak or secondary pieces to reach a
  count.
- **Fewer than 3 primary sources:** say so and stop. The diff would be
  one essay against a corpus — that is a reading note, not a signal.
- **Uncheckable expert:** if the named expert's positions exist only
  as clips, posts, or other people's summaries, apply
  `references/choosing-an-expert.md` — name the problem and ask for a
  different expert or for primary material.

## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
