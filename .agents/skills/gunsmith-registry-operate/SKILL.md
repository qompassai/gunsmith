---
name: gunsmith-registry-operate
description: >-
  Operate gunsmith, the Qompass artefact-registry twin (bespoke is the restricted
  twin): register artefact cards, file task contracts, submit gate receipts,
  and read task-run verdicts — with the producer-resolution order, the receipt
  envelope the parser accepts (a wrapped envelope is refused and restated in
  the error), the sibling-scan baseline semantics, the self-excluded binding
  digest for records inside an output root, and the census-export provenance
  contract, as cured 2026-12-17 and lockstep-ported with the bespoke twin. Use
  when registering outputs with gunsmith, when task-run reports a wrong
  producer or an unregistered emitted child, when a receipt is refused, when
  lane close refuses at step 3 on the record artefact, or when census-export
  fails. Trigger keywords: gunsmith, artifact-register, artifact-gates,
  task-contract, task-run, producer, receipt, census-export, lane-close-check,
  record output, emitted child, binding_manifest_digest, card verify, card
  regenerate, skill-verify, skills-list.
metadata:
  origin_lane: modapp-gunsmith-cure-20261217
  content_label: sfw
compatibility: Requires the gunsmith checkout of record on primo (mirror ~/.GH/Qompass/gunsmith, main is the source of record) with its CLI and registry store, and the bespoke twin kept in lockstep; census-export and card routes run against that live registry, never a stale copy.
---

# Gunsmith — the Qompass registry twin, as cured

Sources of record: primo `~/.GH/Qompass/gunsmith` (mirror;
main is the source of record — see the checkout warning
below); the cure record, hatch
`~/workspace/modification-app-pipeline-20261217/RECORD-CURE-GUNSMITH.md`;
the findings it cures, RECORD-E.md and RECORD-P0.md in the
same programme home.

## Producer resolution (cured 2026-12-17)

`artifact-register` resolves the stored card's producer in
this order:

1. The flat args `producer_identity` / `producer_revision`,
   when either is present — the caller's explicit statement.
   This is lane-close-check's shape; it keeps precedence.
2. The card body's own `producer`: an object
   `{identity, revision}`, or a string `identity@revision`
   (split at the LAST `@`, so an identity containing `@`
   keeps it).

Before the cure, register read only the flat args, so every
card filed from a card file (the CLI route passes the file
verbatim) stored an empty producer — the card read `@` —
and `task-run` refused the output as "wrong producer"
against a contract whose identical producer had passed
`task_contract_check`. The toolchain-digest fallback is
computed from the resolved producer, so digest and card
cannot disagree. The order and the last-`@` split are the
twins' shared behaviour: bespoke aligned its string split
to this twin's rule at its cure landing (ebe1e64,
2026-12-17); the implementations differ only in the
function's name (`resolved_producer` here, `producer_of`
there). If a task-run still reports a wrong
producer, compare the stored card (registry store,
`artifact-registry.json`) against the contract before
suspecting the contract.

## Receipts (cured 2026-12-17)

`artifact_gate_status` with `submit` records a gate receipt.
The receipt of record is the BARE receipt object:
`{gate, gate_revision, result, manifest_digest,
toolchain_digest, record_path, ...}`. The CLI's
`--receipt FILE` files the file's JSON under `submit`, so a
file carrying the args envelope — an object whose only
payload is its own `submit` object — arrives double-wrapped.
That shape is REFUSED, not unwrapped (lockstep ruling,
gunsmith-scan-port-20261217, adopting the bespoke twin's
refuse-and-teach over this twin's earlier silent unwrap):
the refusal names the layer mistake ("wrapped in a further
\"submit\" key") and restates the whole envelope — the
envelope text lives in `registry::receipt_envelope_help`
and is carried by every submit error, the ops doc, and the
CLI usage line. Correct the filing to the bare object and
resubmit; nothing is stored on a refusal.

Two fields are validated at submit because their absence
could only ever read as a fail or as stale at evaluation:
a receipt with no `result` is refused naming the field,
and a missing or mismatching `toolchain_digest` is refused
naming the card's expected digest (and, on a mismatch, the
submitted one too). An unknown gate's error lists the
class's required gates. Field errors still name the
condition that actually failed: `` `submit.<field>` is
missing `` for an absent/null field, `` `submit.<field>`
must be a string `` only for a present non-string — with
the envelope appended beneath. The field is `gate` —
`gate_id` is NOT an alias (the contract's `gate_ids` list
is a different surface); a gate_id-only receipt draws the
"is missing" error. A receipt counts only while its
evidence record verifies under record-seal/1 and binds
the artefact (see the binding forms below).

## Manifest bound (lockstep-ported 2026-12-17)

A content manifest covers at most **262,144 files**
(2^18); the bound counts FILES only — directory entries
and `.git` children never spend it — and a manifest over
the bound or over the per-file byte cap is PARTIAL, and a
partial manifest never admits. The bound is a runaway
guard, not a ration: the estate's largest documented
output (lane A's 7,001-file texture tree) sits ~37x under
it. Before the port the cap was 4,096, which parked
legitimate multi-thousand-file outputs at partial.

## Binding forms — plain and self-excluded (lockstep-ported 2026-12-17)

An evidence record binds an artefact in two forms. The
plain form: the body names the artefact id and carries
the manifest digest. The self-excluded form, for a record
that lives INSIDE the artefact root (a lane record
evidencing its own `task_run` output): the body carries
the digest of the root EXCLUDING the record file — the
only digest such a record can state truthfully. Its own
bytes stay bound by its record-seal, verified in the same
check. To author one, pass `binding_record` (the record's
path inside the root) to `artifact-register`: the response
carries `binding_manifest_digest` (and
`binding_manifest_partial`), the digest the record must
state; a `binding_record` outside the root engages no
exclusion and the field reads null. Both digests are
recomputed live at every receipt evaluation
(`record_binds`).

## The sibling scan — baseline semantics (lockstep-ported 2026-12-17)

`task-run` scans each declared output root's parent for
unregistered emitted children. The cured semantics, shared
verbatim with the bespoke twin (the twins' taskgate.rs is
one code modulo the error-code prefix):

- At contract filing, the gate captures a **parent
  baseline**: the children then present beside each
  output root. The baseline is stored on the contract,
  preserved across supersessions, and excluded from the
  contract digest. Siblings in the baseline are never
  charged to the run.
- A sibling that appears AFTER filing and is claimed by
  no card in either registry still blocks, named
  ("appeared after the contract was stored and no card
  claims it"). That residual charge is the gate's designed
  case, kept deliberately: a lane that legitimately gains
  a neighbour mid-run removes or registers it. There is
  no close-time re-baseline.
- Contracts filed before the cure (no baseline stored)
  keep the strict pre-cure scan — every unclaimed sibling
  blocks.
- An output's contract may assign it to the peer twin's
  registry (`registry: "bespoke"`); filing validates the
  name against both twins. At run-check, pass
  `peer_store_dir` (CLI: `task-run <id>
  --peer-store-dir D`): peer-assigned outputs join from
  the peer store, and roots registered in the peer store
  count as claimed in the scan. Without the peer store, a
  peer-assigned output blocks with the assignment named.

## The close contract — the record is never an output (cured 2026-12-17)

A lane's `task-contract/1` declares the artefacts the lane
produced; the lane's RECORD is never one of them. The record
is the evidence every receipt binds through: at
lane-close-check step 3, each declared output's receipt is
admitted only if the evidence record (a) verifies under
record-seal/1 and (b) names the artefact id + the manifest
digest the receipt attests. The checker registers the
record itself afterwards (step 5) as the run's `task_run`
artefact, `<task_id>/record`, bound by its own
CLOSEOUT-RECEIPT.

Declaring `<task_id>/record` as an output (class `task_run`)
— the shape every brief in the fleet filed until this cure —
demands the record carry its own root's manifest digest: a
fixed point no record can satisfy, and the close refuses at
step 3 on exactly that artefact (GUN-REG-RECEIPT, "does not
bind artefact …/record"). The symptom in the wild: a lane
can close only by superseding its contract mid-close to
drop the record output (the gunsmith cure lane's close was
the estate's first ACCEPTED, reached that way). The design
of record always said so (audit G1 DESIGN D2 act 3, D3
step 5: "The record cannot name its own digest"); the cure
made the brief template state it and made brief_check
refuse the shape at dispatch (template +
`check_output_contract` guard, binary sha256 eb13ff88…;
record: RECORD-CURE-TEMPLATE.md in the modification-app
programme home). A contract that still carries the shape
was written from a pre-cure brief — drop the record output
by supersession and cite this section.

Seat layout, same family: the run gate scans each output
root's parent for unregistered child DIRECTORIES. Keep the
record a FILE beside the output roots and the registry
store outside the seat (the G1 fixtures' layout); a record
directory or an in-seat store beside the outputs reads as
unregistered emitted work and blocks the run.

## Census-export and the provenance contract

`census-export` extracts each skill's stated licence from,
in order: the frontmatter licence field, the provenance
block, a licence-bearing line, a copyright-bearing line.
The provenance block is the paragraph from the first
"provenance" match, capped at 1600 BYTES. The extraction
matches ASCII case-insensitively in the original bytes and
backs the cap off to a char boundary. Before the cure it
sliced at byte 1600 unchecked and panicked (rc=101) on any
corpus whose tail carried a multi-byte character at the cut
(the live trigger: firebase-firestore-manage's "-SF §4", § at
bytes 1599..1601) — and it took its match index from a
lowercased copy, whose offsets Unicode lowercasing can
shift. Any estate code slicing text at a byte cap follows
the same rule: match in the original bytes, back off to
`is_char_boundary`.

## Provenance — current state (verified 2026-12-19, GQ-05 refresh)

- **The mirror checkout is on `main`** @ `0ee21d2`
  (2026-12-19, twin-registry-workflow merge on top) —
  the stale-checkout trap below is bespoke's condition
  now, not gunsmith's. (An untracked `ghostd-audit.jsonl`
  sits in the checkout; it is not part of the tree.)
- **The cures are on main.** Verified 2026-12-19:
  `pax/gunsmith-cure-20261217` and
  `pax/gunsmith-scan-port-20261217` are both ancestors of
  main. `claude/gunsmith-cures-20261216` is NOT an
  ancestor — its census-export panic fix reached main by
  the scan-port route, not by merging that branch.
- **Version 0.13.0 everywhere live:** main's Cargo.toml,
  main's `.well-known/agent-card.json`, and the installed
  primo `/opt/gunsmith/specs/server.json` +
  `agent-card.json` (generator "gunsmith 0.13.0",
  sourceCommit `0cdf8f6`, generated 2026-12-18). Earlier
  cards citing 0.6.0/0.8.0/0.10.0 are superseded
  generations, not current state.
- **Install of record:** primo `/opt/gunsmith/bin/gunsmith`
  (built 2026-12-18 20:16 PT, sha256 `bc8b75e5…`). The
  deployed card lists **23 tools**: the registry surface
  this skill covers (artifact_register,
  artifact_gate_status, artifact_reconcile,
  task_contract_check, task_run_check, census_export) and
  the card/skill-manager surface (fleet_census,
  fleet_member, card_verify, card_regenerate,
  card_workflow, skill_census, skill_verify, adapt_verify,
  drift_report, surface_index, surface_fetch,
  catalogue_status, catalogue_queue, catalogue_enrol,
  artifact_card_verify, extension_conformance_check,
  xdg_conformance_check).
- **Registry identity:** this skill is **SK-0451** in
  the skill-trust registry (hatch `skill-trust.py
  registry check` clean, 2026-12-19). Counts by snapshot:
  the live hatch registry holds **635** entries at this
  refresh; the SCOPE.md derivation on branch
  `pax/scope-docs-20261219` @ `97b76413` (pushed,
  unlanded) describes an earlier snapshot of **622**
  skills (registry updated 2026-12-20T03:16:00Z). Do not
  mix the two snapshots' counts.

Historical traps, kept because they still teach:

- **A stale checkout misattributes a deployed binary.**
  In December the mirror sat on
  pax/agents-tier-flip-20261211 (v0.6.0, no src/adapt.rs)
  while the deployed binary was built from main; a
  working-tree inspection read as "the deployed binary's
  source is absent from the mirror". When attributing a
  deployed binary, inspect `main` (`git show main:<path>`)
  and the /opt specs pair, never the checkout alone.
- **A cure on an unmerged branch is not a cure.** The
  panic's first fix (ASTRA 6.3, re-applied by Claude) sat
  on claude/gunsmith-cures-20261216 @ c8b2fc8 from
  2026-12-16 18:24 while main and the deployed binary
  carried the defect. A fix is landed when it is on main
  and in the deployed binary, or it is a rumour with a
  commit hash.

## Beyond the registry — gunsmith as fleet skill/agent-card manager (probed 2026-12-20)

The registry surface above is a subset of a
27-subcommand binary. The rest is gunsmith's core job
as the Qompass fleet skill/agent-card manager. Surface
probed firsthand 2026-12-20 via primo-ssh against primo
`/opt/gunsmith/bin/gunsmith` (usage line, plus the
read-only `census`, `drift`, `skills`, `events`,
`catalogue` and `skills-list` probes); full probe
record in `references/beyond-registry-probe-20261220.md`.
The binaries refuse `--version`; `--help` is likewise
an unknown command and prints the usage line.

Global flags (gunsmith's own spellings — note
`--data-dir` here, where bespoke's twin flag is
`--state-dir`; also `--config F` and `--manifest F`,
which bespoke does not carry): `--config F`,
`--opt-root D`, `--manifest F`, `--skills-root D`,
`--mirror-root D`, `--catalogue-root D`, `--data-dir D`.
`serve` and `tui` are the server and interactive modes;
neither is a probe.

### The card workflow: census → member/verify → regenerate → drift

1. **`gunsmith census` (read-only).** One JSON object:
   `card_states` (`present` / `stale-suspect` /
   `missing`), `colocated_count`, and a `detail` array
   per member: `bins`, the card's `declared_tools`,
   `interface`, `version`, `state` and `reasons`,
   `server_json` (name/present/version),
   `install_state`, `colocated`, and the member's
   source — `roster_source` "manifest" with
   `manifest_commit` / `manifest_note` on this twin.
   The 2026-12-20 probe returned 15 present, 39
   stale-suspect and 7 missing (61 members), reasons
   such as "card is older than the newest binary in
   bin/". Census names WHICH members to look at; it is
   not a blanket instruction to fix all of them.
2. **`gunsmith member <member>` and
   `gunsmith verify <member>` (checks only).**
   `member` shows one named member's census record;
   `verify` verifies that member's card. Gunsmith has
   this separate `member` subcommand — bespoke does
   not. Both refuse with no name ("member needs a
   member name" / "verify needs a member name"),
   followed by the usage line.
3. **`gunsmith regenerate <member> [--profiles FILE]`
   (STATE-CHANGING).** Regenerates one named member's
   card, optionally under a profiles file. Run it only
   for a member verify has shown stale, only under a
   named authorisation for that member, and re-run
   `verify` and `census` afterwards. Never regenerate
   every stale-suspect member as a blanket cure —
   census reasons are suspects, not proven defects.
4. **`gunsmith drift [--live]` (read-only).** One JSON
   object with `by_kind` counts and per-entry
   `{kind, member, detail}`. Kinds seen live:
   `card-stale`, `repo-tier`, `repo-tier-legacy` and
   `skill`. The 2026-12-20 probe: card-stale 39,
   repo-tier 47, repo-tier-legacy 3, skill 25. Plain
   `drift` reads recorded state; `--live` re-derives
   it. Drift is the re-check after a regenerate, and
   the standing list between censuses.

Two gunsmith-only member surfaces sit beside the
workflow: `gunsmith surface <member>` (the member's
surface index — the deployed card's `surface_index` /
`surface_fetch` tools are this pair) and
`gunsmith fetch <member> <tool>` (fetch one tool's
surface from that member). Both need their arguments
and refuse without them. Related card check:
`gunsmith artifact-verify <id>` verifies one registered
artefact card — distinct from `verify <member>`, which
is about fleet members.

### The skill-manager surface

- `gunsmith skills` (read-only): the skill census —
  per skill `name`, `home`, `path`, `format_ok` and
  `issues`, under this twin's skills root.
- `gunsmith skill-verify <skill>`: verify one skill.
- `gunsmith adapt-verify <skill> [--record FILE
  --source-key KEY]`: verify a skill's adaptation
  record against its source key.
- `gunsmith skills-list [--cursor C]` /
  `gunsmith skills-get <uri>`: the served-skills
  surface (SEP-2640 shape) — paged list with a
  `nextCursor` (probe: `gsk1:50`, `resultType:
  complete`) and frontmatter, then fetch one skill
  by URI.
- `gunsmith census-export [--out FILE]
  [--generated-at TS]` and
  `gunsmith task-census-export [--cron-dir DIR]
  --out FILE [--generated-at TS]` are the export legs
  (the census-export provenance contract is covered in
  its own section above); an export writes a file, so
  name its `--out` deliberately rather than probing
  with it.

### Events

`gunsmith events` (read-only) lists the event
catalogue; `gunsmith events-poll <event-name>
[--member M] [--cursor C] [--max-events N]
[--max-age-ms N]` polls one event, poll delivery only.
Two events exist: `fleet.census.changed` (member
added/removed/changed, or a card verdict changed;
payload carries `change`, `member`, `card_state`,
`fields`, `reasons`) and `fleet.drift.transition`.
Poll with a member filter and a cursor instead of
re-running a full census to watch for change.

### Catalogue queue and enrol

`gunsmith catalogue` (read-only) reports the catalogue
this twin manages — probe: root primo
`~/.GH/Qompass/wannier`, a `catalogue_head`, the
`change_kinds` map, enrolment counts and the enrolled
entries (path/ref/source, the `cells/` tree). The
`change_kinds` map is the enrolment gate contract:
each kind names the gates an enrolment of that kind
must pass — e.g. `payload-change` requires render,
build-tests, lint, wannier-verify, snippet-compile,
docs-complete and adapt-check; `docs-pack` requires
only snippet-compile and docs-complete.

- `gunsmith catalogue-queue <cell> <kind> <evidence>
  [--summary TEXT] [--proposed-ref SHA]`
  (STATE-CHANGING): queue one CELL (this twin's word —
  bespoke queues an "entry") for a change of the named
  kind, with evidence. With arguments missing it
  refuses naming what it needs ("catalogue-queue needs
  a cell, a change kind, and evidence").
- `gunsmith catalogue-enrol <queue-id> <new-ref>
  [--gate <gate>=<evidence>] ...` (STATE-CHANGING):
  enrol a queued cell at a new ref, supplying one
  `--gate` evidence pair per gate the cell's change
  kind requires per the `catalogue` map. An enrolment
  missing a required gate's evidence is not complete —
  do not substitute a summary for gate evidence.

Read-only probes in this section: census, member,
drift, skills, events, catalogue, skills-list,
verify-class checks, surface. State-changing, always
named-authorisation only: regenerate, catalogue-queue,
catalogue-enrol; census-export/task-census-export
write their named `--out` file only.

## Avatar-transfer fit: NOT-FIT (2026-12-19)

Gunsmith was determined NOT-FIT as an avatar-transfer
adapter host — it holds no avatar representation (no node
tree, components, or blendshape weights) for an adapter
to bind to. Record: hatch
`~/workspace/avatar-transfer-adapters-20261219/gunsmith.md`.
What would change the verdict: gunsmith taking ownership
of a stored avatar corpus (GLB/VRM with the node tree
retained as data), or a card surface that itself carries
manipulable avatar documents.

## Guardrails

- Preconditions: the checkout of record is the primo mirror's main; a card, contract, or receipt is read back from the live registry store before any diagnosis of a mismatch.
- Forbidden: filing a wrapped receipt envelope (the bare receipt object is the only accepted form); declaring a lane record as an output (the record is evidence, never an output); blanket-regenerating cards or bindings outside the named scope; treating a partial manifest as admitting.
- Stop conditions: a receipt refusal, a producer mismatch against the stored card, a sibling-scan block, or a manifest over its bound — stop at the named error and restate it; nothing is stored on a refusal.
- Owner-escalation: lockstep changes shared with the bespoke twin, and any ruling that changes the receipt envelope or the manifest bound, are Owner acts.

## Outputs

- Artefacts: registered artefact cards in the registry store, filed task contracts, submitted gate receipts (the bare receipt object only), task-run verdicts, and census exports carrying the provenance contract.
- Homes: the gunsmith registry store of record (primo mirror, main) and the evidence records each receipt binds; a lane's record is evidence for its outputs, never itself an output.
- Formats: cards, contracts, and receipts in the registry's own JSON forms; a receipt counts only while its evidence record verifies under record-seal/1 and binds the artefact.
- Verification: producer resolution checked against the stored card, receipt digests validated at submit, manifests within the 262,144-file bound, and card/skill verification read back from the live registry (skill-verify, skills-list) rather than asserted.
- Failure output: the named refusal with its restated envelope or condition — nothing stored, nothing registered, on a refusal.
