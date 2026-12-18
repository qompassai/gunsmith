---
name: local-gunsmith-registry
description: >-
  Operate gunsmith, the SFW artefact-registry twin (bespoke is
  the restricted twin): register artefact cards, file task
  contracts, submit gate receipts, and read task-run verdicts —
  with the producer-resolution order, the receipt envelope the
  parser accepts (a wrapped envelope is refused, with the
  envelope restated in the error), the sibling-scan baseline
  semantics, the self-excluded binding digest for records
  inside an output root, and the census-export provenance
  contract, as cured 2026-12-17 and lockstep-ported with the
  bespoke twin the same day. Use when a lane registers outputs
  with gunsmith, when task-run reports a wrong producer or an
  unregistered emitted child, when a receipt is refused, when
  a lane close refuses at step 3 on the record artefact, or
  when census-export fails. Trigger keywords: gunsmith,
  artifact-register, artifact-gates, task-contract, task-run,
  producer, receipt, census-export, provenance_block,
  lane-close-check, record output, emitted child,
  binding_manifest_digest.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 1
    maturity: unrated
  origin_lane: modapp-gunsmith-cure-20261217
  content_label: sfw
---

# Gunsmith — the SFW registry twin, as cured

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
(the live trigger: local-firebase-firestore's "-SF §4", § at
bytes 1599..1601) — and it took its match index from a
lowercased copy, whose offsets Unicode lowercasing can
shift. Any estate code slicing text at a byte cap follows
the same rule: match in the original bytes, back off to
`is_char_boundary`.

## Provenance finding — read the mirror's main, not its checkout

The deployed binary of record (/opt/gunsmith/bin/gunsmith,
2026-12-16 11:00) was built from mirror main as of that
morning (the 0.13.0 tree, e07a83e..247f9d3); its sources are
byte-identical to main for every file these cures touch.
Two traps hid that for a day:

- **The mirror's checked-out branch is stale.**
  pax/agents-tier-flip-20261211 (v0.6.0) predates the
  registry entirely — its tree has no src/adapt.rs — and a
  working-tree inspection reads as "the deployed binary's
  source is absent from the mirror". Inspect `main`
  (`git show main:<path>`), never the checkout, when
  attributing a deployed binary.
- **A cure on an unmerged branch is not a cure.** The
  panic's first fix (ASTRA 6.3, re-applied by Claude) sat
  on claude/gunsmith-cures-20261216 @ c8b2fc8 from
  2026-12-16 18:24 while main and the deployed binary
  carried the defect. A fix is landed when it is on main
  and in the deployed binary, or it is a rumour with a
  commit hash.

The install leg (the between-games consolidation step owns
it): build main with the cure branch merged, install to
/opt/gunsmith/bin/gunsmith, verify sha256 against the built
artefact + census-export rc=0 over the live tree + the MCP
discover surface answering; return the mirror checkout to
main in the same act.
