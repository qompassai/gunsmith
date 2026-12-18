---
name: local-gate-stack-conformance
description: "Prevent the registration-without-gates defect class: a member's job/finetune track registering outputs that were hashed but never artefact-scanned, with serving eligibility written as a constant or not computed at all, zero-gate jobs registering as eligible or bare, and a FAIL behavioural verdict registering with only a prose warning. Carries the four-leg audit procedure for censusing ANY member's registration paths against the Adapter gate stack, and the gate_stack_conformance Rust battery (named cases, fail-first proof obligation) that members adopt into their own suites. Use when auditing a member that registers artefacts, when a member gains a NEW track, or when accepting a registration-path change."
metadata:
  content_label: sfw
---

# Gate-Stack Conformance

## Purpose

One job: make the Adapter gate stack (AGENTS.md) *checked*, not just
stated, at every registration path in the fleet. The law says an
adapter the estate makes passes four legs before it is served —
(1) the intake artefact gates run over the adapter itself,
(2) a base-digest pin, (3) a pre-registered behavioural battery whose
absence reads as UNGATED, (4) a derived card. Legs 1–3 live or die at
one place in each member: the code path that writes a registry entry.
This skill is how that path gets audited, and the battery that keeps
it audited.

## The defect class

**Registration without gates.** A track produces an artefact, hashes
it, and registers it — without the artefact ever being scanned,
without eligibility being computed from the gates that ran (or
didn't), and sometimes without any eligibility concept at all.

Two specimens, both found firsthand on 2026-12-08:

- **netorare 0.3.0, finetune/LoRA track** (`jobs.rs` @ `6e8f532`):
  outputs discovered by hash + size only; declared gates optional;
  the registry entry writes `"serving_eligible": true` **as a
  constant** — a job declaring zero gates registers its outputs as
  serving-eligible. No `artefact_verify` exists, so nothing
  re-checks a registered artefact afterwards. Its own abliteration
  track, in the same binary, computes eligibility from its verdict
  correctly — the finetune track is the outlier.
- **twilight 0.2.0** (`jobs.rs` / `server.rs` @ `aa4f974`): the
  finetune track's `ArtefactRecord` carries **no eligibility fields
  at all** — registration itself is the only signal — and
  `validate_spec` accepts an empty gates vec, so a zero-gate job
  registers bare. Its abliteration track computes a behavioural
  verdict and then **registers unconditionally**: a FAIL verdict's
  only consequence is a prose warning string in the response. (Its
  registry does have a real `verify` — leg 2's second half was
  present while legs 1 and 3 were missing.)

**The class's signature: the defect lives in a second track.** In
netorare the compliant track was abliteration and the defective one
finetune; in twilight the finetune track at least blocked on a FAIL
gate while the abliteration track registered through one. An audit
that reads only the flagship track will certify the member and miss
the defect. Hence the standing rule below.

## Standing rules

1. **Every registration path is audited, per track.** A member with
   three tracks has three registration paths; each gets the four-leg
   audit and its own battery adapter.
2. **A NEW track in an existing member re-triggers the audit** —
   the full procedure below, plus battery adoption for the new
   track's registration path — before the track's first release.
   A new member triggers it at intake. A change to an existing
   registration path re-runs the battery (it is in the member's own
   suite by then; see Adoption).
3. **Fail-first is the proof obligation.** A conformance claim is
   evidence only if the battery has been *seen to fail* against the
   pre-fix path (or the battery's pre-fix specimens) and the failures
   are recorded. A battery adopted green-on-first-run, against code
   never shown defective, proves nothing.

## The four-leg audit procedure

Census a member's registration paths from source. Use ripgrep; the
shapes below are the ones the 2026-12-08 censuses actually used.

**Step 0 — enumerate the paths.** Find every registry write:

```sh
rg -n 'register(_artefact)?\s*\(' src/
rg -n 'registry::register|register_artefact' src/
```

Each call site is one registration path. Name its track. If a track
produces artefacts and has no call site, it registers through
another track's path — name that too.

**Leg 1 — is the output scanned, or only hashed?** For each path,
walk from artefact production to the register call and look for a
scan of the *output* (intake scans of the *base* do not count):

```sh
rg -n 'scan_output|gguf-radar|model_gate|model-gate|ingest::ingest' src/
rg -n 'sha256_file|tree_hash|discover_outputs' src/   # hash-only discovery is the smell
```

Defect shape: the output is hashed (`sha256`, size) and the next
thing that happens to it is registration. Also check the scan's
failure semantics where a scan exists: FAIL and SUSPICIOUS must
block registration, and a gate that cannot run must fail closed,
never skip silently.

**Leg 2 — the pin, and re-verification.** The registration must
record the base digest the artefact was built against and refuse a
presented digest that differs from the pin; and a verify surface
must recompute the chain after registration:

```sh
rg -n 'base_sha256|base_pin|BaseRef' src/
rg -n 'artefact_verify|fn verify' src/
```

Defect shapes: the recorded digest is whatever the caller presented,
never compared; or no verify exists at all (netorare 0.3.0 — the
registry tool could list but not verify).

**Leg 3 — eligibility is computed, from gates that ran.** Find every
eligibility write and every spec validation:

```sh
rg -n 'serving_eligible' src/
rg -n 'fn validate_spec|KNOWN_GATES|spec\.gates' src/
```

Defect shapes, in order of subtlety: (a) `"serving_eligible": true`
as a **literal** at a write site — the constant shape; (b) no
eligibility field exists at all — registration is the only signal,
the bare shape; (c) eligibility exists but a zero-gate job can reach
it — check `validate_spec`-shape functions for the empty-vec case:
a name-check loop over `spec.gates` that never executes when the
vec is empty is acceptance by silence; (d) a track that computes
its own verdicts (abliteration's behavioural gate is the specimen)
registers without consulting them — look for the verdict's only
consequence being a string:

```sh
rg -n 'warning' src/   # near a register call: a verdict whose consequence is prose
```

The conforming shape: eligibility is a computed value (a pure helper
over gate verdicts + scan state is the fleet pattern), zero declared
gates yields UNGATED with a reason naming leg 3, a FAIL verdict
yields ineligibility or refusal — never a warning alone.

**Leg 4 — the derived card** is gunsmith's surface (`card_verify`),
not this audit's; note the registry fields a derived card would be
generated from (base pin, scan verdicts, gate verdicts, eligibility)
and whether the registration records them all.

Record per path: leg × verdict (present / half / missing) with the
file and line evidence, exactly as the two specimen records do.

## The battery

Home: `~/workspace/gate-stack-conformance-20261208/battery/` — a
zero-dependency Rust crate (`gate_stack_conformance`), pinned
nightly-2026-10-30, `#![forbid(unsafe_code)]`. It encodes the class
as six named cases over a `RegistrationSubject` seam, plus a
clean-path control:

| case | leg | the law |
|---|---|---|
| `clean-path` | control | a fully clean attempt registers serving-eligible |
| `unscanned-output` | 1 | a model output with no scan on record cannot register as eligible (or bare) |
| `scan-fail-blocks` | 1 | a scan FAIL — and a SUSPICIOUS — refuses registration |
| `zero-gate-ungated` | 3 | zero declared gates registers UNGATED with a reason |
| `fail-verdict-ineligible` | 3 | a FAIL behavioural verdict cannot produce eligibility, whatever the other gates say |
| `verify-then-tamper` | 2 | a verified artefact, modified, is caught on re-verification |
| `base-pin-mismatch` | 2 | registration against a digest differing from the pin is refused |

Run the specimen matrix (the fail-first proof, kept executable):

```sh
cd ~/workspace/gate-stack-conformance-20261208/battery
cargo run --release --locked   # prints BATTERY SOUND, exit 0
cargo test  --workspace --locked
```

`BATTERY SOUND` means: the three cured-design subjects pass every
case, and the three pre-fix extractions (netorare finetune, twilight
finetune, twilight abliteration — faithful extractions of the cited
commits, in `src/specimens.rs`) fail exactly the defect cases their
censuses documented. If the matrix drifts from the records, the run
is UNSOUND and says so per row.

### Adoption by a member

Zero new *runtime* dependencies — the battery is a dev-dependency,
or vendored. The template at `battery/template/tests/gate_stack_conformance.rs`
carries the full instructions; in outline:

1. Add the battery as a `[dev-dependencies]` path dependency.
2. Copy the template into the member's `tests/`.
3. Replace its placeholder factory with an adapter over the member's
   **real** registration path (scan step → eligibility → registry
   write → verify), in the member's existing fixture style.
4. Run it against the member's pre-fix path first and record the
   failures (standing rule 3); then against the cured path, green.
5. A new track repeats steps 2–4 with its own adapter.

## Scope and limits

- The battery tests registration *policy* at the decision boundary:
  scan state, gate verdicts, pin agreement, re-verification. It does
  not run trainers or gate binaries; a member's own suite still owns
  those integrations.
- Leg 4 (derived adapter cards) is enforced by gunsmith's
  `card_verify`, not by this battery.
- Leg 3's confirmation-split half (a served-model battery runner)
  remains a named remainder in both specimen builds; this battery
  enforces the registration-side discipline, which is where the
  defect class lives.
- Sentinel pair: the battery's harness has no verifier-hidden
  injection point — the standing environmental shortfall, recorded
  wherever the battery's results are cited, never fabricated.
