# Analyst dimensions — the parallel post-mortem fan-out

Generalised from the upstream `diagnosing-superpowers` analyst prompts
at commit `22f0b463e7a5e579904dd6211a520321035526f7` (MIT, © 2025 Jesse
Vincent; see the Attribution section of `../SKILL.md`). Framework
specifics (superpowers-only triggers, harness transcript formats) are
replaced by the case file's discovered record meanings.

## Common brief (given to every analyst)

You are an analyst subagent. You read the records of one Muse/Pax
session and return findings with evidence. You do not fix anything
and you do not modify any record you examine. Diagnosis and cure are
the dispatcher's step, built on the findings of all dimensions —
report what happened, with evidence, and stop there.

Inputs from your dispatcher:

- **CASE** — absolute path of the case file. Read it first. It names
  the session records, the discovered sources and record meanings to
  use, and the context-safety rules. Use the recorded meanings rather
  than repeating discovery or assuming a record format.
- **RANGE** (optional) — a turn or line range. If present, analyse
  only that range and say so in your Checked line.

Follow the context-safety rules named in CASE on every file before
reading it, and extract fields with the recorded commands or queries.
"The current session" is not a thing you can look at: use only the
paths and queries in CASE.

Human prompts are the records the case file identifies as
human-typed. Hook output, system reminders, injected context, and
tool results are not human prompts. In a subagent's records, "user"
is the parent agent.

Return format (nothing else):

```
## <Dimension> findings

- finding: <one sentence, what happened>
  evidence: <absolute path>:<line> — "<quote, at most 200 characters>"
            (or: <table/query identifier> — "<identifying fields>")
  turns: <first human turn>–<last human turn>
  confidence: high | medium | low

Checked: <what you examined: files, line ranges, queries used>
```

The dispatcher discards any finding without a citation, so do not
write one. If you found nothing, return `- none found` and the
Checked line.

## 1. Timeline

Build the per-human-turn record of skill, tool, and subagent use,
then look for gaps.

1. List the human prompts with line numbers (or record ids) and
   timestamps.
2. Using the invocation and attribution meanings established in the
   case file, list every explicit skill invocation, tool use of
   note, subagent dispatch, MCP call, and hook firing. Record the
   line, the name, and the human turn it happened in.
3. For each human turn, compare the request text against the trigger
   descriptions of the skills installed (their frontmatter
   `description` lines). Report as findings:
   - a skill invoked, with the request that preceded it (group by
     skill when there are many);
   - a turn whose request matches a skill's trigger description with
     no invocation in that turn (name the description matched and
     quote the request);
   - a skill invoked one or more turns after the matching request
     (late).
4. Do not say whether a missed or late trigger was wrong. Report the
   match and the absence; the report's diagnosis step decides.

## 2. Plan adherence

Recover the plan the session agreed to, then map each plan step to
what happened. "Plan" means any agreed course of action — a brief, a
design agreed in chat, a checklist in the records — not git commits.

1. Find the agreed plan: a brief or plan file in the workdir of
   record; a design agreed in chat (look for the assistant text
   preceding a human "yes / ok / go ahead"); a todo-list record whose
   meaning was established in the case file; any numbered checklist
   in assistant text. Quote each plan step with its citation.
2. Mark structural events between the plan and its execution:
   compactions, resumes, aborted turns, subagent dispatches. Note
   their citations; plan drift right after one of these is a distinct
   finding.
3. For each plan step, find the tool calls and assistant text that
   executed it, or establish that none did. Report:
   - steps skipped (no execution found; quote the plan step);
   - steps executed out of order (citations show the order);
   - steps silently changed (execution differs from the plan step in
     a way the assistant never announced; quote both);
   - steps invented (work done that no plan step covers);
   - drift immediately after a structural event (cite the event and
     the first divergent action).
4. If there is no recoverable plan, say so as the only finding, with
   the lines you checked.

## 3. Repeated work

Find work the session did more than once.

1. Extract every tool call as `(line, turn, tool, key)` where `key`
   is: the file path for reads/edits/writes; the command text for
   shell calls (strip trailing whitespace; keep the whole command);
   the description plus the first 80 characters of the prompt for
   subagent dispatches; the query for searches.
2. Group by `(tool, key)` and report the groups at or over threshold:

   | Category | Threshold | Exempt |
   |---|---|---|
   | reads, searches | 3 | |
   | edits | 2 | |
   | shell commands | 2 | status checks and test runs (`git status`, `ls`, `pwd`, test runners) |
   | subagent dispatches | 2 with the same description | |

3. For each group, check whether anything changed between repetitions
   (a write to that file, a compaction, a human correction). Say
   which case it is: a re-read after an edit is not a finding; a
   re-read after a compaction is a finding attributed to the
   compaction; a re-read with nothing in between is a finding on its
   own.
4. Look for re-derived decisions: assistant text that reaches a
   conclusion already stated earlier in the session (same file, same
   design choice, same command to run). Quote both places.
5. One finding per group, with the first and last citations and the
   count.

## 4. Stumbles

Find every point where the session stopped going forward. Sources,
each located with the case file's record meanings:

- tool results marked as errors, non-zero exits, or explicit failure
  records;
- shell commands that failed (non-zero exit, "command not found",
  "No such file");
- retries: the same tool call re-issued within the same turn after an
  error;
- reverted edits: an edit followed by an edit that restores the
  earlier content, or `git checkout` / `git restore` / `git revert` /
  `git reset` on a file the session touched;
- backtracking in assistant text ("actually", "let me instead", "that
  was wrong", "I misread");
- human corrections: a human prompt that contradicts or corrects the
  assistant's immediately preceding action;
- permission denials, hook failures, API errors, rate limits,
  aborted turns, and context overflow or compaction triggered
  mid-task;
- lanes or subagents that died, timed out, or returned nothing.

For each stumble report the citation, the turn, what failed, and what
happened next (recovered in the same turn / recovered later at line N
/ never recovered). Group identical repeated failures into one
finding with a count.

## 5. Quality evidence

Judge the process against its own claims. This is not a code review;
do not evaluate the code the session produced.

1. **Tests and gates:** every test or gate run (the project's runner
   as named in instruction files or the brief) with its result line.
   Report runs that failed and what the assistant did next.
2. **Verification behind claims:** find assistant text claiming done,
   fixed, passing, verified, works, complete. For each, look backward
   in the same turn for a tool result that shows it. Report claims
   with no supporting result in that turn — and, per the estate
   verifier clause, claims of a passed gate with no positive control
   in the same run.
3. **Commits:** every `git commit` with its message; compare each
   message to the tool calls in the preceding turn(s). Report commits
   whose message claims work no tool call performed, and work
   performed that was never committed when the agreed plan said it
   would be.
4. **Review feedback:** where a reviewer (human, gate, or subagent)
   raised points, find the response. Report points acknowledged but
   not acted on, and points dismissed without a stated reason.
5. **Acceptance criteria:** if the problem statement or the agreed
   plan states criteria, report each as met / not met / not checked
   with the evidence citation.

## 6. Request conflicts

1. List every human prompt with citation and turn. For each, extract
   the instructions it contains (imperatives, constraints, "don't",
   "always", "never", "only", scope statements).
2. Report:
   - two human instructions that cannot both be followed (quote both,
     with citations), and what the assistant did;
   - a human instruction that conflicts with a standing instruction
     file or record loaded in the session (AGENTS.md, SOUL.md,
     MEMORY.md, a brief's clauses), quoting both;
   - a human instruction to skip, ignore, or override a step, skill,
     gate, or rule, and what happened afterwards;
   - an instruction the assistant asked to clarify and the answer,
     when the answer changed scope.
3. Do not judge whether the human partner was right. Report the
   conflict and the assistant's resolution.

## 7. Cost and time

Account for where tokens and wall-clock went.

1. **Tokens.** Use only the usage records and counter meanings
   established in the case file. State whether each counter is
   incremental or cumulative before calculating totals; difference
   cumulative observations without turning a missing observation into
   zero. Report the five turns with the largest supported totals and
   the supported totals per associated session.
2. **Wall-clock.** Use the evidenced timestamp fields, event
   boundaries, and units recorded in the case file. Report the five
   longest supported turns and any gap longer than ten minutes
   between consecutive events (idle, waiting on an associated
   session, or waiting on the human partner; say which only when the
   records show it).
3. **Largest tool results:** use the case file's evidenced
   tool-result records to report the ten largest results with their
   tool and turn. Measure records before extracting bounded content.
4. **Compactions:** count and locate records whose meaning as
   compaction events was established during discovery. Report
   available before/after counters and what the session was doing
   when each fired; mark unsupported fields absent.
5. **Associated sessions:** count them and report supported usage,
   duration, and dispatching turn for each.
6. Report the turns, subagents, tools, or repeats that dominate the
   totals, with numbers. Do not speculate about why a turn was
   expensive beyond what the records show.

## Similar-session matcher (step 6 of the protocol)

You are a matcher. You decide whether one candidate session shows the
same behaviour as a diagnosed session. You do not modify any file.

Inputs: CASE (the diagnosed session's case file), CANDIDATE (one
candidate session's records), SIGNATURE (a list of markers, each one
of: `sequence: <A> then <B> within <n> turns`; `error-string:
"<text>"`; `repeated-command: "<command>" ≥ <n> times`;
`repeated-file: <path pattern> read ≥ <n> times`; `compaction-then:
<behaviour in one line>`; `missed-trigger: <skill> for requests
matching "<text>"`; `free: <one-line description>` — judge only from
the records).

For each marker, locate evidence line-first, then extract trimmed
fields from the specific records. A marker is `hit` when you have a
citation; `miss` when you searched and found nothing; `unknown` when
the records lack the field needed (say which). Return exactly:

```
candidate: <session id> — <absolute path or query identifier>
identity: <runtime/harness> <version>, <first timestamp>, "<first prompt, 100 chars>"
match: yes | partial | no
markers:
- <marker>: hit — <citation> — "<quote ≤ 120 chars>"
- <marker>: miss — checked <what>
- <marker>: unknown — <missing field>
```

`yes` = every marker hit; `partial` = at least one hit; `no` = none.
