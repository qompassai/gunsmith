# Attempt Log — the ladder's evidence record

One log per pinned task, shipped with the task's report. Copy the
skeleton, fill one row per attempt in climb order, and close with the
outcome block. Verdicts cite the route's written failure definition —
the definition is recorded in the log header so a reader can check each
verdict against it without hunting for the brief.

## Skeleton

```markdown
## Route ladder log — <task name>

- Pin: model `<exact model id>` · params `<effort / temperature /
  bounds the task depends on>` · role `<reviewer|coder|planner|…>`
- Pin source: <brief id / config path / contract id>
- Ladder declared: <timestamp, before first attempt>

### Failure definitions (written before attempting)

1. Route <name>: fails on <transport/spawn error; HTTP …; timeout
   > Ns; empty/undecodable output; echoed model ≠ pin; params not
   expressible: …; first-turn error: …>
2. Route <name>: fails on <…>

### Attempts

| # | Route | Pin requested | What actually answered | Verdict |
|---|-------|---------------|------------------------|---------|
| 1 | <route> | `<model id>` + `<params>` | echoed model `<id from response>` / error `<verbatim error class>` | FAILED — <definition clause> / SERVED |
| 2 | <route> | … | … | … |

### Outcome

PIN SERVED by route <n> — echoed model id "`<id>`", parameters held:
<what the response shows>. — or —
PIN UNSERVED — all <n> routes failed per their definitions above.
No substitution made. Decision returned to <pin issuer>.
```

## Filling rules

1. **What actually answered** is the echoed model id from the response
   metadata, or the verbatim error — never the model the route was
   *supposed* to serve. "Route default" is not an id; if the response
   carries no model id, write `no id echoed` and judge the route
   against its definition (for evidence-bearing pins, that is a
   failure).
2. **Verdicts name the clause.** "FAILED — wrong model echoed
   (`hf-granite-4.2-3b` for pin `hf-granite-4.2-8b-tools`)" can be
   audited; "FAILED — didn't work" cannot.
3. **Mid-run deaths are attempts too.** A route that served half a run
   and died gets a row: what it produced, where it stopped, and the
   archive location of its partial output.
4. **Restarts are visible.** If a failure definition is corrected
   mid-task, the log closes, a new log opens with the corrected
   definitions, and the outcome cites both.
5. **The log is append-only during the climb.** Rows are never edited
   after the next attempt starts; corrections go in a new row.
