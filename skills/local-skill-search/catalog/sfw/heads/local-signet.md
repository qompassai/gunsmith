---
name: local-signet
description: >-
  Work on signet, the estate's clean-room post-quantum crypto tooling:
  hybrid X25519 + ML-KEM-768 file envelopes (signetfile/1), an offline
  passphrase-wrapped CA minting short-lived principal certs
  (signetcert/1), holder-signed attestations (signetatt/1), the pure
  decide() lane-wall policy, threshold key groups over a vendored
  sharks crate, and the signetd key-custody daemon. Use when editing
  signet code or records, planning the bloch principal integration,
  auditing a primitive or KAT, or checking tranche scope and gates.
  Trigger keywords: signet, signetd, signetfile, signetcert,
  signetatt, ML-KEM, suite W1, bloch-promoter cert, sharks threshold.
origin_lane: qompassai
content_label: sfw
---


# Signet — clean-room PQ crypto tooling

Record of record: `~/workspace/signet-20261202/RECORD.md` (read it
before any signet work; it carries the tranche history, gate tables
and rule-13 deviations). Spec of record:
`~/workspace/pq-tooling-determination-20261202/DETERMINATION.md`.
Signet is **not** an MCP server — it is a crate family plus a
daemon; its estate role is closing the bloch principal gap (the MCP
stdio context carries no authenticated principal).

## Non-negotiables

- **Clean room.** Formats/protocol designed from published specs and
  papers only; no reference-tool source. Byte-compat with age/SOPS
  is a non-goal.
- **No hand-rolled primitives.** Every primitive is an audited
  RustCrypto crate pinned in `Cargo.lock`. `#![forbid(unsafe_code)]`
  holds workspace-wide.
- **KATs enter from fetched primary sources only** (RFC texts), never
  from memory — the tranche-1 X25519 KAT written from memory failed
  against the crate and was caught by its own control; that is the
  standing lesson.
- **Fail closed, by name.** Suite byte 0x00 refuses as
  `suite_refused`, unknown bytes as `suite_unknown` — no fallback,
  ever. Every refusal is a stable snake-case `RefusalCode`.
- **No fallback identity.** When signet integrates with bloch, a
  failed cert/attestation refuses the act; it never falls back to
  the git-identity/OS-user binding it replaces.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-signet/SKILL.md (~1119 est. tokens)
