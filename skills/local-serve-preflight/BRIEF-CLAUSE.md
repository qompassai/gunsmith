# Brief-template clause — serve preflight (drop-in)

A commissioning brief for any brokered GPU engine/model/serving
comparison battery carries the following paragraph verbatim, with
the bracketed fields filled:

---

**Serve preflight (standing rule, 2026-12-09).** Before any
brokered GPU comparison battery is requested for this
experiment, the lane proves the baseline arm's validity in the
same run: (1) the baseline binary is the incumbent of record
(`[path]`), proven by path + sha256 + version string in the run
report; (2) after health, the server's weights are proven
resident on the named device (`[device name + UUID]`) — per-pid
GPU memory at or above the residency floor (`[floor MiB;
default: model bytes × 0.85]`), on that GPU; (3) the server log
shows the intended backend's device initialisation and no
fallback backend; (4) a fixed probe prompt clears the
throughput floor (`[floor tok/s; default 10]`) before the first
battery case, and battery calls run under a per-case timeout of
`[bound s; default 120]`; (5) the run writes a terminal verdict
artefact (`serve-verdict/1`) on every exit path. The battery's
broker admission packet names the preflight verdict record
(`[path to the verdict file]`), which must read
`serve-gate: PASS` under the `serve-gate/1` manifest the lane
files beside it (tool: `serve_gate`,
`~/workspace/custom-skills/local-serve-preflight/`). A failed
preflight aborts the arm in minutes and is a recorded result,
not a retry reason; no verdict artefact means the run is
INVALID and its numbers are artefact evidence only.

---

Why this exists, in one line for the brief's context section:
the SGLang evaluation smoke (2026-12-08/09) measured a
non-incumbent binary that held 4,023 MiB of a 9 GB model on the
GPU and generated at 0.34–0.55 tok/s, and its second run died
mid-battery leaving no artefact — facts a five-minute preflight
would have surfaced before any battery time was spent (record:
`~/workspace/sglang-fleet-20261208/RECORD.md`, determination:
`~/workspace/sglang-fleet-20261208/PREVENTION.md`).
