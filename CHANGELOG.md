# Changelog — gunsmith

All notable changes to gunsmith are recorded here.

## 0.17.6 — 2027-01-01

- Skill-labelling vocabulary: `writing` (§2.13) widened from prose to authored documents generally (Owner ruling 2027-01-01 15:46:42 PT) — prose, spreadsheets, and presentations whose product is a document read as the author's own work; the full labelling pass's single amendment candidate, `knowledge-documents-manage`, is true by the text under the widened definition, and no standing label changes. §7 records the widening. Docs only — no code or tool-surface change. Numbering note: this release takes 0.17.6; the pending instructions, slotsync, and card-regeneration cures renumber on their rebase landings.

## 0.17.5 — 2027-01-01

- Skill-labelling vocabulary: `security-operations` (§2.14) adopted into the vocabulary proper (Owner ruling 2027-01-01 14:53:19 PT) — operating security agents and tooling, whose work product is the executed operation with its evidence, distinguished from `research-and-evaluation` (assessing and reporting on a target's posture), from `business-ops` (a handled task), and from the `offensive-security` tag (a sensitivity claim on a different axis); §7 records the adoption and its path through the labelling pilot's labelled-with-reservation finding. Docs only — no code or tool-surface change. Numbering note: this release takes 0.17.5; the pending instructions and slotsync cures renumber on their rebase landings.

## 0.17.4 — 2027-01-01

- Skill-labelling vocabulary: `writing` (§2.13) adopted into the vocabulary proper (Owner ruling 2027-01-01 14:52:51 PT) — authorship whose work product is prose meant to be read as the author's own, distinguished from `publishing` (the release of finished work), `research-and-evaluation` (a finding), `business-ops` (a handled task), and `art-and-media` (non-prose media); §7 records the adoption and its path through the labelling pilot's gap class B. Docs only — no code or tool-surface change. Numbering note: this release takes 0.17.4; the pending instructions and slotsync cures renumber on their rebase landings.

## 0.17.3 — 2027-01-01

- Skill-labelling vocabulary: the product test adopted (Owner ruling 2027-01-01 14:52:06 PT) — §2 now classifies by the deliverable (a verdict on an external fact → `research-and-evaluation`; a change to an artefact or machine state → that artefact's engineering domain; a handled task → `business-ops`), and §2.7 names release verification as research-and-evaluation, drawing the §2.7/§2.6 boundary the labelling pilot's blind re-check exposed; §7 records the ruling. Docs only — no code or tool-surface change. Numbering note: this release takes 0.17.3; the pending instructions and slotsync cures renumber on their rebase landings.

## 0.17.2 — 2027-01-01

- Skill-labelling vocabulary: `business-ops` (§2.12) adopted into the vocabulary proper (Owner ruling 2027-01-01 14:09:54 PT) — operations-on-behalf work, whose work product is the handled task itself, distinguished from `research-and-evaluation` (a finding) and `infrastructure` (machine and fleet state); §7 records the adoption and its path through the labelling pilot and the 14:02:37 PT expansion ruling. Docs only — no code or tool-surface change. Numbering note: this release takes 0.17.2; the pending instructions and slotsync cures renumber on rebase.

## 0.17.1 — 2027-01-01

- Skill-labelling vocabulary amendments adopted (Owner ruling 2027-01-01 12:26:24 PT): `governance` (§2.10) and `teaching-and-learning` (§2.11) move from §7 amendment candidates into the vocabulary proper in `docs/skill-labelling-vocabulary.md`; §7 records the adoptions. Docs only — no code or tool-surface change. Step 0 of the registry labelling pass.

## 0.17.0 — 2027-01-01

- slotsync (Owner ruling 2027-01-01): new lib module + `slotsync` bin. `.agents/skills` is canonical and hand-edited; `.claude/skills` is a generated, hash-gated copy. `slotsync sync <repo>` rebuilds the generated slot byte-exact (manual copies, never links; generated-only files removed; each slot's own README.md preserved untouched); `slotsync check <repo>` recomputes SHA-256 over both trees (slot README.md files excluded) and exits nonzero naming every divergent path. Symlinks inside a slot are refused. Built for the `.agents`-canonical fleet conversion; the fleet gate run rides the installed tool.

## 0.16.0 — 2026-12-24

- Stamp provenance cure (Owner commission 2026-12-24 08:07 PT): `card_regenerate` takes deploy-carried `source_commit` provenance (CLI `regenerate --source-commit <sha>`), verified against the member mirror's object store and stamped in short form; the manifest commit and the mirror checkout HEAD degrade to named fallbacks (`source_commit_basis` in the result). Under explicit provenance the server.json stamp base is the repo copy at that commit (`server_json_base` in the result), curing both the ardor wrong-stamp defect (11c85c1 stamped instead of the deployed d2b765f) and the stale 0.3.0-era versionNote the /opt-base restamp kept propagating.

## 0.8.0 — 2026-12-15

- The ADAPT-CHECK build (adapt-validation lane placement, Owner ruling 2026-12-15): new `adapt_verify` op / tool / CLI verb (`adapt-verify`) running the adapt-check/1 spec over one skill — ten artefact-facing checks (AC-01 source-named … AC-10 record-reference) with named `ADAPT-*` failures and an ADAPTED / NOT-YET verdict; `record` + `source_key` supply the evaluation record of record for the licence checks (lane-carried input; without them AC-03 SKIPs by name). The verdicts ride `census_export`: each skill entry in gunsmith's Bloch scope (sfw + unlabelled) carries an `adapt` block, and the snapshot names `adapt_scope`. New catalogue gate `adapt-check`: `payload-change` and `source-update` landings require it, and enrolment refuses a NOT-YET (or verdict-less) adapt run with `GUN-CAT-ADAPT-FAILED`; absent evidence refuses as any missing gate. The checker artefact stays skill-carried (2026-12-09 precedent); the twins host the op and the gate. Gunsmith's own agent card re-cut from the probed surface: fifteen tools (the previous card listed thirteen — it had already drifted past `card_workflow`).

## 0.7.0 — 2026-12-12

- Launch-profile cards: a card may declare `params.profiles` — one entry per launch shape, each with its own invocation args and the exact tool set that launch serves. `declared_tools` reads the union of the profile sets; `card_verify` enumerates every declared launch and diffs its own set (plus a consistency diff of `params.tools` against the profiles union); `card_regenerate` re-fetches every declared launch and rebuilds the union, the per-launch sets, the profile groupings, and the description from the measured surfaces. First profiled regeneration names the profiles via the op's `profiles` argument or the CLI's `--profiles <file.json>`; afterwards the card carries them forward. Commissioned by the fathom card cure (Owner ruling 2026-12-12): the card must reflect the server's current tools, not only its default launch's.

## 0.6.0 — 2026-12-11

- Fleet shape cure (2026-12-11): identity stamps refreshed to the current main tip (`97d8e94`); `server.json` already declares the 0.6.0 landing version. No code or tool-surface change.
- Added `flake.nix` (fleet devShell template) and README header-kit badges.
