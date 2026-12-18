---
name: local-skill-search
description: "Search the derived skill catalog and NOMINATE candidate skills for a task: the catalog is a sharded artefact generated from the fleet skill census (276 canonical skills), split into SFW and NSFW scopes that are never merged (Bloch law — an NSFW-classified skill never appears in the SFW shard). A search reads a small index plus one to three category shards and returns a ranked nomination list carrying the census's own metadata (name, description, member, side classification, path). This skill nominates only: it never executes, loads, or edits a skill. Zero-dependency Rust tool (skill-catalog). Use when starting a task and the right estate skill is not already known, when several skills are confusable, or when checking whether a capability exists in the fleet at all. Explicitly NOT an MCP tool: no state, no enforcement, no daemon."
metadata:
  content_label: sfw
---

# Skill Search — the catalog nominates, you decide

## Purpose

One job: answer "which existing skill fits this task?" from evidence,
cheaply. The fleet has ~276 canonical skills; no agent can hold their
descriptions resident, and keyword search over the raw census is both
expensive and easy to game. This skill ships a **derived catalog** —
generated from the fleet skill census by the bundled `skill-catalog`
tool — plus the search protocol over it. The output is a **ranked
nomination list**, nothing more: the caller decides, then loads the
chosen skill through the normal skill mechanism.

**Nominate, never execute.** This skill does not run, load, edit,
create, or delete skills. It does not replace `muse.skill_search`
(which searches the live skill registry); it searches the census
snapshot the catalog was generated from, with Bloch scope separation
the registry search does not enforce.

## The catalog

`catalog/` in this skill directory, generated — never hand-edit it:

- `catalog/sfw/_index.md` + one shard per category unit
  (`fleet-members-1.md`, `code-craft-2.md`, …)
- `catalog/nsfw/` — same shape, NSFW scope only
- `catalog/<scope>/catalog.json` — machine sidecar: one row per shard
  placement (primary + cross-listed copies), full descriptions,
  provenance hashes, mined trigger phrases (`triggers`), and each
  skill's head path (`head_path`)
- `catalog/<scope>/heads/<skill>.md` — one **head** per skill
  (T2.1): its frontmatter verbatim, its body through the first
  `## ` section, and a generated index of everything deeper. The
  head is the default load of a found skill; the full SKILL.md is
  one explicit step deeper via the head's index line.

**Bloch law, mechanically enforced:** scope is derived from the census
classification — a skill is NSFW-scope iff its census `side` is
`NTRanch` or its `content_label` is `nsfw`/`nsfw-pure`. The two scopes
are generated as separate trees; an NSFW-classified skill never appears
in the SFW shard. The `gates` subcommand proves this on every run
(set equality per scope + zero overlap).

The taxonomy (10 categories: fleet-members, code-craft,
extraction-corpus, character-animation, media-production,
game-building, publishing-release, research-writing, life-and-learning,
knowledge-meta) is **frozen v1** — it is a generation parameter of this
tool until gunsmith v1 generates the catalog, at which point taxonomy
changes become a gunsmith-era decision, not an edit here.

## Workflow

Run the tool (zero-dependency Rust; build once with
`cargo build --release`, hatch shells need
`export PATH="$HOME/.cargo/bin:$PATH"` and `RUSTC_WRAPPER=`):

```sh
cd ~/workspace/custom-skills/local-skill-search
./target/release/skill-catalog search --catalog catalog --scope sfw --top 5 -- "<task description>"
```

- `--scope sfw` is the default working scope. Use `--scope nsfw` only
  when the task itself is NSFW-scope work; never merge results across
  scopes.
- Output is JSON: `shards_read`, `est_tokens` (the protocol cost of
  the search), and `nominations` — rank, name, score, description,
  member, side, canonical path, `head_path`, and `stale`.
- `stale: true` means the live SKILL.md description no longer
  matches the hash the catalog was generated from — the nomination
  rests on a snapshot the skill has moved away from; say so, never
  present it as current. `stale: null` means the live file could
  not be read to check. The check reads only the nominated skills'
  files, never the whole census.
- Queries expand through the skills' own declared triggers
  (mined at generation from each description's "use when" /
  "trigger when" clause, SKILL.md and skill.yaml texts): when a
  query covers a skill's trigger phrase, that skill's name tokens
  join the query. `SKILL_CATALOG_NO_EXPAND=1` disables expansion
  (the battery's A/B control).
- Present the nominations to the decision-maker as candidates with
  their census metadata. Loading the winner is a separate act
  through the normal skill path; this skill's job ends at the
  nomination. **Load the winner's head first** (`head_path`, or
  `skill-catalog head --name <skill>`): the head carries the
  contract and the opening section at ~¼ of the full text's cost;
  follow its index line to the full SKILL.md only when the task
  needs material past the first section.

By hand (dual usability): read `catalog/<scope>/_index.md`, pick the
unit whose Intent and Terms (starred terms are skill-name tokens) fit,
read only that shard file (`<unit>.md`), and nominate from its
entries. A second shard is justified only by an entry's `also in:`
link or a weak best candidate. The tool implements the same protocol
with entry-accurate routing over the sidecar; by-hand results
approximate the tool's.

## Regeneration

The dataset of record until gunsmith v1 lands is the fleet skills
audit manifest. Regenerate after any census refresh:

```sh
./target/release/skill-catalog generate \
  --manifest ~/workspace/fleet-skills-audit-20261208/SKILLS-MANIFEST.json \
  --out catalog --date <iso-date>
./target/release/skill-catalog gates \
  --catalog catalog \
  --manifest ~/workspace/fleet-skills-audit-20261208/SKILLS-MANIFEST.json \
  --battery tests/recall_battery.json
```

`generate` accepts any census export of the same shape (a gunsmith
census export is a drop-in replacement input). `gates` runs the
standing gates and exits non-zero on any failure:

1. **Recall battery** (`tests/recall_battery.json`, fixed): 24 task
   descriptions — half obvious matches, half near-miss confusable
   pairs. Every expected skill must land in the top 5, and in each
   near-miss pair the expected skill must outrank its confusable.
2. **Token cost**: estimated tokens (ceil(chars/4)) of everything a
   search reads (index + shards), measured across the battery.
   Current: mean ≈ 4.5k, max ≈ 7.8k, resident cost 0. The bounds in
   `src/gates.rs` are regression bounds at this design point.
3. **Bloch separation**: per-scope shard contents equal the census
   classification's scope sets, with zero overlap.
4. **Staleness (T2.1)**: a planted description change is flagged by
   the desc-hash predicate and an unmodified entry verifies fresh.
   The live stale count is reported, not gated — the catalog is a
   snapshot, and a stale nomination is surfaced by `search`, not
   hidden. The per-entry hash is exposed in the sidecar as
   `desc_hash` for gunsmith v1.1's `skill_verify` battery.
5. **Heads (T2.1)**: every census skill has a head artefact; the
   mean head (614 est. tokens) is cheaper than the mean full text
   (2,319); and at least half the battery's loads are fully served
   by their heads (vocabulary coverage ≥ 0.80; achieved 15/24).

## Honest limits

- Bag-of-words scoring: a skill whose census description lacks the
  task's vocabulary will under-rank (the catalog inherits description
  quality from the census; it does not repair it). The battery's
  near-miss pairs are the standing evidence of where the line sits.
- The catalog is a snapshot. A skill created after the census is not
  in it until regeneration (e.g. `local-census-reconcile` postdates
  the 2026-12-08 audit manifest and is absent from this generation).
  A skill *edited* after generation is caught per-nomination by the
  `stale` flag.
- A head is a load decision + a start, not the skill: ~⅓ of battery
  loads needed vocabulary past the head. When in doubt, go deeper —
  the head's index names exactly what is there.
- Scores are comparable within one search, not across searches.
