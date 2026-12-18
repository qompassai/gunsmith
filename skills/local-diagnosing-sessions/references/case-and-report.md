# Case file, report template, and context safety

Generalised from the upstream `diagnosing-superpowers` templates
(`case.md`, `report.md`) and `references/` (`session-discovery.md`,
`context-safety.md`) at commit
`22f0b463e7a5e579904dd6211a520321035526f7` (MIT, © 2025 Jesse Vincent;
see the Attribution section of `../SKILL.md`). The upstream
`~/.superpowers/` case home becomes the estate workdir of record, and
record discovery runs over `muse_db` and workspace records as well
as on-disk session files.

## Session discovery

Resolve the session the partner named using the tools and information
available in this environment. Your knowledge can suggest where to
look; verify the result against the actual records.

- Sources, in the order the environment supports: `muse_db` (chats,
  agent sessions and executions, subagent spawns, compactions, token
  usage, tool calls — read the `muse_db` schema guide first and use
  bounded read-only SELECTs); the workspace workdir of record (briefs,
  gate and run records, transcripts the work wrote); on-disk session
  files where a harness keeps them. A supplied usable path or id does
  not need another search.
- Confirm identity using the available session id, working directory,
  timestamps, and matching conversation content. Recency alone is not
  confirmation. Distinguish the requested session from its children
  (subagents, lanes) and unrelated candidates. Ask for a missing
  identifying fact when the available evidence cannot distinguish
  them.
- For each source, record its full identifier: an absolute path with
  home-directory shorthand and variables expanded, or the exact
  `muse_db` tables and filter used. Use that same identifier in the
  case file, in analyst briefs, and in citations.
- Establish the record meanings the investigation needs, from observed
  records or documentation: human messages vs injected messages vs
  parent dispatches; assistant messages; how tool calls match their
  results; usage-counter semantics (incremental or cumulative, units)
  before calculating any total; timing fields and event boundaries;
  compaction records. Do not infer a format from another harness or
  source, and never turn a missing field into a zero.
- Record the exact sources, field meanings, supporting record
  locations, associated sessions, rejected plausible candidates, and
  unresolved information in the case file. Later readers use that
  record rather than repeating discovery. If history is missing,
  inaccessible, or ambiguous, state the specific limitation and ask
  for the missing path, export, or identifying detail.

## Context safety for session records

One transcript record can exceed a megabyte or embed a whole history.
Printing one whole record can overflow the context of the session
doing the diagnosis. Every reader — controller or analyst — follows
these rules for every file, every time. The same discipline applies
to `muse_db` queries: bound them (row limits, selected columns,
time/id filters) and never pull whole tool-output bodies to count or
locate something.

1. **Measure before reading.**

   ```bash
   wc -lc "$F"
   awk '{ if (length($0) > 100000) print NR, length($0) }' "$F"   # long lines
   ```

2. **Never `cat` or `grep` for content.** Get line numbers and counts
   first (`grep -n … | cut -d: -f1`, `jq -r '.type' | sort | uniq -c`),
   then small fields from specific lines (`sed -n Np | jq -c '{…}'`
   or `| cut -c1-500`). Use the field-extraction commands established
   during discovery for the source in front of you.
3. **Narrow anything over 500 characters.** If a command returns more
   than 500 characters for one record, tighten the field or the
   slice.
4. **Read-only.** Never modify, move, or delete a session file.

## Case file template

Written at protocol step 2, in the workdir of record (or a named
post-mortem workdir). Analysts work from this file.

```markdown
# Case: <session-id>

Workdir: <absolute path of the post-mortem workdir>
Created: <ISO timestamp>
Bloch: origin_lane <lane> · content_label <sfw|nsfw>

## Problem statement (agreed with the partner)

<One paragraph. Names the session(s), the turn range if known, what
was expected, what happened, and the observable that matters:
wall-clock, tokens, repeated actions, a specific unexpected action.>

Goal is an external bug report: yes | no

## Sessions

| Role | Session id | Source (absolute path or muse_db tables+filter) | Lines/rows | Bytes | Longest line (bytes) | First prompt (first 120 chars) | First timestamp |
|---|---|---|---|---|---|---|---|
| main | | | | | | | |
| subagent/lane | | | | | | | |

Rejected candidates: <id — source — why rejected>, or "none".

Session still running at read time: yes | no (mtime <ISO>, lines <N>)

## Environment

- OS: <name and version>
- Runtime / harness: <name> <version>
- Models seen: <model id — where (main / subagent id)>
- Skill files read or invoked during the session:

| Skill / source path | sha1 or unavailable | Provenance | Supporting location |
|---|---|---|---|

Label environment and skill observations as historical evidence,
unverified snapshot, current observation, or unknown. Check supplied
provenance notes, archives, and captured skill bodies before
declaring historical information unavailable. Missing original paths
do not erase retained copies. Current versions/mtimes do not
establish historical versions; one captured skill body does not
authenticate an entire installation.

- Other tools / extensions / MCP servers configured: <list, or "none found">
- Instruction files present (paths only): <list>

## Context-safety rules for every reader of these records

- Follow the context-safety section of this reference before reading
  any record listed here.
- In a subagent's records, "user" is the parent agent.

## Discovered sources and record meanings

- Sources consulted: <absolute path, tool, or documentation source>
- Extraction commands or queries: <bounded commands or queries used for each source>
- Target identity evidence: <session id, working directory, timestamps, matching content, and supporting record locations>
- Associated sessions: <session id, relationship, and supporting record locations, or "none found">
- Human messages: <record shape and evidence for its meaning>
- Injected messages and parent dispatches: <record shape and evidence for its meaning>
- Assistant messages: <record shape and evidence for its meaning>
- Tool calls and results: <record shapes, how they match, and evidence for those meanings>
- Usage counters: <fields, incremental or cumulative semantics, units, and evidence, or "unavailable">
- Timing: <fields, units, event boundaries, and evidence, or "unavailable">
- Other relevant records: <models, versions, compactions, or other meanings and evidence>
- Unresolved information: <missing, inaccessible, ambiguous, or absent information, or "none">
```

## Report template

Written at protocol step 4, in the same workdir; step 5 (diagnosis
and cure) fills §7–8, which have no upstream counterpart — upstream's
report stopped at involvement, by design; this estate's does not.

```markdown
# Session diagnosis: <session-id>

Report path: <absolute path>
Written: <ISO timestamp>

## 1. Problem statement (REQUIRED)

<Copied from the case file.>

## 2. Verdict (REQUIRED)

<What the evidence shows happened around the reported problem. Prose,
with a citation after every claim. State confidence: high / medium /
low, and what would raise it.>

## 3. Environment (REQUIRED)

- OS:
- Runtime / harness and version:
- Models seen:
- Skill files read or invoked (sha1 table from the case file):
- Other tools, extensions, MCP servers:
- Instruction files present (paths only):

Label every environment field and skill observation as historical
evidence, unverified snapshot, current observation, or unknown, and
record its supporting evidence location.

## 4. Sessions examined (REQUIRED)

| Role | Session id | Source | Lines/rows | Bytes |
|---|---|---|---|---|

Rejected candidates: <id — source — why>, or "none".

## 5. Timeline (REQUIRED)

One row per human-typed prompt. Events column lists skills invoked,
subagents dispatched, compactions, errors, resumes, aborts.

| Turn | Line/id | Time | Request (one line) | Events |
|---|---|---|---|---|

## 6. Findings (REQUIRED, one subsection per dimension)

Each finding:
- finding: <one sentence>
  evidence: <citation> — "<short quote>"
  turns: <first>–<last>
  confidence: high | medium | low

A dimension with nothing to report says
`none found — checked: <what was checked>`.

### 6.1 Timeline
### 6.2 Plan adherence
### 6.3 Repeated work
### 6.4 Stumbles
### 6.5 Quality evidence
### 6.6 Request conflicts
### 6.7 Cost and time
### 6.8 Other tools and skills used

## 7. Diagnosis (REQUIRED — estate addition)

<The confirmed cause: the mechanism the evidence in §6 establishes,
and how it was confirmed (reproduced, or read directly against the
records, with citations). Anything not confirmed is listed separately
as a hypothesis, with the check that would confirm or kill it.>

## 8. Recommended cure (REQUIRED — estate addition)

<The change the confirmed cause informs: what, where, and the gate or
check that would prove it. States explicitly that applying it is
separately authorised work, not part of this post-mortem. Where a
claim corrected here was carried in an earlier record, name that
record — the correction is written into it, struck through and dated
per rule 13, in the same act that banks this report.>

## 9. Coverage notes (REQUIRED)

- Not read: <ranges, files, and why>
- Record sources or features unavailable: <list or none>
- Session was in progress at read time: yes/no
- For the partner to double-check: <list or none>

## 10. Similar sessions (only when requested)

| Session id | Source | Date | Runtime | Matched | Did not match |
|---|---|---|---|---|---|
```
