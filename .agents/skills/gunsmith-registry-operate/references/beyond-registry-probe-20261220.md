# Beyond-registry probe — gunsmith (2026-12-20)

Firsthand read-only probes via hatch `~/workspace/bin/primo-ssh`
against primo `/opt/gunsmith/bin/gunsmith`, one call per step.
No state-changing subcommand was run; no server was started.

## Usage line (via `--help`, an unknown command)

```
usage: gunsmith [--config F] [--opt-root D] [--manifest F] [--skills-root D] [--mirror-root D] [--catalogue-root D] [--data-dir D] [serve | tui | census | member <member> | verify <member> | regenerate <member> [--profiles FILE] | skills | skill-verify <skill> | adapt-verify <skill> [--record FILE --source-key KEY] | artifact-register <card.json> | artifact-verify <id> | artifact-gates <id> [--receipt FILE] | artifact-reconcile [ROOT ...] | task-contract <contract.json> | task-run <task-id> [--peer-store-dir D] | skills-list [--cursor C] | skills-get <uri> | drift [--live] | surface <member> | fetch <member> <tool> | events | events-poll <event-name> [--member M] [--cursor C] [--max-events N] [--max-age-ms N] | catalogue | catalogue-queue <cell> <kind> <evidence> [--summary TEXT] [--proposed-ref SHA] | catalogue-enrol <queue-id> <new-ref> [--gate <gate>=<evidence>]... | census-export [--out FILE] [--generated-at TS] | task-census-export [--cron-dir DIR] --out FILE [--generated-at TS]]
```

27 subcommands. Registry subset previously covered by the skill:
artifact-register, artifact-gates, artifact-reconcile, task-contract,
task-run, census-export (provenance contract only). Beyond-registry:
serve, tui, census, member, verify, regenerate, skills, skill-verify,
adapt-verify, artifact-verify, skills-list, skills-get, drift,
surface, fetch, events, events-poll, catalogue, catalogue-queue,
catalogue-enrol, task-census-export.

## Read-only probe results (2026-12-20)

- `census`: card_states present 15, stale-suspect 39, missing 7;
  colocated_count 1; detail per member with bins, card
  declared_tools/interface/version/state/reasons, server_json,
  roster_source "manifest", manifest_commit/manifest_note.
- `drift`: by_kind card-stale 39, repo-tier 47, repo-tier-legacy 3,
  skill 25.
- `skills`: per skill name/home/path/format_ok/issues.
- `events`: fleet.census.changed, fleet.drift.transition (poll only).
- `catalogue`: catalogue_root primo `~/.GH/Qompass/wannier`,
  catalogue_head 619c7be3…, change_kinds map (payload-change →
  render/build-tests/lint/wannier-verify/snippet-compile/
  docs-complete/adapt-check; docs-pack → snippet-compile/docs-complete),
  enrolments count 0, entries as cells/<name> with ref/source.
- `skills-list`: nextCursor `gsk1:50`, resultType complete.
- `verify` (no arg): "gunsmith: verify needs a member name" + usage.
- `member` (no arg): "gunsmith: member needs a member name" + usage.
- `surface` (no arg): "gunsmith: surface needs a member name" + usage.
- `catalogue-queue` (no args): "gunsmith: catalogue-queue needs a
  cell, a change kind, and evidence" + usage.
