# Consumption contract — `verification.tool_classes` for the T1 registry generator

Status: hand-off contract from the `registry-tool-risk-classes`
instrument (toolclass, ruleset version "1") to the registry T1
generator (`scripts/generate-registry.py`, branch
`pax/registry-t1-20261209`). The classifier side is built and
proven; the two generator-side steps below are the integration
lane's to land. Until they land, `verification.tool_classes`
stays reserved and unpopulated, exactly as designed.

## The value

For each census member, the classifier document
(`tool-classes/1`) carries `members[].verification_tool_classes` —
the exact value to assign to the registry entry's
`verification.tool_classes`:

- **Probed member** — an array with one element per tool on the
  member's live surface, in surface order:
  ```json
  "tool_classes": [
    {"tool": "credential_status",
     "classes": [{"class": "MCP01:2025",
                  "basis": "Handles credentials, tokens, or secret material"}]},
    {"tool": "validate_document", "classes": []}
  ]
  ```
  A tool with no implicated class posts `"classes": []` — a dated
  negative (the tool was classified; nothing fired), mirroring
  RATINGS.md §4.3's clean-scan rule. Per-tool evidence beyond
  class + basis (rule id, matched signals, field pointers) lives
  in the classifier document, not in `entry.json`; A2's reserved
  shape is per-tool class + basis.
- **Unprobed member** — an object, never a fabricated tool list:
  ```json
  "tool_classes": {"state": "unprobed",
                   "reason": "GUN-LIVE-FAILED: <census message verbatim>"}
  ```
- **CLI member** — `{"state": "no-tool-surface", "reason": "GUN-CLI: ..."}`.

The classifier document also carries, beside the projection, the
full evidence form (`members[].tools[]` with per-class `evidence`
pointers into the census export) for audit, plus `source`
(`source_snapshot_id`, census `checked_at`) so a reader can trace
every class to the snapshot that grounded it. The human page
renders the projection as check rows under the entry's existing
verification block (RATINGS.md §4 shape): tool, class, basis.

## Generator-side steps (integration lane)

1. **Merge.** After building the registry snapshot from the census
   export, run:
   ```
   toolclass merge --snapshot registry/snapshot.json \
                   --classes tool-classes.json \
                   --out registry/snapshot.json
   ```
   Join key: the entry's `slug`, falling back to the last
   `/`-segment of `name`; the classifier keys members by census
   member name, which is the slug. The merge sets
   `entries[].verification.tool_classes` and nothing else (key
   order in the file is normalised to sorted — the generator reads
   JSON semantically). Entries with no classifier member are
   reported on stderr and left untouched; classifier members with
   no registry entry are expected (the census population is
   larger than the registry population) and are not an error.
2. **Stop stripping the key.** `generate-registry.py` currently
   filters `tool_classes` out of `entry["verification"]` when
   emitting `entry.json` ("never emitted until a classifier of
   record exists"). The classifier of record now exists: remove
   that filter so a merged snapshot's `tool_classes` passes
   through. Snapshots that were never merged keep the key absent
   — the design's rule (a field with no named source does not
   ship) is preserved, because the only source that can populate
   the key is this merge.

## Skills

The AST results (`skills[]` in the classifier document) do NOT
ride `verification.tool_classes` — that key is the MCP entry's
(ADDENDUM A2). Skill entries take their AST facts in the skill
entry's ratings shape (RATINGS.md §4: the same `ratings` object
pattern as MCP entries), which is T2-tranche generator work. With
the current export every AST check is `evidence-incomplete`; the
classifier document names the census fields a future export must
carry (allowed-tools declarations, an external-reference body
scan, the §4.1 tree hash) for the skill side to classify.

## Versioning

`tool_classes` values are only meaningful with their ruleset
version. The classifier document carries `instrument` +
`ruleset_version`; the generation report should record both
beside the snapshot id it already prints, so a posted class can
always be traced to the ruleset that produced it.
