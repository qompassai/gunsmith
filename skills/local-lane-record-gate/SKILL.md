---
name: local-lane-record-gate
description: "The record gate: a lane is complete only when its record exists at the brief-named path and carries its gate verdicts. Ships lane_record_check, a zero-dependency Rust checker that classifies an expected record (or a manifest of them) as PRESENT (exists, gate section + verdict tokens, required sections found), MISSING (no file at the path), or HOLLOW (a file exists but records no gate outcome — the silent-completion shape). Use when accepting a lane's completion, writing a consolidated/coordinator accounting, closing out a fan-out, or auditing whether finished work can actually be claimed. Explicitly NOT an MCP tool: no state, no enforcement, no daemon."
metadata:
  content_label: sfw
---

# Lane Record Gate

## Purpose

One job: make a completion *claimable*. A lane's deliverable is not
its artefacts — it is the record at the path its brief named, carrying
the gate verdicts. Artefacts without that record are UNVERIFIED: the
work may be excellent, but nothing it did can be claimed, because the
evidence for its gates exists nowhere.

Born from the TSYOFT schema hunt (2026-12-08): the lane finished, its
artefacts survive in its seat (`usmap.py` + two staged `.usmap`
files), and its commissioned final record was never written — so its
four-class gate decode and corrupted-schema control can never be
claimed, and the programme had to re-derive the position from other
lanes' records (determination of record:
`~/workspace/tsyoft-zen-schema-20261208/DETERMINATION.md` §0). The
hunt was even marked complete in the registry. Nothing mechanical
stood between "the lane ended" and "the lane is done". This checker
is that mechanism.

This is a text-and-trees utility, not a service: it holds no state
and makes no decision a caller could not recompute, so it is a
skill — **explicitly not an MCP tool** (estate skill-first doctrine;
the bloch server-side assessment is in the build record,
`~/workspace/lane-record-gate-20261208/RECORD.md` §4).

## The rule

- A lane whose checker verdict is not PRESENT is **INCOMPLETE by
  definition**, whatever its artefacts look like.
- PRESENT means the record *speaks*, not that the lane's gates
  passed: a record honestly carrying NOT RUN / HELD-UNTESTED verdicts
  is PRESENT. The gate checks that a claim can be made, not what the
  claim is.
- A brief names the record path and, where the programme needs them,
  the required sections (e.g. a coverage table). An unnamed record
  path in a brief is a brief defect of the same class as an unnamed
  verifier.
- A record that leaves an item only the Owner can decide (a hold
  awaiting a ruling, an unruled recommendation, an Owner-act
  remainder, a flag clearance) without a `DECISION-OWED` marker line
  is defective in the same class: the decision exists but nothing can
  surface it into the walk. Marker syntax and the queue scanner live
  in the decision-queue guard record
  (`~/workspace/decision-queue-guard-20261209/RECORD.md`); the marker
  format is:

  ```text
  DECISION-OWED: id=<kebab-slug> | programme=<name> | raised=<YYYY-MM-DD> | unblocks=<what the ruling unblocks> | item=<the decision, one line>
  DECISION-RULED: id=<kebab-slug> | date=<YYYY-MM-DD> | ruling=<what was ruled>
  ```

## Record-first and the completion contract (Owner adopted 2026-12-11)

The gate classifies records; these clauses keep a classifiable
record in existence from the lane's first minute, after two lanes
in one morning (2026-12-11) ended "completed" with no final
answer — one with no record at all, one with its record written
per-phase but its final phases and seal never landed.

- **Record-first.** A lane's first act creates its record
  skeleton — commission, success criteria, phase list — at the
  brief-named path. Each phase appends to the record and re-seals
  before the next phase begins. A lane that dies mid-flight then
  leaves a record naming exactly where it stopped, and the
  resumption starts from that record, not from archaeology over
  its artefacts.
- **Completion contract.** A lane's final message quotes its
  record path, its seal, and its gate numbers. A completion
  lacking any of the three is **NO-RESULT** — not a completion at
  all — and is resumed from a template brief carrying the full
  banked state inline. The coordinator runs the checker (below) on
  **every** completion handoff before accepting it, mechanically,
  on the handoff — never on memory or vigilance.
- **Phase-sized lanes.** No lane carries more than one phase or
  gate without reporting; multi-phase commissions fan out per
  phase under a coordinator that gates between phases. The two
  2026-12-11 failures were both multi-phase, hours-long
  commissions; per-phase programmes did not lose reports.
- **Registry.** Where bloch's lane registry is available
  (`lane_expect` / `records_census`, branch
  `pax/bloch-lane-registry-20261211`), commissions register their
  expected record — path, owner, phase list — at dispatch, and the
  census over open expectations is the surfacing mechanism of
  record for a silent lane. This checker remains the vocabulary's
  definition and the fallback when the registry is not in play.

## Workflow

1. **Build once** (zero dependencies; offline build; the pinned
   toolchain is in `rust-toolchain.toml`):

   ```sh
   cd <skill-dir> && cargo build --release
   ```

   The binary is `target/release/lane_record_check`. On hatch, if
   the sccache Redis backend is unreachable the build fails inside
   the wrapper — bypass the cache with `RUSTC_WRAPPER=` (a cache
   miss changes nothing about the artefact).

2. **Check one lane's record**, resolved relative to this SKILL.md:

   ```sh
   lane_record_check <RECORD_PATH> [--require SECTION]...
   ```

3. **Check a whole fan-out before writing the accounting** — the
   coordinator's close-out step:

   ```sh
   lane_record_check --manifest <MANIFEST_PATH> [--require SECTION]...
   ```

   Manifest format: one entry per line, `PATH` or
   `PATH :: SECTION, SECTION`; blank lines and `#` comments are
   skipped; relative paths resolve against the manifest's own
   directory. `--require` sections apply to every entry, on top of
   each entry's own.

4. **Read the verdicts literally.** Output is one line per record —
   `PRESENT <path>`, `MISSING <path> — <why>`, `HOLLOW <path> —
   <why>` — then a summary (`record-gate: … — COMPLETE|INCOMPLETE`).
   Exit codes: 0 all PRESENT, 1 any MISSING/HOLLOW, 2 usage or
   manifest-load error. A consolidated accounting names every
   non-PRESENT lane as **incomplete**, with its verdict and reason —
   never folded in as done, never silently dropped from the list.

## Classification contract

- **MISSING** — no regular file at the path (absent, or a directory
  or other non-file sits there).
- **HOLLOW** — a file exists but: it is empty; or it lacks a
  required section (the missing sections are named); or it records
  no verdict token; or (default contract) it has no gate/verdict
  section heading. A stub, a TODO, and prose with verdict-shaped
  words but no gate section are all HOLLOW.
- **PRESENT** — the file exists, every required section appears,
  and at least one verdict token is recorded on a word boundary
  (PASS / FAIL / NOT RUN / HELD / TRIPPED / UNVERIFIED / INVALID /
  AGREE / DISAGREE / SUCCEEDED, case-insensitive; substrings of
  longer words never count).
- Scanning is bounded (64 MiB, 200,000 lines per record; 10,000
  manifest entries). A record whose verdicts sit past the bound is
  reported with that noted — bounds are part of the contract, not a
  silent truncation.

## Tests

```sh
cd <skill-dir> && cargo test
```

18 tests (5 unit + 13 integration), half validation / half
adversarial in shape, including the incident reproduction: a
seat-shaped fixture with artefacts present and the record absent
classifies MISSING/INCOMPLETE; a stub classifies HOLLOW; a record
whose gates honestly read NOT RUN classifies PRESENT.
