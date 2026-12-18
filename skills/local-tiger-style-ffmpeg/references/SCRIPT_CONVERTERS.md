# Tiger Style FFmpeg — Script Converters: Contract, Result, Delivery, Plan, Census

Detail for `TIGER_STYLE_FFMPEG.md` §§22–26: full field lists, row kinds,
and exit semantics behind the main document's rules. Open when building
or reviewing a script converter, its `--contract` output, structured
result, delivery profile, plan mode, or capability census.

## 22. The Machine-Readable Contract (SPEC)

Sections 22–26 adapt disciplines from kajisho5/ffmpeg-skill (MIT;
attribution and the exact adaptation list in
[UPSTREAM.md](UPSTREAM.md)), re-implemented in estate form. The
estate's converters were named functions with contract *comments*;
comments cannot be consumed by another tool, checked by a test, or
diffed in review. A converter that ships as a script therefore
carries a **machine-readable contract**, under the SPEC rule
(Self-Producing Execution Contract):

- **The input schema is derived from the implementation, never
  hand-maintained beside it.** A script converter MUST be able to
  print its contract (`--contract --json`) with `input_schema`
  generated at runtime from the same parser that parses its CLI —
  the argparse object in Python, the option table/constants that
  build the argv array in Bash. A schema file edited separately
  from the parser is a defect by construction: it *will* drift,
  silently, and a drifted schema is worse than none because other
  tools trust it.
- **What the parser cannot express is a named, hand-authored
  table** — and only that: `role` (analysis / execution /
  verification), `capabilities` (the FFmpeg components the
  converter always needs, and the ones needed only for a flag or
  input class), `verification` (the checks that run on the output,
  §23), `mutates_input` (always `false` for estate converters),
  and the converter's stability/version. The split is the point:
  everything mechanical is derived; everything judgemental is
  declared in one place.
- **Drift is tested, not hoped away.** A converter's suite (§18)
  includes a check that the emitted schema's flag set equals the
  parser's flag set — trivially true when the schema is derived,
  which is exactly why derivation is the rule: the test then guards
  the *mechanism* (a hand-edited schema sneaking back in), not a
  snapshot.
- **Bash converters** that are functions inside a larger wrapper
  (not standalone scripts) carry the contract as the structured
  header comment of §21 *plus* the §23 result line; the moment a
  converter is consumed by another tool or pipeline stage, it
  graduates to a script with a derived `--contract`.

Reference implementation: `scripts/delivery-check.py --contract
--json` derives its schema from its live argparse parser.

## 23. Verify-After-Edit: The Structured Result

Section 3 already requires the post-probe; this section fixes the
*shape* of the evidence so pipelines can consume it without parsing
prose. A script converter's run produces a structured result
(JSON with `--json`, or the §21 result line for bash converters)
carrying:

- `status` — `passed` / `failed`; a partial result is `failed`
  with the shortfall named, never a third label.
- `output` — the file written (or, for a verification tool, the
  file checked).
- `commands` — the argv arrays actually run, in order (the run
  record of §3, machine-readable).
- `probe` — the post-probe summary of the output (streams, codec,
  dimensions, pix_fmt, duration).
- `output_identity` — `{size, mtime_ns}` of the output as written,
  so a later stage can confirm the file it is holding is the file
  the run reported (`--expect-identity` thinking: identity is
  checked, not assumed from the path).
- `checks` / `verified` — the verification steps that ran on the
  output (post-probe against contract, delivery check §24, visual
  look where the picture changed) and their aggregate verdict.
  Each converter's contract (§22) names its `verification` steps;
  a run that skipped one has not verified, whatever its exit code.
- On failure, `error: {kind, reason, message}` — `kind` from a
  small stable set (`input`, `ffmpeg`, `output`, `missing_tool`,
  `timeout`, `verification`, `interrupted`), `reason` a stable
  code a caller can branch on (`output_exists`,
  `plan_inputs_changed`, `probe_failed`, …), `message` the human
  sentence. Warnings and fallbacks the run decided on its own are
  recorded as diagnostics, not buried in stderr.

Exit code 0 remains necessary, not sufficient (§15): the result
document is the success claim, and it is only as good as the
verification steps it names.

## 24. Delivery Checks

Measurement (§13) says what a file *is*; a delivery check says
whether what it is *ships*. `delivery-check@1` compares a finished
file against a **named delivery profile** from one delivery table
(the profiles are data, shared by every checker and exporter that
names the target — a profile edited in one place only):

- **Rows, not vibes.** Every profile fact is a row: measured value,
  expected value, status `PASS` / `WARN` / `FAIL`, and — for every
  non-PASS row — the fix, naming the converter that repairs it.
  Rows are `format` (measurable format facts: codec, pix_fmt,
  colour tags, dimensions, fps, audio layout, loudness, true peak)
  or `judgement` (a policy bound, e.g. a caller's own duration or
  size limit: a breach is WARN unless the caller stated the limit
  as theirs, then FAIL).
- **Fail-closed.** A required fact that cannot be measured (probe
  failure, missing stream, loudness unmeasurable) is a FAIL row,
  never a skipped row. A checker that passes what it could not
  measure is a rubber stamp.
- **Colour tags are facts.** An untagged or wrongly tagged file
  FAILs the colour rows: "the pixels looked right" is not a
  delivery state (§7).
- **The check is part of the deliverable's record.** A file with a
  named profile is not done until its check result is filed with
  the run record; the checker's own output is the §23 structured
  result, so verdict packs and publish lanes consume it directly.
- Profiles of record ship in the reference implementation
  (`scripts/delivery-check.py`): `youtube`, `vertical-short`,
  `podcast-audio`. New targets are added as table rows, never as
  flags scattered through converters.

The positive control is §18's wrong-delivery-shape case: the gate
is only real if a wrong-codec / wrong-aspect / wrong-loudness file
trips it by name.

## 25. Plan Before Encode, and Source Protection

Two upstream disciplines that cost nothing and prevent the two
classic agent accidents — the wrong encode discovered afterwards,
and the destroyed source.

- **Plan mode.** Every converter SHOULD support a plan mode
  (`--plan FILE`, or `--dry-run` for a print-only plan) that emits
  the full argv it *would* run and writes nothing: no output file,
  no encode. The plan is the review surface for long or destructive
  jobs — a human or a second agent reads the command before the
  machine spends the time.
- **Fingerprinted plans.** A saved plan records each input's
  SHA-256. Executing a plan (`--execute-plan`) re-hashes the
  inputs first and **refuses when any fingerprint differs**
  (`plan_inputs_changed`): a plan is a decision about *those*
  bytes, and silently applying it to different bytes is how a
  reviewed command becomes an unreviewed one.
- **Source protection.** A converter MUST refuse a destination
  that resolves to any of its declared inputs. Outputs are new
  files; replacing an existing output requires an explicit
  `--overwrite` consent flag, never a default `-y` habit (§15's
  overwrite rule, enforced at argument time instead of remembered
  at review time). Inputs are hashed before and after in the
  converter's suite (§18) to prove the refusal held.

Reference implementation: `scripts/reframe.sh` (plan, fingerprint
refusal, destination protection, post-probe before commit).

## 26. Capability Census: Three States

Section 2 probes the machine per job; this section fixes the
*semantics* of the answer. Each converter's contract (§22) declares
its `capabilities` — encoders, filters, bitstream filters, external
binaries. Before a converter's run is trusted on a machine, its
declared set is resolved against that machine's build
(`ffmpeg -encoders` / `-decoders` / `-filters` / `-bsfs` listings):

- **Three states, exactly:** `available`, `missing`, `unknown`.
- **Unknown is not missing, and never available.** When a listing
  cannot be read (the census command fails, the layout is
  unparseable), the affected capabilities are `unknown`. A failed
  detection is not a pass, and an unproven capability is not
  reported absent either — both errors send the next agent down a
  wrong path.
- **Per-converter usable answer.** The census reports one verdict
  per converter (`usable: yes/no` + the missing list + the fix),
  not just a global OK: a build without `subtitles` is fine for
  extraction converters and unusable for caption work, and the
  census says which, per converter, before the job fails inside
  ffmpeg.
- **Exit semantics:** 0 = every required capability available;
  1 = something required proven missing; 2 = nothing proven
  missing but something required unknown. The distinction between
  1 and 2 is the difference between "install X" and "go and look".

GPU encoders reported by a census prove the *build* carries them,
not that this machine's driver will accept a job — that needs a
real encode, and the census never claims it (§2's hardware rule).
