# Live census — gunsmith (GQ-05 refresh, 2026-12-19)

Read-only probes via primo-ssh against live artefacts;
no binary invoked, no service started.

## Mirror tree — primo `~/.GH/Qompass/gunsmith`

- Checkout: `main` @ `0ee21d2` (2026-12-19 10:02 PT,
  merge of pax/twin-registry-workflow-20261218);
  untracked `ghostd-audit.jsonl` present, not part of
  the tree. Status otherwise clean.
- Cargo.toml version **0.13.0**; `.well-known/agent-card.json`
  version 0.13.0.
- Ancestor checks against main: `pax/gunsmith-cure-20261217`
  YES; `pax/gunsmith-scan-port-20261217` YES;
  `claude/gunsmith-cures-20261216` NO.
- Scope branch `pax/scope-docs-20261219` @ `97b76413`
  (SCOPE.md + .out-of-scope/, pushed, unlanded); its
  SCOPE.md derivation snapshot: skill-trust registry
  updated 2026-12-20T03:16:00Z, **622 skills**.

## Installed — primo `/opt/gunsmith`

- `bin/gunsmith` built 2026-12-18 20:16 PT, sha256
  `bc8b75e5706e52e13de07d8951b8272dc9bf52d1e82440570909306cd69204a8`;
  dated backups beside it through
  `gunsmith.bak-20261218-pre-xdg-conformance`.
- `specs/server.json`: name `ai.qompass/gunsmith`,
  version **0.13.0**, generator "gunsmith 0.13.0",
  sourceCommit `0cdf8f6`, date 2026-12-18.
- `specs/agent-card.json`: same generatedFrom; **23
  tools** listed (see SKILL.md Provenance section).

## Skill-trust registry (hatch, live)

- `skill-trust.py registry check`: 0 problems.
- This skill: **SK-0451** gunsmith-registry-operate.
- Live registry size at refresh: **635** entries
  (distinct from the 622-skill SCOPE snapshot above).
