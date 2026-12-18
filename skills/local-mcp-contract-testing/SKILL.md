---
name: local-mcp-contract-testing
description: "Validate an MCP server's tool surface as a contract: probe the live server, diff its tools/list against the declared surface (server.json, registry record, census entry), check declared-vs-detected access, and grade the release on a stated basis. Use when a server is built, released, published, or suspected of drift; when the conformance census is updated; or when a downstream failure smells like a schema problem. Do NOT use for general code review or for probing third-party servers we do not operate."
metadata:
  content_label: sfw
---

# MCP Contract Testing

**Gated and installed 2026-10-21** (Pax personal gate; drafted
under the mcprush skills adoption, Owner-approved 2026-10-21).

## Purpose

An MCP server's tool surface is a contract between the server and every
caller. This skill runs the estate's contract test: the declared surface
and the live surface must agree, schemas must be complete and valid,
declared access must match detected access, and every grade carries the
basis it was earned on. Built from the estate's Inspector practice
(MCP Inspector sweep 2026-10-20; census
`~/workspace/mcp-conformance-20261019/SERVERS.md`).

## When to use

- A server build or release is ready for its gate.
- A registry record (server.json) is prepared or republished.
- The conformance census gains or updates an entry.
- A caller fails against a server in a way that suggests schema drift
  (parse rejection, missing tools, wrong shapes).

## Bounds

- Estate servers only, plus third-party servers the Owner has named for
  evaluation. Probing is read-only against the server's own protocol
  surface: initialize, tools/list, resources/list, and declared probe
  calls only. Never invoke a tool whose detected access is write-class
  unless the run brief names it.
- Fixed run budget per server per pass, set in the brief (the 2026-10-20
  sweep used 8 runs per server). No open-ended fuzzing.
- Counts and diffs come from deterministic code (scripts/diffs), never
  from a model's reading of the output. A model interprets findings; it
  does not produce the numbers.

## Procedure

1. **Pin the declaration.** Record what the server declares: server.json /
   registry record (name, version, tool list), census entry, and the Basis
   the entry currently claims.
2. **Probe the modern era only.** Launch the server and probe with the
   official MCP Inspector CLI under the modern protocol pin
   (2026-07-28). The fleet standard (Owner ruled 2026-10-27, D-113) is
   rmcp + modern-era ONLY: all Rust estate MCPs migrate to rmcp and
   serve modern-era only, with dual-era/legacy dropped fleet-wide. A
   server that negotiates legacy-only, or that also serves a legacy
   era, is a **gate failure**, not a legitimate state. Record the
   negotiated era per server; an unrecorded era is not a pass either.
3. **Strict schema validation.** Run schema checks under `--strict`.
   Every tool's inputSchema must be complete, explicitly including a
   `properties` key (a missing `properties` key is a known estate defect
   class: a downstream parser rejected the whole request over one tool's
   schema). Type-union warnings are recorded, not waved through.
4. **Drift diff.** Diff live tools/list against the declaration: names,
   counts, schemas, resources. Any mismatch is **drift** — an accuracy
   failure reported with both sides quoted. Never edit the declaration
   mid-run to make the diff pass.
5. **Declared-vs-detected access.** For each tool, compare declared
   access (annotations such as readOnlyHint / destructiveHint, and the
   census's account of the tool) against detected behaviour. A tool that
   writes while declaring read-only is a Critical finding; the reverse
   (declares write, behaves read-only) is a Required finding.
6. **Grade on a basis, per release.** Assign the census Basis label the
   evidence earned — `live-probed`, `source-read`, or `declared-only`
   (per the SERVERS.md conventions) — and record provenance (registry /
   claimed, or external / unclaimed) and the probe date. Grades attach to
   a release, never float across versions.
7. **Report.** Per server: negotiated era (modern-only, or the failure
   shape found), tool count (from the diff tool),
   strict-validation result, drift list, access findings, Basis. A server
   that cannot launch in the probe environment reports **SKIPPED with the
   reason** — never a silent pass.

## Gates

- Zero drift, zero strict errors, zero access mismatches: the release
  passes its contract gate.
- Any Critical finding (write-behaving read-declared tool, schema that
  breaks a conforming parser) fails the gate and blocks the release's
  census promotion until fixed and re-probed.
- A legacy-only or dual-era negotiation (step 2, D-113) likewise fails
  the gate: modern-era (2026-07-28) only is the fleet standard.
- Half the checks are adversarial by design: malformed declarations,
  stale census entries, and era mismatches are seeded cases, not
  afterthoughts (estate 50/50 validation/adversarial split).

## Stop rules

- A probe that would need a credential the brief does not name: stop,
  report the gap; never reach for a stored secret to keep a probe alive.
- A server that mutates state during a read-class probe: stop the run,
  record the mutation as the finding.
- Disagreement between two probe runs of the same build: report both;
  do not average them into a pass.
