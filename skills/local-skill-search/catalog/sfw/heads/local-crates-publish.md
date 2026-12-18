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
origin_lane: ntranch
content_label: sfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-crates-publish/SKILL.md (~1958 est. tokens)
