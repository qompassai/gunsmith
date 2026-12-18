---
name: local-mcp-publish-verify
description: >-
  Verify that every published surface of an estate MCP agrees on name and
  version before a release is called landed, covering crates, the MCP
  Registry, agent cards, server.json and the installed binary.
metadata:
  content_label: sfw
---
# MCP Publish Surface Verification

## Reconcile the names before publishing

- List every surface the release will touch before publishing anything, naming the crate, the GitHub repo, the Registry record, the agent card, the server.json copies and the installed binary.

- Resolve the exact published name for each surface from that surface itself, and never assume a bare short name is the published name, because bare names have resolved to packages owned by strangers while the estate package carried a longer suffixed name.

- Read the rendered README the Registry will parse rather than the local file alone, because the Registry takes its mcp name from the rendered README and a helper that sent the README text as a filename produced a 17 byte rendered result.

- Freeze one version string for the release and write it into the crate, the agent card, the server.json copies and the Registry record in the same pass, after checking which server.json copies are live and which are mirrors or archival copies.

## Publish in one motion

- Stage and validate the whole publish queue first, then log in and publish inside one motion, because Registry tokens live for minutes and a login separated from the publish expires before the publish lands.

- Unlock credentials through the route the task brief names before starting the publish motion, and stop with a named blocker when the credential cannot be read instead of splitting the motion around the wait.

- Publish each surface once with the frozen name and version, and record the handle each surface returns, such as the release URL, the Registry record id or the crate version page.

## Read back every surface

- Read back the published record on each surface after publishing and compare its name and version against the frozen release values, quoting both sides when they differ.

- Reinstall the published artifact at the end of the publish flow and probe the landed binary for its own version report, so the publish is not complete until the installed thing answers as the new version.

- Compare the installed binary version against the crate version, the agent card version and the Registry version, and treat any skew among the four as an unfinished publish rather than a note for later.

- Run the contract probe from the MCP contract testing skill against the installed binary when the release changes the tool surface, and keep its result beside the version read backs.

## Close only on agreement

- Report the publish as landed only when every surface agrees on name and version and the installed binary probe matches, and name any surface that could not be read back as unverified rather than landed.

- Fix a mismatch by correcting the wrong surface and repeating the read back for that surface, and count each extra patch round the mismatch cost in the publish report.

- Leave mirror and archival server.json copies at their recorded state when the reconciliation identified them as non live, and say in the report which copies were live and which were left alone.

## Available connectors

- Use `muse.connector_search` to find other connectors and `muse.skill_search` to find related skills.

- If nothing here fits, look on the web for a maintained API or MCP server and set it up with [Custom Connectors and MCPs](/opt/muse/skills/custom-connector-setup/SKILL.md), or build a custom connector.

## Alternatives for better results

- Delay the publish until every surface can be read back in the same session when a credential or login window is about to expire, rather than publishing half the surfaces and reconciling later.

- Publish one server end to end and verify it before batching the rest when several servers share a release day, so a naming or rendering fault is caught on the first server instead of repeated across the fleet.

## MCP Registry dns publication — the qompass.ai flow of record

(Added 2026-12-01, build-out N9. Source: `~/workspace/release-run-20261130/REPORT.md`,
publication attempts 1–3 and the qompassai READY staging checklist.)

- The estate's qompassai servers publish under the **`ai.qompass/*`** namespace.
  That namespace is authorized **only** by the registry's **dns** (or http)
  auth method for the domain: `mcp-publisher login dns --domain qompass.ai`.
- **Namespace law:** a GitHub-method login authorizes only
  `io.github.<account>/*` — the account that authenticated, nothing else.
  Attempts 1 and 2 (2026-12-01) proved this from both sides: a NTRanch
  GitHub login carried exactly `publish` on `io.github.NTRanch/*`, a
  PhaedrusFlow GitHub login exactly `io.github.PhaedrusFlow/*`, and neither
  covered a single `ai.qompass/*` name. Do not attempt a publish under an
  unauthorized namespace; report coverage exactly and stop.
- **The key stays on primo.** The DNS-auth key of record is primo's
  `~/mcp-qompass-key.pem` (Ed25519, mode 0600). Its public half is the TXT
  record published on qompass.ai (`v=MCPv1; k=ed25519; p=…`, verified live
  against the PEM). The CLI's `--private-key` flag takes hex: derive the
  raw hex **inside the primo shell only** (the staging checklist's in-shell
  derivation, round-trip-verified against the DNS public key as a boolean
  check). Key material appears in **no chat, no file, no log, and not in
  this skill** — only the derivation runs, in-shell, at login time.
- **JWT lifetime is 300 seconds.** Login + publish fire in **one sitting**,
  back-to-back, with everything pre-staged before the login: every mirror
  at live main, every `server.json` byte-identical to its main blob, and
  `mcp-publisher validate` passing on all of them (validation needs no
  auth). The registry's clock also runs ahead of primo's — attempt 1's
  token was rejected as expired ~90 s early. Spend the five minutes
  publishing, not verifying.
- **BLOCKER OF RECORD — primo clock skew.** Attempt 3 (2026-12-01 ~14:54 PT)
  failed at the dns login itself: the registry answered 401 "timestamp
  outside valid window (±15 seconds)". Measured cause: primo runs **~16 s
  behind** the registry, outside the ±15 s dns-auth window by ~1 s, because
  primo's NTP is unsynchronized (`timedatectl`: System clock synchronized:
  no, NTP service: inactive). `mcp-publisher login` has no clock-offset
  flag. **Cure is the Owner's one act on primo:**
  `sudo timedatectl set-ntp true`, then wait until `timedatectl` reports
  "System clock synchronized: yes". Pax's SSH access has passwordless sudo
  for snapper only, so no lane can apply this cure. A re-login before the
  cure is a guaranteed-identical failure — do not burn an authorized retry
  on it; preserve it for the post-cure sitting, where the identical staged
  sequence fires immediately.
- **Registry-state lesson:** a name carrying no entry *today* and a name
  carrying a *current* entry are both assumptions until read back live.
  Verified after attempt 3: **all ten `ai.qompass/*` names already carry
  ACTIVE registry entries — from November publications under stale,
  pre-audit 1.x-era version stamps** (e.g. bloch latest-active 1.0.4 vs
  version of record 0.5.0; lumen 2.1.1 vs 0.2.0). The corrected publish puts
  the versions of record beside the superseded entries (the registry keeps
  all versions; history is not overwritten). Verify live registry state —
  with a negative control name that must return 0 entries — before claiming
  anything about what the registry carries.
- Publish from a tree at current main, one `mcp-publisher publish` per repo
  from its staged mirror, then read back every name from the registry's
  public API. A publish without read-back agreement is UNVERIFIED.

## Zenodo DOI cure — delete + recreate the release to re-fire minting

(Added 2026-12-01, build-out N9 / audit M10. Source:
`~/workspace/zenodo-doi-cure-20261201/RECORD.md`, batches 1–2 incl. the
rule-13 correction sweep.)

- **Mechanism:** Zenodo's GitHub ON toggle only **arms the webhook**. A DOI
  mints when a release is **published while armed**; Zenodo **never
  backfills** releases published before the toggle. Control of record:
  canon-lock, armed one minute before its release, minted in ~5 s.
- **Census first:** for each repo, compare the latest GitHub release against
  the Zenodo record found. States: record matches latest (no act; verify
  the DOI resolves), record stale (re-fire the latest release), release
  with no record (re-fire), no release (create a first release at the
  version of record, read from the repo's own manifest — never invented),
  versionless (STOP and report; a version is an Owner act — arete and
  twilight are the named cases).
- **The cure, exactly:** preserve the release's name/notes/assets verbatim;
  **delete the release (the tag is kept)**; recreate it verbatim **from the
  same tag** so the publish event re-fires. Release message bytes come from
  the **raw commit object** — `git log --format=%B` appends a newline and
  changes the SHA, so it is not a verbatim source. Verify the tag ref is
  intact at its pinned sha after the delete, before recreating. One re-fire
  per repo per ruling; no second re-fire on a not-yet-observed mint.
- **Deposits complete in ~5–8 s** when they mint (batch evidence: +5 s to
  +8 s across both batches). A re-fire **mints a new concept** rather than
  adding a version to the old one (lupin 24729986 replacing 24518398) —
  expect the new concept in verification.
- **The connector trap:** the GitHub connector's `gh.py` crashes
  JSON-parsing the **empty 204 body** of a successful DELETE. A crashed
  delete call is not a failed delete: verify every delete **by state** —
  GET release-by-tag returns 404 and the tag ref resolves — before
  recreating, and never repeat a delete on the crash alone.
- **Polling discipline for unobserved mints (the correction of record):**
  the batch-1 lane polled for up to ~1 hour and concluded a Zenodo-side
  stall; the deposits had completed in seconds and the **polling method
  was blind**, for two named reasons — (1) new GitHub deposits carry the
  related identifier `https://github.com/<owner>/<repo>/tree/<tag>`, so an
  exact-match search on the bare repo URL structurally cannot see them;
  (2) polling the old concept's version list can never surface a re-fire's
  new concept. Poll by **title** and by the **`/tree/<tag>` related-
  identifier form**; a DOI counts as minted only with a **doi.org 302 to
  the record** (the positive control). An unobserved mint is
  "not yet observed", not "blocked on Zenodo" — the batch-1 diagnosis was
  struck under rule 13 in the same record that banked the correction.
  Some releases genuinely do not mint promptly (moonwalk, phlow in batch
  1): they join a named re-check set for a later poll **before** any
  further release act.
- Outcomes of record: batch 1 took 17 of 20 repos to a valid resolving DOI
  for their latest release; batch 2 took 9 of 10 (twilight versionless,
  held). Webhooks were verified present and active read-only on every
  checked repo — "flip the toggle" was never the cure.
