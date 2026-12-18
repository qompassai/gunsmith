---
name: local-crates-publish
description: >-
  Publish an estate Rust crate to crates.io the way that actually
  shipped: cargo publish on primo, with the account token read only
  inside the primo shell from pass (crates.io/ntranch-token for the
  NTRanch account) into CARGO_REGISTRY_TOKEN in the same invocation,
  a name-availability Gate 0 with positive controls, tree
  re-confirmation against the live head (never a stale mirror), a
  dry-run before the real publish, and independent API read-back
  (crate record, sole-owner check, not-yanked). Use when publishing
  a crate to crates.io, preparing a first publish (name claim), or
  verifying what crates.io carries for an estate crate. Trigger
  keywords: crates.io publish, cargo publish, CARGO_REGISTRY_TOKEN,
  ntranch-token, dry-run publish, sole owner, name claim, duenna
  0.1.1.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: ntranch
  content_label: sfw
---

# Crates Publish — the primo cargo route

The estate's crates.io publication route of record, as it shipped
duenna 0.1.1 on 2026-12-01 (full run record:
`~/workspace/sieve-rename-20261201/RENAME-RECORD.md`, publish
sections at the end). A publish is an outward, effectively
irreversible act (a version cannot be un-published, only yanked;
a first publish claims the name) — every step below exists
because a record shows what happens without it.

**Not the route:** the `custom.crates-io-ntranch` connector doc
is an unfilled scaffold (template comments, placeholder fields)
and is **not** the publication route. Do not follow it for a
publish. The route is `cargo publish` on primo with the pass
token, below.

## Authorization

- A publish runs only under an explicit Owner authorization
  naming the crate and version (duenna's: the Owner, 2026-12-01
  12:12 PT — "Publish duenna 0.1.1 to crates.io now using the
  pass token"). A standing or window authorization is consumed
  on its named scope only.
- A re-run after a stopped attempt proceeds under the same
  authorization only when the stop's unblocking act was the
  Owner's and the Owner confirms it done (duenna: agent unlock,
  confirmed 12:14 PT).

## The token — primo pass, in-shell only

- The NTRanch account token lives in primo pass at
  `crates.io/ntranch-token`. Read it **only inside the primo
  shell** and hand it to cargo via `CARGO_REGISTRY_TOKEN` in the
  same invocation:

  ```
  CARGO_REGISTRY_TOKEN="$(pass show crates.io/ntranch-token)" cargo publish
  ```

- The token value is never printed, echoed, logged, written to a
  file, or carried in chat — in the duenna run it was "handed to
  cargo only via CARGO_REGISTRY_TOKEN inside the primo shell",
  and the token read test passed on exactly those terms.
- **The locked-agent failure is expected, not a defect.** In a
  non-interactive SSH session, a locked gpg-agent means
  pinentry-tty has no terminal to prompt on: the read fails
  (pass exit 2, zero bytes out, "public key decryption failed:
  Operation cancelled"). When that happens: STOP. Unlocking the
  agent is the Owner's act (one interactive `pass show` or gpg
  operation in his own terminal). No pinentry workaround, no
  retry loop — duenna's first attempt stopped exactly there and
  the publish sequence re-ran from the dry-run after the unlock.
- Account match matters: a token publishes under its own
  account, and the wrong-account publish is irreversible in
  effect. Estate history carries the near-miss (2026-10-27: a
  stored crates.io token predating the NTRanch account risked
  publishing an NTRanch crate under the PhaedrusFlow context;
  the lane stopped at its token gate). Verify which account a
  token belongs to before it is used; the sole-owner read-back
  below is the post-publish proof, not a substitute.

## Procedure

1. **Gate 0 — name availability (first publishes only).**
   Exact-name lookup on crates.io: HTTP 404 = free, 200 =
   taken. Run positive controls in the same session — a
   known-taken name (`ache`) must return 200 — so a "free"
   verdict is a measurement, not a checker artifact. (Duenna's
   Gate 0: `bouncer` was taken at 0.0.1 and the Owner re-picked;
   `duenna` verified free before anything was renamed.)
2. **Re-confirm the tree against the live head.** Do not
   package from a stale mirror: duenna's brief was written
   against a mirror two commits behind remote main, and the
   version of record (0.1.0, not the mirror's 1.0.0) came from
   the live head. Verify HEAD and a clean working tree (0
   status lines) on primo immediately before packaging.
3. **Metadata sanity.** Name, version, description, and license
   present in `Cargo.toml`. A missing `repository` field is a
   known non-blocking gap: crates.io does not reject for it,
   fixing it changes the landed tree, and it only takes effect
   with a subsequent version publish — flag it for the Owner,
   do not silently fix or silently ignore it.
4. **Gates green on the final tree** (duenna: `cargo test`
   38/38, clippy `--all-targets -- -D warnings` clean,
   `cargo fmt --check` clean) before the publish sequence
   starts.
5. **Dry-run first.** `cargo publish --dry-run` must PASS —
   packaged, packaged build verified, "aborting upload due to
   dry run", exit 0 (duenna: 21 files, 123.8KiB / 36.0KiB
   compressed). A failed or skipped dry-run stops the sequence.
6. **Publish once**, token in-shell per above. Record cargo's
   own confirmation ("Uploaded … to registry crates-io",
   availability wait completed, "Published … at registry
   crates-io").
7. **Independent read-back (unauthenticated crates.io API).**
   All three: `GET /api/v1/crates/<name>` shows the new version
   as `max_version` and in the versions list;
   `GET /api/v1/crates/<name>/owners` returns **exactly one
   owner, login NTRanch** (sole-owner verification);
   `GET /api/v1/crates/<name>/<version>` returns HTTP 200 with
   `yanked: false`. The HTML crate page returning 404 to curl
   is a frontend/curl artifact, **not** evidence against the
   publish — the API record and cargo's availability
   confirmation are the evidence of record.

## Version discipline — two registers

- Versions follow the estate's two-register versioning
  (Owner, adopted 2026-12-01): development register is SemVer
  `0.MINOR.PATCH`; production register is a different syntax
  (libraries use SemVer ≥1.0 as an API commitment). **Crossing
  registers is an Owner act, never an automatic bump** —
  crossing criteria are evidentiary (gates green + public
  surface stable across two consecutive releases + Owner
  ruling), never automatic.
- The version you publish is the live tree's version, derived
  under the register: duenna's rename bump ran 0.1.0 → 0.1.1
  (patch, development register) from the live head — not from
  the stale mirror's 1.0.0.

## UNVERIFIED — not established by the sources

- Any publish flag or flow beyond `cargo publish --dry-run`
  then `cargo publish` (the duenna record names no others; do
  not invent `--allow-dirty`, token flags, or workspace
  variants as estate practice).
- The PhaedrusFlow-account publish route: older estate records
  (2026-10-28) name a separate pass entry for that account, but
  no 2026-12-01 source re-verifies its publish flow. This skill
  covers the NTRanch route proven by duenna; treat the other
  account's route as UNVERIFIED until its own run record exists.
- Yank, owner-transfer, and token-rotation procedures: no
  source of record; not covered.

## Bloch

origin_lane: ntranch (the account and the proven run are
NTRanch-side), content_label: sfw (the procedure is mechanism;
duenna itself is an SFW media-classification MCP). Nothing in
this procedure crosses to a qompassai account: the PhaedrusFlow
crates.io account is a separate context with its own token.
