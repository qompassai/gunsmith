# gunsmith-skills

The public catalogue of the **gunsmith** skill registry (Qompass AI),
exported for the skills.sh / `npx skills` ecosystem.

> **Generated — do not edit.** Every file in this repository is
> rendered from the gunsmith registry-of-record (its skill record
> store and registry export, format `qompass-skill-index/2`) by the
> registry's export generator, distributed as a Nix flake.
> Regeneration from the same registry state is byte-stable.
> Corrections belong in the registry, not in this tree.

## Catalogue condition (as exported)

- Records in the registry store: 470 (all SFW; the
  registry's NSFW twin never syndicates publicly).
- Skills in this export: 440.
- Records withheld by the registry's admission bar: 30
  (held at `recorded` state — format gate not passed or no readable
  source tree; the bar withholds, it does not delete).
- Forms withheld at syndication (no assembled SKILL.md): 0.
- Lifecycle states in this export: validated: 440.
- Signature state (OMS): absent. No skill in this
  export is signed yet: the registry's estate root ceremony has not
  been run and pilot signing has not been applied to this
  population, so no entry claims a signature. Per-entry state is
  carried in `index.json` and `llms-state.txt`.
- Benchmark state: none. Where a skill's
  `BENCHMARK.md` says UNMEASURED, that is the true state, not a
  placeholder.
- Eval datasets: absent for every entry in this export
  (per-entry detail in `index.json`).

Listing in this catalogue is a statement of registry state, not a
claim of signed or benchmarked status.

## Layout

- `skills/<name>/` — the assembled published form of each skill:
  `SKILL.md`, its registry card (`skill-card.md`), `BENCHMARK.md`,
  `LICENSE` and `PROVENANCE.md` where the source tree carries them,
  plus the skill's own files.
- `skills.sh.json` — the skills.sh grouping view (names only;
  groupings use the registry's pre-spine generation categories).
- `versions.json` — per-skill content digests. Under the
  registry's version ruling, a skill's version is its canonical
  content digest: SHA-256 over the sorted file manifest of its
  published form.
- `index.json` / `snapshot.json` / `cards/` / `llms-state.txt` —
  the registry export itself (`qompass-skill-index/2`), carried
  byte-identical.

## Licence and provenance

Each skill carries its own licence and provenance in its
directory (`LICENSE`, `PROVENANCE.md`) and in its registry card
under `cards/`. No licence is asserted for the catalogue as a
whole beyond what each skill states for itself.
