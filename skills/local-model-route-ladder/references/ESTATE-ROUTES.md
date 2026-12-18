# Estate Routes — where a pinned model can be reached, and how each route proves it

Route families for the model route ladder. Facts verified 2026-11-10
(adaptation D-1158): endpoint probes live, `roles-wired.toml` read
verbatim on primo. Re-verify before relying on any entry — route health
is perishable (SKILL.md rule 5).

**Refresh note, 2026-12-01 (U-INFRA lane):** this reference was edited
on 2026-12-01 to add two rules of record that postdate the 2026-11-10
verification — the rose-only serving rule and the Haru-4B eval-only
fence (SKILL.md rules 6–7). The endpoint, model-id, and role facts
below were **not** re-verified on 2026-12-01; they still carry their
2026-11-10 verification date and are history, not current evidence,
until the next live probe.

For every family: the routes it offers, where the response echoes the
serving model's id (the only acceptable proof), and the failure modes
its written definition must cover.

## 1. Rose local stack — direct HTTP (primo, 127.0.0.1:11434)

Rose serves the local model store on primo. This is the estate's
local-first route family (D-1145): try it before any cloud route for a
pin a local model can serve.

- **Route shape:** `POST /api/chat` (or `/api/generate`) to
  `http://127.0.0.1:11434`, body naming the pinned model id.
- **Proof:** the response JSON's `model` field echoes the serving
  model. `GET /api/tags` lists what the store *claims* to hold — a
  claim, not proof; only a completion's echoed id proves the pin.
- **Failure definition must cover:** connection refused (server down —
  check `rose-serve.service` on primo), model-not-found error (pin not
  in the store), timeout against the named bound, HTTP 500 (known
  estate failure class: malformed chat history can 500 the route —
  the D-1150 truncation defect; a 500 is a route failure, not a model
  verdict), echoed `model` ≠ pin.
- **Parameter pinning:** temperature/options ride in the request body;
  a pin depending on them records what was sent, since the response
  does not echo them back.

## 2. The Granite school server (primo, 127.0.0.1:11435)

The school's llama-server: one weights copy, many slots, model
`hf-granite-4.2-3b` at the time of writing. Reached when a pin names
the school model or when school shards are the task.

- **Route shape:** OpenAI-compatible `POST /v1/chat/completions`;
  health at `GET /health` (`{"status":"ok"}`).
- **Proof:** the completion response's `model` field.
- **Failure definition must cover:** health endpoint not ok, queue/
  slot exhaustion (all slots busy past the named bound), truncation at
  the slot's output cap (a shard whose answer is cut mid-JSON has
  failed its route — the audio-tags gen-1 lesson), echoed model ≠ pin.
- **Trap:** the school llama-server binary silently runs on CPU unless
  `GGML_BACKEND_PATH` + `LD_LIBRARY_PATH` point at rose's `cuda_v13`
  backend dir when relaunched. A relaunch that skips the env fix is a
  different (40× slower) route; the attempt log must say which.

## 3. Phlow roles — pins by role name (primo)

Phlow's planner/coder/reviewer are pins declared in
`~/.config/phlow/roles-wired.toml`, served through rose (route family
1 underneath). Verified content, 2026-11-10:

- planner = `hf-gpt-oss-20b-tools`
- coder = `hf-devstral-24b-tools`
- reviewer = `hf-granite-4.2-8b-tools`
- base_url `http://127.0.0.1:11434`, `allow_remote = false`

The file's own header states the estate rule: only models verified
present — server list **plus a real completion call** — are named.
That is the ladder's proof rule, already in force here.

- **Route shape:** `phlow run -c <config> -w <workspace> --trusted
  "<task>"`; the run's JSON report is the deliverable.
- **Proof:** the run actually completing through the role's model —
  cross-check the report against rose's echoed model on a probe call
  when the pin is contested. The config naming a model is not proof
  the model served (a role can be wired to an absent model and fail
  only at call time).
- **Failure definition must cover:** a role's model absent from rose's
  store, phlow run erroring or exhausting its iteration/cycle bounds
  (`max_iterations 6, max_cycles 2, max_tool_calls 64` at the time of
  writing — bound exhaustion is a route failure with the anatomy
  reported, per D-1075 practice), and the known rose defect where a
  model emits semantically correct tool calls as fenced JSON text that
  is never promoted to `tool_calls` (the call did not happen; the route
  failed to serve the pin's tool mode).
- **Ladder note:** the three roles are three separate pins. A task
  pinning the coder does not fall back to the planner; it climbs routes
  *to the coder pin*.
- **Haru-4B fence:** Haru-4B is eval-only (machinery passed, coherence
  failed; do not integrate into phlow now — SKILL.md rule 7). It is
  never a phlow role pin and never a fallback for one.

## 4. Cloud harnesses — Claude Code, Codex, Grok (Azoth)

Worker lanes on primo reached through their harness CLIs/tmux
sessions. The pin here is the harness's model selection plus effort
flags.

- **Route shape:** dispatch with the model and effort named explicitly
  on the command line / in the brief (estate dispatch practice: pin
  model+effort explicitly, never inherit a default silently).
- **Proof:** the harness's own session/thread metadata naming the model
  that ran (thread show, session header, run report) — quoted in the
  attempt log. A lane that reports without naming its model has not
  proven the pin.
- **Failure definition must cover:** spawn/session error, usage or rate
  limit (a quota death is a route failure; the takeover policy then
  applies — re-running the ladder, per SKILL.md rule 3), harness
  reporting a different model or effort than dispatched, first-turn
  error, silent death (no session, no report — worker-watch DEAD).
- **Order note:** davidondrej's ladder ordered routes by data privacy
  (no-retention gateways first). Estate order is set per brief; for
  NSFW pins, only lanes that execute adult work are routes at all
  (estate NSFW routing rule; Azoth is never a route for those pins).
- **Rose-only constraint:** this family is a worker-lane route, not a
  serving route. Under the rose-only serving rule (SKILL.md rule 6),
  a cloud harness never substitutes for rose when the pin is a local
  serving pin — the harness answering is a different experiment, and
  the pin reports UNSERVED instead.

## 5. MCP-served models

Models reached through an MCP server rather than a direct call —
phlow's own MCP face (`phlow serve`, stdio, `flow_run`/`flow_status`/
`flow_check`) is the estate instance: the pin underneath is still the
roles-wired model set, but the route is the MCP session.

- **Route shape:** MCP stdio session; initialize, then the run tool.
- **Proof:** the run's report plus the underlying model's echoed id
  where the server surfaces it; if the server does not surface the
  serving model, the pin is unprovable on this route — say so in the
  definition *before* trying, and treat unprovable as failed for
  evidence-bearing pins.
- **Failure definition must cover:** initialize/handshake failure,
  protocol-era mismatch (estate MCPs serve modern era 2026-07-28
  only), tool error, and the theodolite-class trap: a server whose
  config *declares* the right version/pin while the live probe
  disagrees. Probe a live session; never trust the declaration.

## Writing a route entry for a new family

A new route family earns an entry here when first used. An entry
states: route shape (the exact call), proof (where the serving model
id is echoed), parameter pinning (how the pinned set is expressed and
what of it the response shows), and the failure modes its definitions
must cover. No entry, no route — an unlisted route is an improvisation,
and improvisations are how silent downgrades happen.
