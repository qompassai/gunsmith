---
name: local-clap
description: >-
  Work on clap 4.6.10 command-line interfaces in the estate shape:
  every CLI follows the core/surface split — a framework-free core
  crate holding the domain service, and a surface crate that alone
  depends on clap, pins clap at =4.6.10 with the derive feature,
  defines the CLI with the documented derive API (Parser struct,
  Subcommand enum), delegates every operation to the core, and is
  exercised headlessly in-process through CommandFactory's
  debug_assert() checks and Parser::try_parse_from argument vectors.
  Covers the derive API surface, the Error/ErrorKind model, the
  feature graph, and the checked procedures for creating a CLI tool
  from the ardor scaffold / wannier cell, adding a subcommand, and
  upgrading the pinned version. Use when writing or reviewing a
  Rust CLI, a clap Parser/Subcommand definition, or a command-line
  tool for any estate project. Trigger keywords: clap, derive,
  Parser, Subcommand, try_parse_from, debug_assert, CLI tool,
  command line.
metadata:
  origin_lane: rust-framework-templates-w4-clap-20261213
  content_label: sfw
---

# clap — the estate CLI shape (core/surface cli-tool)

One job: every clap CLI in this estate keeps the same shape — the
domain logic in a framework-free core crate that never names clap,
and all clap contact (the `Parser` struct, the `Subcommand` enum,
attributes, parsing, error presentation) in one surface crate
pinned to the census version — so the domain can be tested without
an argument vector, the CLI can be tested in-process without a
terminal, and a clap upgrade is one pinned-version event, never a
treasure hunt.

Authored 2026-12-13 by the Rust framework templates programme, wave
W4 (the clap lane; record:
`~/workspace/rust-framework-templates-20261212/W4-Clap-RECORD.md`).
Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
row 19 — clap, version of record **4.6.10**
(`"max_stable_version": "4.6.10"`, crates.io API), licence
`"MIT OR Apache-2.0"`; the estate relies on the Apache-2.0 option.
Docs digested from official sources only (https://docs.rs/clap at
4.6.10) into `references/docs-digest.md`. Companion artefacts:
wannier cell `cells/rust/templates/clap/cli-tool` (wannier repo),
boudoir link-record id `fw-clap` (`catalogue/templates/fw-clap.json`),
ardor scaffold `ardor/scaffolds/clap-cli-tool/`.

## References index

Load this body first; open references on demand.

- `references/docs-digest.md` — the version-pinned (4.6.10) digest
  of the official clap docs: core types and entry points, the
  derive bootstrap, the `Parser`/`CommandFactory` in-process test
  route, the `Error`/`ErrorKind` model, the full feature graph the
  scaffold's feature set is chosen against, the core/surface split
  notes, and digest-level pitfalls — every claim cited to its
  official page (URL + section).

## The shape of record

- **Pin:** `clap = "=4.6.10"` with `features = ["derive"]` in the
  surface crate only (exact-requirement fleet-pin discipline,
  following ardor's `rmcp = "=3.8.0"` precedent). Default features
  stay on (`std`, `color`, `help`, `usage`, `suggestions`,
  `error-context`); no other feature is selected (digest §5).
  Edition 2024 in every crate; `license = "Apache-2.0"` in every
  estate package; toolchain pin `rust-toolchain.toml` = estate pin
  nightly-2026-09-25.
- **Workspace shape:** `clap-cli-tool/` — a Cargo workspace with
  `crates/<name>-core` (framework-free: a validated, bounded
  in-memory item store / domain service, unit + adversarial tests;
  its `Cargo.toml` dependency list contains no clap — a mechanical
  grep gate) and `crates/<name>-surface` (clap-owned: a library
  defining the CLI plus a thin binary crate whose `main` parses
  and delegates).
- **CLI discipline:** the root is a `#[derive(Parser)]` struct with
  `#[command(name, version, about)]`; subcommands are a
  `#[derive(Subcommand)]` enum, one variant per operation, each
  variant's fields the operation's arguments. Dispatch is one
  `match` translating parsed values into core calls and returning
  plain values/strings the binary prints. Domain rejections are
  the core's typed errors, printed by `main` and mapped to a
  non-zero exit; parse errors are clap's alone.
- **Test discipline (the documented headless route):** tests run
  in-process — `Cli::command().debug_assert()` validates the
  command definition, and `Cli::try_parse_from([...])` drives
  argument vectors, asserting parsed values on valid input and
  `err.kind()` (`ErrorKind`) on invalid input. No subprocess, no
  terminal, no environment.

## Checked procedures

### Create a CLI tool from the scaffold

1. Copy `ardor/scaffolds/clap-cli-tool/` (or render the wannier
   cell `cells/rust/templates/clap/cli-tool` with
   `wannier copy --defaults`) to the new project's home; rename the
   crates if the tool needs its own names, keeping the `-core` /
   `-surface` suffix split.
2. State the tool's domain in the core crate first (types, the
   bounded service, typed errors) with its tests; the core must
   build and test with no clap present:
   `cargo test --locked -p <name>-core`.
3. Define the CLI in the surface library: the `Parser` struct, the
   `Subcommand` enum, one variant per core operation.
4. Wire dispatch: each variant calls the core and returns the
   value to print; `main` parses with `Cli::parse()`, prints the
   dispatch result, and maps a core error to a printed message +
   non-zero exit.
5. Run the full gate: `cargo build --locked` +
   `cargo test --locked` for both crates (on primo: under the
   heavy broker, cargo/test class, declared peak 12 GiB).

### Add a subcommand

1. Add the operation to the core first, with a test (a subcommand
   is a presentation of a core operation, never new logic).
2. Add one variant to the `Subcommand` enum with the operation's
   arguments as fields; doc comments become the help text.
3. Add the dispatch arm translating the variant into the core
   call.
4. Add surface tests: `debug_assert()` still passes,
   `try_parse_from` parses the new subcommand's vector into the
   expected values, and an invalid vector yields the expected
   `ErrorKind`.

### Upgrade the framework version

1. Re-run the census method for `clap` (crates.io API
   `max_stable_version` + the matching version object's
   `license`); file the delta against CENSUS.md row 19 — never
   bump silently.
2. Change the pin to the new `=<version>`; regenerate `Cargo.lock`
   (`cargo update -p clap`) and commit the lockfile with the pin
   change.
3. Re-run the full build+test gate and the theodolite validation
   of the template Rust; record the upgrade in the scaffold
   README's census citation and in this skill's shape section in
   the same act.

## Pitfalls / failure catalogue

- **clap leaks into the core crate** — a `clap::` type (or one
  derive attribute) in the core makes the domain untestable
  without argument vectors and couples it to the CLI's shape.
  Catch: the grep gate on the core crate's `Cargo.toml` (no
  `clap` dependency) plus core tests that never build an argv.
- **The `derive` feature forgotten** — `Parser`/`Subcommand`
  derives do not exist without `features = ["derive"]` (digest
  §3). Catch: the build error names the missing derive; the cure
  is the feature line, not a builder-API rewrite.
- **Exhaustive match over `ErrorKind`** — the enum is
  `#[non_exhaustive]` (digest §4); a match without a wildcard arm
  does not compile, by design. Catch: always carry the wildcard.
- **`--help` treated as a parse failure in tests** —
  `try_parse_from(["prog", "--help"])` returns `Err` with kind
  `DisplayHelp`; `DisplayVersion` likewise. Catch: assert the
  kind in help/version tests, never bare `is_err()`.
- **Logic in the dispatch match** — validation or state rules
  written in the surface arm instead of the core silently split
  the domain in two. Catch: a dispatch arm does translation only
  (parse → core call → printable value); any rule with a failure
  case belongs in the core with its own test.
- **Unbounded store growth behind a friendly CLI** — the CLI
  shape makes "just one more add" free; the core's capacity and
  name-length bounds are the contract, and the surface surfaces
  the typed `StoreFull`/`InvalidName` error rather than hiding
  it. Catch: core adversarial tests cover both bounds.

## Gate list

- Scaffold: `cargo build --locked` + `cargo test --locked` (both
  crates) under the primo heavy broker, declared peak 12 GiB;
  verdicts from in-log output.
- Core purity: grep of the core crate's `Cargo.toml` dependency
  list for `clap` — zero hits.
- Theodolite: zero error diagnostics over every template Rust
  file (scaffold + rendered wannier payload), planted-error
  control caught at the exact line; caveat
  `possibly_incomplete: server_not_quiescent` recorded verbatim
  wherever diagnostics are claimed.
- Wannier: `cargo test --test catalogue real_catalogue_pins_match`,
  full `cargo test`, `wannier verify <rendered-dst> --json` on a
  fresh `wannier copy --defaults` render; freeze must-fail
  control TRIPPED.
- Boudoir: enrolment of `fw-clap` validates under boudoir's own
  catalogue law; wrong-hash refusal control on a scratch copy.
- Discoverability: `muse.skill_search` for "clap" returns
  `local-clap`.
