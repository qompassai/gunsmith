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
metadata:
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

## Shape of the system

- `signet-format` — framing, magics (`signetfile/1`, `signetcert/1`,
  `signetatt/1`, `signetca/1`, `signetstruct/1`), bounded inputs,
  the closed refusal vocabulary.
- `signet-kem` — suite W1 wrap: ephemeral X25519 + ML-KEM-768,
  combiner HKDF-SHA-256 over both shared secrets with the full
  transcript as `info`.
- `signet-file` — envelope: per-recipient stanzas, header HMAC
  verified before any payload byte decrypts, STREAM chunking;
  grouped mode seals threshold shares **only inside AEAD stanzas**,
  and a recovered key is untrusted until the header MAC passes.
- `signet-cert` — offline CA (scrypt-wrapped at rest), Ed25519
  certs, lifetime hard-capped at 24 h (default 4 h).
- `signet-policy` — pure `decide()`; content labels join
  monotonically (`sfw` < `nsfw` < `nsfw-pure`); the lane wall denies
  by name with the remedy triple.
- `signet-attest` — holder-signed binding of content hash (computed
  by `sign`, never caller-supplied) + context + cert key-id +
  window + verdict id.
- `signet-threshold` — the only surface over the vendored sharks
  0.5.0 (one-line fix, tree hash pinned in-tree, re-dealing =
  rotation, threshold < 2 refused, reconstructions in `Zeroizing`).
- `signetd` — the only component holding unwrapped holder keys:
  Unix socket, env-only config, 0600 key files enforced at startup,
  0700 runtime dir, per-act log. It does **not** do SO_PEERCRED
  checks (recorded deviation in the tranche-2 record — do not
  re-add the claim).

## Held / not run (state them, never paper over them)

- ML-KEM FIPS 203 ACVP vectors: **HELD-UNTESTED** (self-consistency
  is not a substitute).
- ML-DSA / suite W2: NOT RUN — Phase-3 gate.
- Bloch integration: designed in the record (propose unchanged →
  cert verify → attestation via signetd → verify-before-move), a
  separate lane after signetd tranche 2; bloch behaviour is
  unchanged until that lane lands.

## Publication state

Public repo `qompassai/signet` was created 2026-12-02 under an
Owner ruling conditional on a full-history pre-flight sweep (record
§Publication — no real secrets; all test keys are runtime-generated
or RFC vectors). Before touching the repo, check the publication
lane's current state in the record: if a landing is in flight,
census and skill work only — hold build-outs and name the hold.
