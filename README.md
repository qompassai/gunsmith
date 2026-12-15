# gunsmith

<a href="./LICENSE"><img src="https://img.shields.io/badge/License-Apache%202.0-blue.svg" alt="License: Apache 2.0"></a>
<a href="https://registry.modelcontextprotocol.io/v0/servers/ai.qompass%2Fgunsmith/versions"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fregistry.modelcontextprotocol.io%2Fv0%2Fservers%2Fai.qompass%252Fgunsmith%2Fversions&query=%24.servers%5B0%5D.server.version&label=MCP%20Registry" alt="MCP Registry"></a>

The fleet skill/agent-card manager. Gunsmith keeps the /opt
fleet's agent cards true against the live servers they
describe — the armorer who proves every piece sits true
against the reference.

**Surfaces** (one library, three faces):

- `gunsmith` / `gunsmith serve` — the rmcp MCP server (modern
  era only, protocol `2026-07-28`; sessions open with
  `server/discover`, legacy contact is refused at the era
  guard). Tools: `fleet_census`, `fleet_member`,
  `card_verify`, `card_regenerate`, `skill_census`,
  `skill_verify`, `adapt_verify`, `drift_report`,
  `surface_index`, `surface_fetch`, `catalogue_status`,
  `catalogue_queue`, `catalogue_enrol`, `census_export`,
  `card_workflow`.
- `gunsmith census | member <member> | verify <member> |
  regenerate <member> | skills | skill-verify <skill> |
  adapt-verify <skill> [--record FILE --source-key KEY] |
  drift [--live] | surface <member> | fetch <member> <tool> |
  catalogue | catalogue-queue <cell> <kind> <evidence> |
  catalogue-enrol <queue-id> <new-ref> --gate <gate>=<evidence>... |
  census-export [--out FILE] [--generated-at TS] |
  task-census-export [--cron-dir DIR] --out FILE
  [--generated-at TS]`
  — the CLI, printing the same JSON the tools return
  (`task-census-export` is the one exception: it keeps the
  folded Python exporter's own summary line, below).
- `gunsmith tui` — the ratatui roll-call: members, drift, and
  skills on one screen, with live verify on the selected
  member.

**Sources of record** — gunsmith holds no member state. The
roll is parsed from the fleet MANIFEST (never hardcoded),
install state from the /opt layout, card facts from each
member's `specs/agent-card.json` + `specs/server.json`, repo
facts from the mirrors under the estate repo standard, and
live truth from the members themselves, spoken to with the
fleet session discipline (discover-first where required,
`_meta` inside params, the era guard's `-32022` read
correctly — a refusal whose supported list names 2026-07-28
is a proceeding session; one that doesn't is a true legacy
refusal, classified and never retried around).

**The census export** (`census_export` tool /
`census-export` CLI): one hash-identified snapshot document,
format `gunsmith-census-export/1`, carrying the census join —
fleet census, per-member card verdicts and surface budgets,
each member's `server.json` of record verbatim, the skill
census with per-skill verify verdicts, and pairwise
tool-overlap findings (Jaccard over live `tools/list` names,
threshold 0.5, named in the document). The envelope's
`source_snapshot_id` is the SHA-256 of the canonical entries;
with a pinned `--generated-at`, two exports of the same census
state are byte-identical. It is a general export of record
for any consumer, and read-side only: gunsmith exports the
census, it writes nothing anywhere.

**The task census export** (`task-census-export` CLI):
the cron task definitions under `~/workspace/cron.d` in
the same envelope discipline, format
`cron-task-census-export/1` — per definition, its
frontmatter facts, content hash, Bloch label, and a
well-formedness verdict sharing one issue list between
the census and verify blocks. Folded into gunsmith from
the registry task-surface lane's `export-cron-tasks.py`
(Owner ruling, 2026-12-14): the document is
byte-compatible with that exporter (same layout, same
`source_snapshot_id` derivation, same summary line and
failure shape), and the registry's task snapshot adapter
consumes it unchanged. CLI-only — it is not an MCP tool,
so the live tool surface, and the agent card that
answers to it, does not move.

**The catalogue write path** (v0.3.0, gunsmith ↔ wannier):
the `catalogue_*` tools make wannier's template catalogue a
living entry set under the manager's loop. `catalogue_queue`
queues a supersession for a cell — a change kind (`pin-bump`,
`payload-change`, `source-update`, `docs-pack`,
`header-licence`) plus the CELL-SHAPE §7 gates the landing
must evidence. `catalogue_enrol` lands it only with evidence
for every required gate, a catalogue still at the queued
base ref, and a new ref carrying the cell's `wannier.yml` —
as a ref-move commit in the wannier tree plus an entry in
gunsmith's enrolment ledger. Updates are supersessions,
never in-place edits (refused by construction); gate
execution stays with lanes; a single-writer lock governs
every mutation. Queue and ledger live in gunsmith's data
dir (`--data-dir` / `GUNSMITH_DATA_DIR`, XDG data home by
default); the catalogue tree is `--catalogue-root` /
`GUNSMITH_CATALOGUE_ROOT` (default `~/.GH/Qompass/wannier`).

**The one consequential fleet write** is `card_regenerate`: it
rebuilds a member's card from its live `tools/list`
(derivation clause), writes the /opt specs copy (the previous
card is kept as a dated `.bak`), re-stamps `server.json`
where the member ships one, and *stages* the repo copy in the
member's mirror — v1 never commits to a member repo.

**Configuration** (flags or environment): `--opt-root`
(`GUNSMITH_OPT_ROOT`, default `/opt`), `--manifest`
(`GUNSMITH_MANIFEST`), `--skills-root`, `--mirror-root`,
`--catalogue-root` (`GUNSMITH_CATALOGUE_ROOT`), `--data-dir`
(`GUNSMITH_DATA_DIR`).

Fleet pin: rmcp `=3.8.0` (D-113). Licence: Apache-2.0.
