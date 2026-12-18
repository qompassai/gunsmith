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
origin_lane: qompassai
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 1
    maturity: provisional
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-bacchetta/SKILL.md (~985 est. tokens)
