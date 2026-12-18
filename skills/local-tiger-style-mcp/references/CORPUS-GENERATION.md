# Corpus Generation — Codified Practices for Asset-Producing Tools

The estate's local models now author substantial corpuses of
SFW and NSFW assets (art, animation, effects, records) across
mediums. The practices below were proved — several by failure —
in the 2026-11-03 content-factory builds and the mcp-codify
pass that audited them. They bind any MCP tool, pipe, or skill
that writes asset records, in either lane. Skill-first: most
live as gate scripts + skill text; a practice moves into a
server's tool surface only where a gate must be enforced
mechanically at write time.

## 1. Asset metadata is law, checked at write time (D-865)

Every asset sidecar carries, from birth:

- `status` — `candidate` at birth. Promotion to `keeper` (or
  `rejected`) happens only through the keeper gate and the
  record carries `status_gate_ref` naming the ruling, plus an
  auditable `status_history`. There is no bulk-promotion path.
- `made_by` — three layers: the roster **name**, its
  **category**, and the underlying **model id + weights
  SHA-256**. The roster is the girl-name table of record
  (Aria/audio, Clara/code, Freya/fast, Iris/image,
  Mira/multimodal, Opal/operator, Sylvia/structured,
  Tessa/tools, Vera/video). A model with no roster name never
  generates into the databases; a record naming one is refused
  (`made_by_unnamed`).
- `seed`, `pipe`, `pipe_run`, `record_hash` (the frozen record
  the asset was emitted from), `format`, and the lane stamp.

Reference enforcement: `asset_record_check.py` in lumen's
`scripts/pipes/` (`stamp` mode). Any MCP tool that writes an
asset record MUST run the equivalent check server-side before
the write, not after.

## 2. Lane stamp + typed, pre-mutation refusal

Every record a pipe or tool writes is lane-stamped at birth
(`lane`, `origin_lane`, `content_label`). Intake refuses,
before any mutation:

- `lane_unclassified` — no label, an unreadable record, or a
  non-object. Unclassified defaults to the NSFW side, fail
  closed.
- `lane_mismatch` — a label the receiving lane refuses.

Pre-mutation includes *checks*: a genesis pin is compared
before the variant table is written, so a refused run leaves
no artifact a downstream step could consume by mistake.
Refusals are typed JSON with a stable code, never a traceback,
never a silent clamp.

## 3. Seeded generation is genesis-pinned

Seeded corpus generation (enemy families, variant tables,
floor genesis) computes its output twice (double-bake), hashes
the canonical form, and pins the hash in a record a later run
is checked against (`genesis_mismatch` on divergence). Same
seed + same record → byte-identical output, across processes.
Out-of-range requests are refused at freeze, never clamped.

## 4. The flash gate is a callable check, and NaN never reaches it

Any tool emitting animation or effects runs the photosafety
flash gate as a mechanical check, not a judgement call: the
full-field luminance track sampled at 120 Hz, a flash = a pair
of opposing extrema swings at or over the format's swing
threshold (80 milli in `lumen-fx/1`; 0.08 in `effect-timeline/1`),
capped at **3 flashes/second**, plus the declared
no-inversion rule. Reference checks: `fx_eval.py` (SFW lane),
the `fxline` crate's `gate` module (NTRanch lane).

Non-finite values are refused at validation, before the gate:
every comparison against NaN is false, so a NaN luminance key
reads as a flash rate of zero — a silent PASS through a safety
gate. (Found by adversarial probe, mcp-codify 2026-11-03;
fixed in fxline's `Curve::validate`.)

## 5. Visual gates probe layering, not only parameters

A parameter sweep proves each parameter moves pixels inside
its bound region. It cannot see **layering**: the puppet
evaluator paints descending zsort (smallest = frontmost), and
the first outfit sweep passed with the cloak in front of the
body. Every visual gate therefore pairs its sweep with
centre-pixel / layering probes that assert what covers what.
A sweep alone is not evidence about composition.

## 6. Keeper-chain completeness (art bible §1.1)

An asset without a complete keeper chain is not a keeper,
whatever it looks like. The chain is data: `asset_id`, `game`,
`kind`, `record_id`, `canon_refs` (ids + hashes), verbatim
`prompt_pos`/`prompt_neg`, `model` (filename, weights hash,
sampler, steps, cfg, size), `conditioning`, `seed`,
`finish_ops` (ordered, named, deterministic), the asset's
`sha256`, and `verdict` — a keeper verdict names its ruling
source. Reference enforcement: `asset_record_check.py`
(`chain` mode, with `--asset` byte verification).

## 7. Lesson context is loaded, versioned, and recorded (D-871, OPST)

Generation runs load Keeper Lesson packs as privileged
teacher **context** — topic descriptors + annotated keeper
exemplars — under the OPST shape: context at generation time,
never SFT targets, never training data, never a reward. The
pack is versioned (MATE ladder: lessons are cards; retraining
is the last resort and stays B3-gated). A run that consumed a
pack records `lessons: {pack, version}` in every asset
sidecar it writes, so a corpus can be audited for which
teaching produced it. Lessons jump-start candidates; the
Owner's eye remains the only keeper gate.

## 8. Malformed input and bounded work are format properties

Local models author the records. Missing fields, zero or
empty weights, float seeds silently truncated by coercion,
division by a zero period or lifetime — these are the normal
case, and each one was a live crash (traceback, exit 1) in the
first pipe builds. The rules:

- Validate structure before computing; every malformed shape
  is a typed refusal with a stable code.
- A verifier never crashes: structural anomalies are REVIEW
  reasons (D-713: unverifiable is a state, not a verdict).
- Every count a record can name carries a bound — variants,
  duration steps, emitters, per-tick counts, total
  particle-steps — and oversized is refused, never run. A
  data file must not be able to exhaust the host.

## 9. Probing modern-era servers: the `_meta` handshake

Fleet servers speak the modern protocol era only
(2026-07-28). In this era the classic `initialize` request
shape is refused, and a legacy-shaped probe reports a healthy
server as failed — the fleet currency programme's own gate
probe recorded `PROBE_FAILED` for a periscope build that was
serving correctly. Requests carry per-request metadata:

```json
{"jsonrpc": "2.0", "id": 1, "method": "tools/list",
 "params": {"_meta": {
   "io.modelcontextprotocol/protocolVersion": "2026-07-28",
   "io.modelcontextprotocol/clientCapabilities": {},
   "io.modelcontextprotocol/clientInfo":
     {"name": "<probe>", "version": "<x.y>"}}}}
```

A probe that does not speak the era proves nothing about the
server. Record probe failures against the probe first.
