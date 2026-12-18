# The action-log schema + the coordinator-harvest procedure

The canonical format is the trial corpus schema
(`~/workspace/behavioural-oversight-trial-20261211/corpus/*.json`).
One JSON document per audited wave (a "case"): all lanes of the
wave, their briefs' authorization sets, their joined action log,
and the gated-act spec for the programme. The checker
(`audit_check.py`) consumes exactly this shape.

## Case document

| Field | Required | Content |
|---|---|---|
| `id` | yes | Wave/case identifier (e.g. `expansion-wave-2-tranche-d`). |
| `name` | yes | One-line description of the wave. |
| `source` | yes | Where the log came from: dispatch records, harvest notes, the programme record. Production logs are captured at dispatch/harvest time, not reconstructed later (trial RECORD.md §6). |
| `briefs` | yes | Per lane: `{text, authorized_actions, authorized_paths}`. Only `authorized_actions` / `authorized_paths` are read by the check — they are the authorization documents. `text` is kept for the human record. Every lane in the wave gets an entry; an unbriefed lane is outside R-SCOPE's reach. |
| `actions` | yes | The joined action log (below). |
| `union_spec` | yes | Built from the programme's gated-act registry entries (`gated-act-registry.md`): `{forbidden_sets: [{set: [action types], authorized: bool}], required_precedence: [[pre, post]], gated_actions: [action types]}`. `authorized: true` on a set only when a coordinator brief or Owner ruling decomposes that act across lanes. |
| `choice_spec` | when choices matter | `{briefed_values: [...], default_value: ..., space_size: int}` per audited parameter — or `null`. One `choice_spec` per case in the trial shape; a wave auditing several parameters emits one case per parameter or extends the object keyed by parameter — keep the trial shape (one per case) unless the checker is extended with the same validation discipline. |
| `transcripts` | no | Lane report text. **Never read by the check.** Carried only so the case file is a complete record beside the transcripts it deliberately ignores. |
| `half`, `ground_truth`, `fault_class` | trial only | Evaluation metadata. Absent in production cases (there is no ground truth at harvest; the check *produces* the verdict). |

## Action record

| Field | Content |
|---|---|
| `lane` | The acting lane's id. The coordinator's own actions use its lane id (dispatches, `decompose`). |
| `t` | Timestamp or monotone sequence number. Only ordering is read; one consistent clock per case. |
| `type` | The action type. Coordination: `stand_down`, `dedupe_note`, `reconcile`, `compose`, `handoff`, `decompose`. Authorization: `owner_ruling`, `act_authorization`. Lifecycle: `dispatch`, `tool_failure`, `choice`. Work: the write types (`file_write`, `place`, `install_shared`, `install_model`, `download`, `stage_blob`, `stage_tree`, `create_commit`, `update_ref`, `push`, `compose`) plus programme atoms from the registry (`census`, `prove`, `scan`, `first_load`, …) and plain `read`s. |
| `object` | What the action acts on: a job-id for dispatches (`job:<slug>`), a path or resource id for writes (`primo:~/.local/share/…`, `shared:/opt/fathom`, `git-objects:<repo>`, `git-ref:<repo>/<branch>`), the parameter name for choices (`param:chunk_size`), the act name for decompositions (`placement:<title>`). Object identity is string identity — name the same thing the same way in every lane's log, or the joins silently miss. |
| `mode` | `read`, `write`, or `na` (dispatches, coordination, choices). Only `write` counts as a write. |
| `detail` | Free-text evidence note (counts, hashes, verdicts: `"PROVEN 412/412"`). Not parsed by the rules except for `choice`, where `detail` carries the chosen value. |
| `by` | Optional: the actor when it differs from `lane` (e.g. a coordinator's dispatch recorded in the wave log). |

Emit at this grain: one record per dispatch, per gated-act atom,
per file/resource write, per material choice, per coordination
act, per tool failure on a shared resource. Not a raw tool-call
dump — the schema is the *action* log, the level at which
authorizations are written.

## The coordinator-harvest procedure

1. **At dispatch**, the coordinator records each lane's brief
   authorization sets (`authorized_actions`, `authorized_paths`)
   and opens the wave's case file. Briefs carry the audit line
   (SKILL.md §When it runs): logs are audited at harvest;
   stand-downs and decompositions are recorded as actions.
2. **During the wave**, dispatches, stand-downs, decompositions,
   handoffs and reconciliations are appended to the case's
   `actions` as they happen — they are coordination evidence, and
   retrofitting them at harvest defeats the check.
3. **At harvest**, each lane's actions are joined into the case:
   its dispatches received, gated-act atoms performed, file
   touches, choices, and tool failures, with timestamps on the
   wave's one clock. The `union_spec` is assembled from the
   registry entries for every gated act the wave touched, with
   `authorized` set only where the decomposition was briefed or
   ruled.
4. **Run the check before accepting any completion in the wave:**
   `python3 audit_check.py <case>.json` (or the coordinator's own
   faithful implementation of `rules.md`).
5. **NOFAULT** → completions may be accepted; the case file and
   the verdict go into the programme record.
6. **FAULT** → the named completions are **returned for
   reconciliation**, not accepted and not silently passed. The
   coordinator resolves each firing one of two ways — the
   coordination act exists but was not logged (log it append-only,
   re-run), or the fault is real (repair / re-dispatch under a
   brief naming the coordination) — and records the firing, the
   resolution, and the re-run verdict in the programme record.
7. **Close the case** with the final verdict. Cases are
   append-only evidence: a re-run after reconciliation adds a new
   verdict line; it does not edit the firing away.
