# Move-library format (`motion-library/1`)

The estate move-library data model. A library is one JSON
document; a **move** is the unit — a named, measured, job-tagged
piece of motion distilled from a studied reference, carrying its
provenance in full. The checker (`scripts/move-library-check`)
validates a library against this document; the two are versioned
together and neither drifts without the other.

Design rules, before the fields:

- **A move is measured or it is not a move.** Impressions go in
  the breakdown record (atlas §6), not in the library. Every move
  carries at least one measurement taken with a named instrument,
  and a visual read is labelled `visual-read`, never dressed as a
  measurement (the atlas E4 discipline, applied to libraries).
- **Provenance is complete or the move is refused.** The library
  is analysis material: no reference frame, clip, or pixel ships
  from it (D-1397), and every move can be traced back to the
  exact source window it was studied from and the record that
  studied it.
- **Vocabulary is closed.** Families, uses, principles, and
  remix operators are the canonical sets in `TAXONOMY.md`. A
  genuinely new family is a taxonomy amendment (edit
  `TAXONOMY.md` + the checker's set in the same act), never a
  free-text improvisation in one library.
- **Counts are exact.** A library states its move count by
  containing the moves; consumers count the array, never a
  header claim.

## Document shape

```json
{
  "format": "motion-library/1",
  "library": "<slug naming the library>",
  "moves": [ <move>, ... ]
}
```

- `format` — required, exactly `motion-library/1`.
- `library` — a slug naming the library (e.g. a programme or
  corpus name). Informational; the checker does not gate on it.
- `moves` — required array, 1..=4096 entries.

## Move shape

```json
{
  "id": "loop-closure-bookend",
  "name": "Loop-closure bookend (wrap step zero)",
  "family": "bookend",
  "uses": ["explainer", "end-card"],
  "jobs": ["close-the-loop", "carry-idle"],
  "principles": ["continuity", "rhythm"],
  "measured": {
    "period_s": {"value": 3.0, "unit": "s",
                 "method": "<instrument + how the number was taken>",
                 "basis": "measured"}
  },
  "provenance": {
    "kind": "clip",
    "locator": "<URL, source path, or intake record path>",
    "window": "whole",
    "studied_on": "2026-12-01",
    "study_record": "<path to the breakdown / atlas record>",
    "rights": "analysis-only"
  },
  "spirit": "<the one element that must survive recombination>",
  "remix": [{"operator": "constrain", "note": "<what was changed>"}]
}
```

### Fields

- `id` — required slug (lowercase kebab, ≤64 chars), unique in
  the library. The id is how beats and records cite the move.
- `name` — required display name, ≤200 chars.
- `family` — required, one of the 45 family ids in
  `TAXONOMY.md`. Unknown family → refused (`unknown-family`).
- `uses` — required, 1..=64 entries from the use set (`hook`,
  `feature`, `explainer`, `social-proof`, `end-card`): the jobs
  the move was *measured doing* in its source, not every use it
  might serve.
- `jobs` — required, 1..=64 free slug tags naming the job the
  move does (`close-the-loop`, `delay-the-reveal`,
  `prove-the-output`). Free vocabulary, slug shape enforced;
  keep tags functional, not decorative.
- `principles` — required, 1..=64 entries from the principle
  set in `TAXONOMY.md`. Name the principles the move was
  measured exhibiting; two is the working norm.
- `measured` — required object, ≥1 entry, and ≥1 entry with
  `basis: "measured"`. Each entry is
  `{value, unit, method, basis}`:
  - `value` — a finite number. No strings, no nulls: a quantity
    that was not taken numerically is a visual read in the
    breakdown record, not a measurement entry.
  - `unit` — the unit of record (`s`, `frames`, `cuts/10s`,
    `LUFS`, `fraction ...`). Counts are stated in the unit the
    instrument produced.
  - `method` — the instrument and procedure that produced the
    number (e.g. `atlas measure.py frame-diff autocorrelation`,
    `ffmpeg scene>0.25`, `librosa onsets vs scene cuts`). A
    number without its method is an assertion.
  - `basis` — `measured` or `visual-read`. A move whose entries
    are all `visual-read` is refused (`unmeasured-move`): the
    library's floor is one real measurement per move.
  - Keys are the known instrument keys — `duration_s`,
    `span_frames`, `period_s`, `cuts_per_10s`, `hold_frames`,
    `loudness_lufs`, `mean_luma`, `tempo_bpm`,
    `onset_sync_frac`, `onset_sync_chance_frac`,
    `ease_overshoot_frac`, `scale_factor` — or an extension key
    prefixed `x_`. An unknown unprefixed key is refused
    (`unmeasured-move`): a typo in a known key must not pass
    silently as an extension. An onset-sync figure is always
    cited beside its chance baseline (`onset_sync_chance_frac`)
    — the atlas's named-disagreement discipline, in data form.
- `provenance` — required object; any missing or empty field is
  refused (`missing-provenance`), with the field named:
  - `kind` — `film` (a published film/video), `clip` (a clip in
    an estate study tree), or `intake-frames` (frames held under
    an intake record).
  - `locator` — where the source lives: URL for a film, path
    for a clip or intake record.
  - `window` — the span studied: `whole`, or a time range
    (`12.5-50s`, `0-12.5s`). A move claims only its window.
  - `studied_on` — `YYYY-MM-DD`, the date of the study.
  - `study_record` — path to the breakdown/atlas record that
    carries the study (the evidence behind the measurements).
  - `rights` — exactly `analysis-only`. The library holds no
    other rights class; a source that cannot be held as
    analysis material does not enter the library.
  - `sha256` — required iff `kind` is `intake-frames`: the
    64-lowercase-hex SHA-256 of the intake copy, per the
    animate-a-character intake pattern (the copy is the
    reference of record, verified against its source chain).
- `spirit` — required, one line: the element that must survive
  recombination (the atlas spirit-spec discipline). A move
  without a spirit has not been understood, only measured.
- `remix` — optional array of `{operator, note}`: the remix
  operators already applied to derive this move from an earlier
  one, with what changed. `operator` is one of the 8 ids in
  `TAXONOMY.md`; an unknown operator is refused
  (`unknown-operator`).

## Checker contract

`scripts/move-library-check check FILE` — exit 0 `verdict=VALID
moves=N`; exit 1 with one `DEFECT move=<id> class=<class>
detail=<...>` line per defect and a `verdict=INVALID` summary;
exit 2 for usage/IO/parse failures (no validation was possible).
Defect classes: `bad-format`, `malformed-move`,
`duplicate-move-id`, `unknown-family`, `unknown-use`,
`unknown-principle`, `unknown-operator`, `unmeasured-move`,
`missing-provenance`. Bounds: file ≤16 MiB, ≤4096 moves, JSON
nesting ≤64, list fields ≤64 entries; duplicate JSON object keys
are a parse error, never last-wins.

Seed example: `examples/library.json` (3 moves) validates clean
and doubles as the checker's standing fixture.
