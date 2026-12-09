# gunsmith

The fleet skill/agent-card manager. Gunsmith keeps the /opt
fleet's agent cards true against the live servers they
describe — the armorer who proves every piece sits true
against the reference.

**Surfaces** (one library, three faces):

- `gunsmith` / `gunsmith serve` — the rmcp MCP server (modern
  era only, protocol `2026-07-28`; sessions open with
  `server/discover`, legacy contact is refused at the era
  guard). Tools: `fleet_census`, `card_verify`,
  `card_regenerate`, `skill_census`, `skill_verify`,
  `drift_report`.
- `gunsmith census | verify <member> | regenerate <member> |
  skills | skill-verify <skill> | drift [--live]` — the CLI,
  printing the same JSON the tools return.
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

**The one consequential write** is `card_regenerate`: it
rebuilds a member's card from its live `tools/list`
(derivation clause), writes the /opt specs copy (the previous
card is kept as a dated `.bak`), re-stamps `server.json`
where the member ships one, and *stages* the repo copy in the
member's mirror — v1 never commits to a member repo.

**Configuration** (flags or environment): `--opt-root`
(`GUNSMITH_OPT_ROOT`, default `/opt`), `--manifest`
(`GUNSMITH_MANIFEST`), `--skills-root`, `--mirror-root`.

Fleet pin: rmcp `=3.8.0` (D-113). Licence: Apache-2.0.
