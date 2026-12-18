---
name: local-python-to-rust-porting
description: >-
  Port a Python app to Tiger Style Rust, estate shape: fathom census
  first (census_python_app / census_combined_app — .pyc inventory,
  module graph, distribution metadata, entry points,
  Flask/FastAPI/Django route literals); framework semantics from
  Python frameworks tracker; per-module port into wannier cell
  (framework-free core + pinned surface crate, edition 2024,
  workspace.package inheritance) via phlow planner/coder/reviewer
  loop; oracle differential vs original. Python idiom mapping;
  framework mapping (Flask, FastAPI, Django, Celery, Click/Typer,
  Pydantic, SQLAlchemy, pytest); Tiger Style contract checklist;
  failure modes: silent semantic drift, transliteration without
  behaviour, dependency substitution without crates.io availability
  check. Use: porting/rewriting/reviewing such a port (app, service,
  CLI, library) to Rust. Trigger keywords: python to rust, port
  python, flask rust, fastapi rust, django rust, census_python_app,
  oracle differential, wannier cell port.
metadata:
  origin_lane: porting-skills-20261215
  content_label: sfw
license: Apache-2.0
---

# Python → Rust porting — census first, behaviour first

One job: move a Python application into Rust without losing what
the Python application *does*. The port is not a translation of
its text; it is a re-implementation of its measured behaviour in
the estate shape — a framework-free core crate holding the domain
logic and its typed errors, and one surface crate that alone
touches the framework, the runtime, and the outside world — proven
against the original by an oracle differential, module by module.

Source: estate-original. This skill is estate-authored method,
not an adaptation of any external text; no external code or prose
is copied. Adaptation basis: estate-original. Inputs of record:
the fathom Python/JS RE census record
(`~/workspace/fathom-pyjs-re-20261215/RECORD.md` — its capability
findings scope the census stage below and the limits the port
must respect), the Python frameworks tracker
(`~/workspace/python-frameworks-wannier-20261215/TRACKER.md` —
source-framework semantics), and the estate target shapes carried
by the sibling framework skills `local-axum`, `local-actix`, and
`local-clap`. Lane record of record:
`~/workspace/porting-skills-20261215/RECORD.md`.

Attribution: estate-original work by the porting-skills lane;
fathom, phlow, and wannier are estate tools named as the
pipeline's instruments, not external sources.

## References index

Load this body first; open references on demand.

- `references/mapping-tables.md` — the full Python→Rust idiom
  mapping tables: values and collections, control flow and
  errors, object model, concurrency, standard-library hot spots,
  and the per-framework mapping (Flask / FastAPI / Django /
  Celery / Click·Typer / Pydantic / SQLAlchemy / pytest).
- `references/framework-semantics.md` — what each major source
  framework actually guarantees (routing, validation, ORM,
  task, and CLI semantics from the Python frameworks tracker),
  stated as the behaviour the Rust port must reproduce — and the
  behaviours Python frameworks provide implicitly that Rust
  provides not at all unless the port adds them.

## The target shape (non-negotiable)

- **Core / surface split.** `crates/<name>-core` is
  framework-free: no web framework, no async runtime, no ORM, no
  CLI parser in its `[dependencies]` (mechanical grep gate, as in
  `local-axum`). Domain types, validation bounds, and the typed
  error enum live there and test without I/O. `crates/<name>-surface`
  alone pins the surface framework with an exact `=` requirement
  and owns routing, extractors/DTOs, the error-to-response
  mapping in exactly one place, and the bootstrap.
- **Wannier cell.** The port starts from a wannier cell /
  ardor scaffold of the matching kind (web service, CLI, TUI,
  dual-surface app), never from a blank `cargo new` layout; the
  cell's README decision tree decides the surface framework
  before any module is ported.
- **Edition 2024, workspace inheritance.** Every crate states
  `edition.workspace = true`, `version.workspace = true`,
  `license.workspace = true`; the values live once in
  `[workspace.package]` (`edition = "2024"`,
  `license = "Apache-2.0"`). Declare `rust-version` only when a
  real MSRV is known — a guessed MSRV is worse than none.
- **Pins.** Every substituted dependency is pinned `=<version>`
  in the surface (or the one crate that owns that contact),
  with the crates.io census citation (see Stage 3, step 0)
  recorded in the port record. `Cargo.lock` is committed and
  every gate runs `--locked`.

## The stage pipeline

### Stage 0 — Fathom census (no target code is executed)

Run the census before reading code for porting decisions.
Fathom's census is static and deterministic; target code is
never executed by the census tools.

1. `census_python_app` over the application root. Consume, in
   order: the `.pyc` inventory (magic, measured interpreter
   version with its basis, PEP 552 header facts, cache tag /
   optimisation level from the filename, source sibling, the
   code-object tree per file; per-file parse failures are rows,
   never fatal), the `.py` package census (dotted module names,
   `__init__`-aware; the in-tree module graph with relative
   imports resolved against the importing package; the external
   top-level import census as the complement — that complement
   is the port's dependency-substitution work list), the
   distribution metadata (`dist-info`/`egg-info` `METADATA`,
   `pyproject.toml` `[project]`) and entry points
   (`entry_points.txt`, `[project.scripts]`, `__main__.py`,
   `manage.py`), the requirements names, and the route literals
   for Flask, FastAPI, and Django shapes.
2. `inspect_python_artifact` for any single artefact the tree
   census flags (a lone `.pyc` with no source sibling, a
   PyInstaller archive — CArchive + PYZ census).
3. If the app ships a built JS frontend, also run
   `census_combined_app` and follow `local-js-to-rust-porting`
   for the frontend; the combined census's seam report (template
   references, shared static manifests, API routes joined after
   normalisation) is the contract list between the two ports.
4. Record the census's stated limits in the port record, because
   they bound what the census can prove: import and route scans
   are **lexical** — computed imports, dynamically registered
   routes, and routes assembled from variables are invisible to
   them; `setup.py` is inventoried, never parsed or executed;
   bytecode *instruction* decode is a named NOT-IMPLEMENTED wall
   in fathom — the census stops at the code-object tree, so a
   source-less `.pyc` module's *behaviour* is not recovered by
   the census and that module is named a porting blocker, not
   silently dropped.

Gate: a census artefact on disk, its unknowns named, and the
module inventory reconciled — every in-tree module is either
in the port plan or named out of scope with a reason.

### Stage 1 — Framework semantics

For each framework the census found, read its semantics in
`references/framework-semantics.md` (sourced from the Python
frameworks tracker) and write, per framework, the *guarantees
list*: the behaviours user code relies on that the framework
supplies implicitly. Examples that must appear explicitly:
Flask's request context and `g`, FastAPI's dependency-injection
and Pydantic validation order, Django's middleware order,
lazy querysets, and transaction defaults, Celery's retry /
acknowledgement semantics, Click's exit-code and help contract.
A guarantee with no named Rust home is a design task in
Stage 2, not a discovery in Stage 4.

### Stage 2 — Per-module port into a wannier cell

Port in dependency order over the census module graph (leaves
first), one module at a time, each module landing green before
the next starts:

0. **Dependency substitution, checked first.** For every
   external import the module needs, choose the Rust crate by
   census, not by memory: query the crates.io API for the exact
   crate name, record `max_stable_version` and `license`, and
   confirm the crate exists and is maintained before any code
   names it. A name that sounds right is not evidence — the
   estate has been bitten by plausible-but-absent crate names.
   No substitute found → the behaviour is written in the core
   crate (bounded, tested) or the module is blocked by name.
   Never substitute a crate for a Python package by name
   similarity alone; map by *behaviour* (see the tables).
1. State the module's contract in the core crate first:
   types, bounds, typed errors — then the implementation, then
   its tests (validation half / adversarial half).
2. Apply the idiom mapping tables (`references/mapping-tables.md`)
   as *behaviour* mappings: each Python idiom names the Rust
   shape **and** the semantic difference the port must close
   (see the drift list under Failure modes).
3. Surface contact (HTTP, CLI, DB, filesystem, clock, network)
   goes in the surface crate only; the core takes those as
   parameters or traits defined in the core.

### Stage 3 — The phlow loop

Each module (or coherent module cluster) runs the phlow
planner → coder → reviewer loop (`local-flow-agent`): the
planner states the module contract and the differential cases
it must pass; the coder ports; the reviewer checks the port
against this skill's contract checklist below and against the
Stage 1 guarantees list — not against the Python text. A
reviewer finding is cured in the module, never carried as a
"known limitation".

### Stage 4 — Oracle differential against the original app

The port is proven against the original, not against its own
tests:

1. Build a golden corpus *from the original*: run the original
   Python app (in its own environment — this is the one stage
   that executes it, under the estate's normal rules for
   running code) over a fixed input corpus: every route literal
   from the census, every CLI entry point, boundary values for
   every validated input, and the adversarial half (malformed,
   oversized, unicode-edge, empty, and ordering cases). Record
   request/response, stdout/stderr, exit code, and emitted
   files, hashed, as the oracle artefact.
2. Run the identical corpus against the Rust port and diff.
   Byte-identical where the contract is bytes (files, CLI
   output, JSON bodies modulo named key-ordering); semantic
   equality where the contract is values (parsed JSON, DB
   state), with every tolerated difference named in the port
   record *before* the run, never rationalised after it.
3. Any unexplained difference is a port defect. The differential
   is re-run whole after every cure; a partial re-run proves
   only the part it ran.
4. Numeric behaviour gets its own cases: Python `int` is
   arbitrary precision, `/` is true division, `%` follows the
   divisor's sign, float formatting (`repr`, f-strings) is not
   Rust's `{}` — each is a named drift class in the tables and
   each needs a corpus case, not an assumption.

Gate: differential report on disk, zero unexplained
differences, test counts stated (executed, > 0, reconciled
against the corpus size).

### Stage 5 — Close-out

Full gate in the cell: `cargo build --locked`,
`cargo test --locked`, clippy with warnings denied, the core
purity grep gate, and the port record updated (census artefact,
guarantees lists, substitution census, differential report).
The original tree is untouched throughout; the port record
names what was not ported and why.

## Tiger Style contract checklist (every module, every port)

- [ ] Contracts first: accepted/rejected inputs, trust boundary,
      max work / memory / output / time — all named, all bounded
      with named constants carrying units.
- [ ] Errors are a typed enum in the core; Python exceptions map
      to `Result` paths, never to `panic!`; no `unwrap()` /
      `expect()` on external data, I/O, locks, or subprocesses.
- [ ] Assertions only for facts a correct implementation already
      established; required mutation never inside an assertion.
- [ ] Bounded everything: no unbounded loops, retries, queues,
      channels, or collection growth inherited from a Python
      idiom that grew freely (`list.append` in a loop is a bound
      decision in Rust, stated, not implicit).
- [ ] Checked arithmetic where Python would have widened:
      `checked_add` / `checked_sub` / explicit widening to
      `i64`/`i128` at the boundary the Python `int` crossed.
- [ ] Ownership named for every allocation, handle, task, and
      subprocess; Python context managers map to RAII / `Drop`
      or to an explicit `close` contract — never to "GC will
      get it".
- [ ] No hidden behaviour: no global mutable state carried over
      from module-level Python singletons without a named owner
      in the core; no import-time side effects — Python runs code
      at import, Rust port states initialisation explicitly in
      the bootstrap.
- [ ] Tests: half validation, half adversarial; every test count
      reported from the run, never from the plan.

## Failure modes (named; a port exhibiting one is not done)

- **Silent semantic drift** — the Rust code compiles, the happy
  path matches, and a Python semantic quietly changed: integer
  division or modulo sign, dict ordering assumptions, string
  unicode segmentation (Python indexes code points; Rust
  `String` indexes bytes and `chars()` is a choice), `None`
  collapsing into a default instead of an `Option`, truthiness
  (empty list/string/`0` are falsy in Python; Rust has no
  truthiness — every such test is an explicit predicate),
  timezone-naive `datetime` becoming an instant, `Decimal`
  becoming `f64`. Cure: the drift classes are corpus cases in
  Stage 4, one per class the module touches.
- **Transliteration without behaviour** — line-by-line syntax
  conversion that reproduces Python's *shape* (a class per
  module, dynamic dispatch everywhere, `Rc<RefCell<Value>>` as
  the universal type) and none of its guarantees, or, worse,
  drops the framework guarantees from Stage 1 because they were
  invisible in the text. Catch: the reviewer checks guarantees
  and behaviour, and the differential — not resemblance — is
  the gate.
- **Dependency substitution without a crates.io availability
  check** — naming a Rust crate from memory or by analogy to
  the Python package, discovering at build time (or never) that
  it does not exist, is unmaintained, or is a different library
  under a similar name. Cure: Stage 2 step 0 is a hard gate;
  the port record carries the crates.io census line for every
  substituted dependency.
- **Census over-trust** — treating the lexical route/import
  census as complete and missing dynamically registered routes
  or computed imports. Cure: Stage 0 gate names the limit; the
  differential corpus is built from the running original's
  behaviour as well as from the census list.
- **Source-less module drop** — a `.pyc`-only module silently
  omitted because bytecode decode is fathom's NOT-IMPLEMENTED
  wall. Cure: named blocker in Stage 0; the port does not claim
  completeness while one stands.
- **Framework leak into the core** — the surface framework, the
  async runtime, or the ORM appears in the core crate to save
  time. Catch: the mechanical grep gate on the core manifest,
  run at every module gate.

## Validation

This skill is validated by the estate adapt validation:
gunsmith `adapt-verify` (adapt-check/1, AC-01…AC-10) run on
primo against this skill's directory, with the verdict and the
per-check lines filed in the lane record
(`~/workspace/porting-skills-20261215/RECORD.md`). Discoverability
is checked with `muse.skill_search` for "python to rust
porting". The skill's own method is exercised by its Stage 4
differential requirement on every port it governs; a port that
skips the differential has not used this skill, whatever it
claims.

## Gate list

- Census: fathom census artefact on disk; module inventory
  reconciled; census limits and source-less blockers named.
- Substitution: crates.io census line (name, `max_stable_version`,
  licence) recorded for every substituted dependency.
- Per module: core-first build + tests green (`--locked`),
  core-purity grep gate clean, phlow reviewer pass against the
  checklist and the guarantees list.
- Differential: whole-corpus run, zero unexplained differences,
  executed-case count reconciled against the corpus.
- Close: full `cargo build --locked` + `cargo test --locked` +
  clippy clean; port record complete.
