---
name: local-model-route-ladder
description: "Reach a pinned model and effort exactly, or report the pin unserved: an ordered route ladder with a written failure definition per route, proof from the model id echoed in the actual response, and no silent downgrade. Use when a task pins a specific model plus parameters (a reviewer that must be one named model, a coder contract pinned to a named local model, a phlow role, a school shard model), when a pinned lane dies or errors, or when a report must prove which model actually served. Do NOT use for unpinned work where any competent model serves."
metadata:
  content_label: sfw
---

# Model Route Ladder

## Purpose

One job: when a task pins a specific model and parameter set, either that
exact pin serves the task — proven from the response itself — or the task
reports PIN UNSERVED and stops. Never a quiet substitution.

A pin is a contract, not a preference. Pins exist because the result's
meaning depends on which model produced it: a reviewer's verdict is
evidence about *that* reviewer, a coder contract's gate numbers are
evidence about *that* coder, a benchmark run is evidence about *that*
model. A different model answering is not a degraded success; it is a
different experiment wearing the first one's name.

Origin: the pattern was mined from davidondrej's `kimi-review` (evaluated
2026-11-10, D-1158 adaptation 7), which pins one model at one effort and
falls back across five routes rather than ever changing the model. The
estate generalizes it here: any pin, any route family. The proof step
exists because of an estate failure class — the theodolite bridge law
(2026-11-09): a pin in a config file (`expect_version = "1"` against a
five-line version string) can be wired and broken at once, and is
indistinguishable from no wiring until a session is actually probed.
Config is a claim. Only a response is proof.

> The same shape governs serving comparisons: a UUID in an env var is a config claim; residency + throughput are the response — see `local-serve-preflight` for the baseline-validity rule.

## The pin

Write the pin down before the first attempt. A pin has four parts:

1. **Model id** — the exact identifier the serving stack echoes back
   (e.g. `hf-devstral-24b-tools`), not a family name or a marketing name.
2. **Parameter set** — effort/reasoning level, temperature, context or
   token bounds: every parameter the task's meaning depends on.
3. **Role** — what the model is serving as (reviewer, coder, planner,
   tagger), so the report can state what the evidence is evidence *of*.
4. **Source** — where the pin came from: the brief, a role config
   (`~/.config/phlow/roles-wired.toml`), a school contract. A pin with
   no source is a preference; treat it as unpinned and say so.

## Workflow

1. **Declare the ladder before climbing it.** List the routes in order,
   in the task's working record, before the first call. Route order is a
   deliberate choice — privacy, cost, latency, locality — and is stated
   in one line per route. Routes are discovered from
   `references/ESTATE-ROUTES.md`; a route not in the reference is added
   to the reference when first used, not improvised silently.
2. **Write each route's failure definition before trying it.** Per
   route, in advance: what counts as "this route failed." The definition
   covers at least: transport/spawn error, HTTP or API error, timeout
   (a named bound, not "too long"), empty or undecodable output, wrong
   model echoed, pinned parameters not expressible or not honoured, and
   first-turn error. A route that cannot express the pinned parameters
   fails by definition *before* any call is made.
3. **Climb in order.** Try route 1. On success, stop. On failure —
   judged only against the written definition, never by vibes — archive
   the attempt (inputs, error, partial output) and advance to the next
   route with the same task and the same pin. If a route dies mid-run,
   the partial work is archived, not stitched into the next route's run.
4. **Prove the pin on the serving route.** Extract the model id from the
   actual response metadata (see `references/ESTATE-ROUTES.md` for where
   each route family echoes it) and the parameters the response shows
   were applied. A route whose response echoes a different model, or
   cannot show the pinned parameters held, is a FAILED route — record
   it and advance. Server model lists, config files, and launch flags
   are not proof.
5. **Log every attempt.** Use the template in
   `references/ATTEMPT-LOG.md`. One row per attempt: route, pin
   requested, what actually answered, verdict against the written
   failure definition. The log is part of the task's deliverable, not
   scratch.
6. **Report the outcome in the pin's terms.** Success: name the route
   that served and quote the echoed model id as the proof. Exhaustion:
   report **PIN UNSERVED**, list every route's failure from the log, and
   stop. Substituting a different model or effort is a new decision —
   it belongs to whoever issued the pin, never to the ladder.

## Output Contract

- Every pinned task ends in exactly one of two states: **PIN SERVED**
  (route named, echoed model id quoted, parameters shown held) or
  **PIN UNSERVED** (all routes attempted or ruled out by their written
  definitions, each failure logged).
- The attempt log ships with the task's report.
- No deliverable ever names a model as its author/reviewer/coder unless
  the echoed id in the log matches the pin.

## Operating Rules

1. **Never silently downgrade.** A different model, a lower effort, a
   smaller context, a dropped tool mode — each is a different pin. If it
   answers anyway, its output is not the pinned task's output.
2. **Failure definitions are written before attempts, and are not edited
   mid-climb** to make a route pass. If a definition turns out wrong,
   stop the climb, correct the definition in the open, and restart the
   ladder — the log shows the restart.
3. **The takeover policy does not override a pin.** When a worker or lane
   dies, takeover re-runs the ladder for the same pin; it does not swap
   in whatever model is awake. A takeover that changes the model is a
   substitution and needs the pin issuer's ruling.
4. **Pin sparingly.** Most tasks are unpinned and any competent lane
   serves them. Pinning is for evidence-bearing work — verdicts, gates,
   benchmarks, contracts — where the model's identity is part of the
   result's meaning. An unnecessary pin buys fragility for nothing.
5. **Route health is perishable.** A route that served yesterday can be
   broken today (catalogue staleness, a moved binary, a locked agent).
   The ladder proves the pin on every run; last run's proof is history,
   not evidence.
6. **Rose-only serving.** Rose is the estate's serving route of record:
   a pin for local serving is served through rose. Do not stand up an
   alternate local server as a serving route for estate work, and do
   not treat a cloud harness (route family 4) as a serving substitute
   for a local pin — harnesses are worker lanes, not the serving
   surface. (Named exception already in the reference: the Granite
   school server, for school pins.)
7. **Haru-4B is eval-only.** Haru-4B was adopted as eval only —
   machinery passed, coherence failed — and is **not** to be
   integrated into phlow now (Owner ruling, 2026-11-29 walk). No
   ladder climb may treat Haru-4B as a serving pin for phlow work;
   a brief that pins it for serving is a brief to send back, not a
   route to find.
