---
name: local-bacchetta
description: >-
  Work on Bacchetta, Qompass AI's remote device provisioning MCP server
  (ai.qompass/bacchetta): device inventory and diagnostics across
  Android, Windows and iOS, package install/update and reboot only
  through the pure decide() operator-approval gate, and a real iOS MDM
  (check-in, command queue, SCEP identity, APNs push). Use when editing
  bacchetta code, docs or tests, adding a bacchetta_* tool, exercising
  the gate, checking STAGE0/STAGE1 fences, or syncing its version
  surfaces. Trigger keywords: bacchetta, ai.qompass/bacchetta, device
  provisioning, MDM, operator approval gate, BACCHETTA_HOME.
metadata:
  evidence:
    strength: independent
    supporting-families: 1
    maturity: provisional
  origin_lane: qompassai
  content_label: sfw
---

# Bacchetta — device provisioning MCP

Repo `qompassai/bacchetta` (renamed from `bosun` 2026-12-02; the old
name redirects — never author new `bosun` references outside history
files). MCP over stdio on rmcp, modern era only (2026-07-28):
sessions open with `server/discover`; a legacy `initialize` is
refused at the front door with typed error `-32022`. Twelve tools in
six role-shaped groups: inventory, diagnostics, packages, power,
mdm, gate. Stage record: `STAGE1.md` (live vs fenced), standing on
the certificate-route research in `STAGE0.md`.

## The gate (the product's centre)

Every mutation passes `gate::decide` — a pure function (no I/O, no
clock, no ambient authority). A mutation is allowed only when:

1. the target device **declares the capability** the action needs
   (checked first — an operator cannot approve a device into a
   capability its platform does not have), and
2. the call carries an operator approval
   (`operator_approval.approved_by`, non-empty).

Denials are typed. Reads (inventory get/list, diagnostics, package
list, MDM queue, `bacchetta_gate_check`) are ungated because they
change nothing. Never add a mutation that reaches a backend without
a `decide()` verdict, and never let an approval be inferred from
ambient state — it travels with the call.

## Surface discipline

- Every tool annotated from birth; every input schema an object with
  an explicit `properties` key. No `outputSchema` is published while
  backend result shapes are unstable — an unenforced schema is
  decoration; the departure is deliberate and closes when Stage 1/2
  live exercises pin the shapes.
- Operator environment is `BACCHETTA_*` (`BACCHETTA_HOME`,
  `BACCHETTA_MDM_*`, `BACCHETTA_APPROVAL_KEY_FILE`). Renamed
  approvals use the `bacchetta-approval-v1` token domain and
  `bacchetta-cmd-` MDM command UUID prefix; pre-rename tokens were
  ≤1 h TTL, so none strand.
- The deployed binary is replaced only by a named act — a repo
  landing does not silently update `~/.local/bin/bacchetta`.

## Version surfaces

Root package + the three member crates (`bacchetta-ui-core`,
`bacchetta-tui`, `bacchetta-gui`) each hard-code the version —
all four `Cargo.toml`s, both `server.json` fields, and
`.well-known/agent-card.json` move together in one commit, with a
CHANGELOG entry. The published crate carries a `repository` field
pointing at the GitHub repo. Development register (SemVer 0.x).
A repo version landing is **not** a crates.io or MCP Registry
republication — those are separate Owner-authorized acts (the
Registry republication additionally needs a live
`mcp-publisher login`; an expired saved JWT is a named blocker,
not a defect). Surface-sync procedure: `local-mcp-publish-verify`;
crates route: `local-crates-publish`.

## Working rules

- Measure the suite on a pristine clone of the live head before
  and after a change (`cargo test --workspace`, counted
  mechanically); state expected arithmetic before the after run.
- Land via the Git Data API (non-force) with remote read-back;
  never plain `git push`. Primo's mirror is parked — work in a
  fresh clone and clean it up at lane end.
