# Registry labelling pass — scope

- **Status:** scoping only, 2027-01-01. This document sizes and specifies
  the pass that labels the registry under the vocabulary of record
  (`docs/skill-labelling-vocabulary.md`). The pass itself is not
  commissioned by this document and has not been run.
- **Census of record:** measured 2027-01-01 on primo
  `~/.local/share/skills` (the registry source tree gunsmith serves).

## 1. Census — what the pass has to label

| Class | Count |
|---|---|
| Skill entries (directory holding a `SKILL.md`) | **836** |
| Carrying any `metadata:` block | 832 |
| Carrying an old-scheme `content_label` | 832 |
| — value `sfw` | 721 |
| — value `nsfw` | 84 |
| — value `nsfw-pure` | 27 |
| Carrying `domain` / `aspect` (new vocabulary) | 0 / 0 |
| Carrying a `language` key already | 60 |
| No metadata block at all | 4 |
| **Unlabelled under the new vocabulary** | **836** |

Excluded from the pass: 10 `.vt-incomplete` items, 5 top-level
directories that are not skills (`.git`, `README`, `estate-overlay`,
`estate-root-ceremony-20261218`, `skill-lib`), and top-level files.

Other metadata keys already in use — `origin_lane` (437), `category`
(120), `generated_from` (71), `covers_tools` (68), `evidence` (55),
`adapted_from` (49), `phi_handling` (45), and smaller counts of `author`,
`family`, `engine`, `source`, `version`, `skill_kind`, `hidden`,
`determination` — are **not** labels under the vocabulary. The pass
preserves them untouched; `category` and `language` values are leads a
labeller checks, never answers a labeller copies.

## 2. The per-entry decision procedure

For each entry, in order:

1. **Read** the frontmatter, the description, and the body head — enough
   to establish the skill's purpose, its method, and what it touches.
   (In the timed sample, §4, the first ~2.2 KB sufficed for 20 of 20
   entries; where the head is ambiguous, read on until it is not.)
2. **Domain** by the vocabulary's inclusion tests; the narrower domain
   wins. MCP skills take the purpose of their server, never the
   mechanism. A name prefix (`game-`, `dev-`, `fleet-`) is a lead, not a
   label — in the sample, a third of the `game-` skills landed outside
   `game-development`.
3. **Aspect** only where the domain defines a set, and only where one
   aspect covers the majority of the skill's procedures.
4. **Language** only where a language is the point of the skill. Verify
   the 60 pre-existing `language` keys rather than re-deriving them.
5. **Sensitivity tags** from the skill's own material, positive claims
   only. The old label is a lead: `nsfw-pure` (27) maps to `adult`
   mechanically; `nsfw` (84) still needs the content read, because the
   tag follows the material, not the old stamp; `sfw` (721) usually
   resolves to no tag — but the domain/aspect/language work in steps
   2–4 is the bulk of the pass for those entries either way.
6. **Write** the frontmatter: replace the old `content_label` value with
   the new tags, or remove the line where no tag applies; add `domain`,
   and `aspect`/`language` where they apply. Every other key is
   preserved byte-for-byte.
7. **Gaps are ledgered, never forced.** An entry with no honest domain
   goes into the pass's gap ledger (skill, near values, why each fails)
   and waits for an Owner amendment ruling.

## 3. Verification gate

- **Independent re-check:** a second labeller, who has not seen the
  first labels, re-labels a random sample of at least 10% of every
  batch from the skill text alone.
- **Disagreement accounting:** disagreement is counted per field
  (domain / aspect / language / each tag), not per entry.
- **Hold rule:** if any field's disagreement rate in a batch exceeds
  10%, the batch is held. Disagreements are adjudicated by a third read
  against the vocabulary's inclusion tests; the adjudications are
  appended to the pass record as application notes. The vocabulary
  itself changes only by Owner ruling — adjudication never amends it.
- **Gap review:** the gap ledger is reviewed at every batch boundary;
  recurring gap classes are put to the Owner as amendment candidates
  before later batches reach them.

## 4. Timed sample — method, labels, and what it teaches

**Method.** A systematic sample of 20 of the 836 entries (every 41st
directory alphabetically), each labelled by the procedure in §2 from its
frontmatter plus the first ~2.2 KB of body. All 20 were decidable from
that read.

**Timing, stated honestly.** A wall-clock bracket was run around the
sample (remote `date +%s` before and after): it advanced 51 seconds
across the whole sample, which cannot price the reading and deciding —
the host clock available to the lane does not track the labeller's
processing time between calls, so that number is recorded here only to
say it was measured and rejected. The pass is therefore priced by a
**planning allowance of ~72 seconds of labeller time per entry**,
labelled as an allowance, not a measurement. The pilot batch (§5) is
the real timing instrument: its actuals replace the allowance before
the remaining batches are sized.

**The 20 labels** (domain; aspect; language; tags — "—" = absent):

| Entry | Domain | Aspect | Language | Tags | Note |
|---|---|---|---|---|---|
| a2a-agent-cards-author | infrastructure | — | — | — | fleet manifests are fleet operations |
| ai-mcp-…-convert-fathom-rpgmaker | reverse-engineering | protocol-and-format-recovery | — | — | conversion of a held artefact |
| ai-mcp-…-measure-fathom-animation | research-and-evaluation | — | — | — | fathom family, but the product is a measurement |
| ai-mcp-…-tag-fathom-ghidra-functions | reverse-engineering | static-analysis | — | — | Ghidra program work, no execution |
| design-drift-check | research-and-evaluation | — | — | — | the product is a verdict on a surface |
| dev-cpp-tiger-style-apply-tiger-style | software-development | — | cpp | — | |
| dev-go-testing-write-tests | software-development | — | go | — | |
| dev-lua-testing-write-tests | software-development | — | lua | — | explicitly not editor-bound (busted, never the editor) |
| dev-rego-tiger-style-apply-tiger-style | software-development | — | rego | — | defensive policy authoring; not offensive-security |
| dev-rust-salvo-work-on | software-development | — | rust | — | web services are applications, not platform |
| dev-typst-tiger-style-apply-tiger-style | software-development | — | typst | — | |
| fleet-ethos-frame-task | infrastructure | — | — | — | soft fit; fleet operations |
| fleet-verified-move-apply | infrastructure | — | — | privileged-ops | moves/removes live trees under verification |
| game-authoring-turn-video-to-rig-animation | art-and-media | — | — | — | near-miss: game-development |
| game-light-show-publish | publishing | — | — | sensitive-data, privileged-ops | signing material; submits to live store accounts |
| game-nsfw-grammar-author-multi-animator-3d-set | art-and-media | — | — | adult | old label `nsfw-pure` |
| game-production-studio-gate-check | research-and-evaluation | — | — | — | near-miss: game-development |
| game-source-fetch-kenney-kits | game-development | — | — | — | near-miss: art-and-media |
| learning-owner-teach | **gap** | — | — | — | see below |
| models-gate-run | research-and-evaluation | — | — | — | privileged-ops considered, not applied: quarantine is a reversible move |

**Findings the pass plan is built on:**

- **Boundary rate:** 5 of 20 entries (25%) carry a named near-miss a
  verifier could decide the other way. This is why the re-check sample
  is 10% and the hold rule is per-field.
- **Gap rate:** 1 of 20 (5%) hit no honest domain. Extrapolated, ~40
  entries will gap. Two gap classes are already known and should be
  ruled on **before** the pass starts, so their entries do not stall:
  `governance` (meister-lane-law; candidate recorded in the vocabulary,
  §7) and a teaching/learning class (`learning-owner-teach` in this
  sample; its sibling course-study skill would join it).
- **Families do not decide labels.** The fathom family alone split
  across reverse-engineering and research-and-evaluation in four
  entries; the `game-` prefix split across four domains in six.

## 5. Batching plan

At the §4 allowance (~72 s/entry), the pass is ~17 labeller-hours for
836 entries. Sized from that:

- **Pilot batch: 100 entries**, one labeller, labels + a timed actual
  recorded per entry. The pilot's measured per-entry time replaces the
  allowance for all later sizing.
- **Then 8 batches of ~92 entries** (836 total), each batch one labeller
  lane in one seat, run under the fleet's max-agents pattern with up to
  three labeller lanes in parallel — planning wall-clock ≈ 6 hours at
  the allowance, restated after the pilot.
- **Verification rides each batch** (§3): the 10% re-check is part of
  the batch's definition of done, not a later phase.
- **Amendment rulings are batch-boundary events:** the gap ledger from
  each batch goes to the Owner before the next batch starts.

## 6. Landing route, per entry class

- **Registry skills (the 836):** the frontmatter edit lands in the
  registry source tree on primo (`~/.local/share/skills`), which is
  what gunsmith serves. Publication to the two skills repos follows
  the estate's existing sync: `qompassai/skills` by pull request
  (branch protection is live there) and `NTRanch/skills` by its own
  route, each through its org-fixed enrolment server (gunsmith /
  bespoke). One commit per batch, listing the batch's entries and its
  re-check result.
- **Repo-slot-only skills** (skills that live in a repo's slots and are
  not among the 836 — meister-lane-law was the first, labelled
  2027-01-01): labelled in their home repo; `.claude/skills`
  regenerated with slotsync, check PASS; pushed by the repo's normal
  route. The pass's opening census enumerates this class per repo; it
  is not estimated here.
- **Excluded classes** (§1) are not touched.
