# clap 4.6.10 — docs digest

Version-pinned digest of the official clap documentation, fetched
2026-12-13 from official sources only (docs.rs). Census of record:
`~/workspace/rust-framework-templates-20261212/CENSUS.md` row 19 —
clap, `"max_stable_version": "4.6.10"`, licence
`"MIT OR Apache-2.0"` (version object of 4.6.10), stable release
dated 2026-11-24. The docs.rs API docs for 4.6.10 built and served
normally (the crate page and the `clap` module pages below were all
read firsthand), so the Amendment A6.4 fallback was NOT needed.

## 1. What clap is

- "Command Line Argument Parser for Rust" — out of the box users get
  "a polished CLI experience", including help generation, suggested
  fixes, colored output, and shell completions; the project follows
  semver and supports "the last two minor Rust releases (MSRV,
  currently 1.74)".
  (https://docs.rs/clap/4.6.10/clap/ — crate root, "Aspirations" and
  the crate description.)

## 2. Core types and entry points

- `Command` — "Build a command-line interface": the builder-API root
  type; `Arg` — "The abstract representation of a command line
  argument"; `ArgMatches` — "Container for parse results";
  `ArgGroup`, `ArgAction` ("Behavior of arguments when they are
  encountered while parsing"), `ColorChoice`, `ValueHint`, and the
  `value_parser!` / `ValueParser` selection machinery.
  (https://docs.rs/clap/4.6.10/clap/ — crate root, item list.)
- Derive traits: `Parser` — "Parse command-line arguments into
  `Self`"; `Args` — "Parse a set of arguments into a user-defined
  container"; `Subcommand` — "Parse a sub-command into a
  user-defined enum"; `ValueEnum` — "Parse arguments into enums";
  `CommandFactory` — "Create a `Command` relevant for a
  user-defined container"; `FromArgMatches` — "Converts an instance
  of `ArgMatches` to a user-defined container".
  (https://docs.rs/clap/4.6.10/clap/ — crate root, item list.)
- The derive example of record: `cargo add clap --features derive`,
  then a `#[derive(Parser)]` struct with `#[command(version, about,
  long_about = None)]`, fields carrying `#[arg(short, long)]` and
  `#[arg(short, long, default_value_t = 1)]`, parsed in `main` with
  `Args::parse()`. Doc comments on fields become the help text.
  (https://docs.rs/clap/4.6.10/clap/ — crate root, "Example".)

## 3. The Parser trait and the documented test route

- `Parser: Sized + FromArgMatches + CommandFactory` with provided
  methods `parse()`, `try_parse()`, `parse_from(itr)`,
  `try_parse_from(itr)`, `update_from(itr)`, `try_update_from(itr)`.
  `parse` "uses the `std::env::args_os` iterator" and exits on
  error; `try_parse_from` returns `Err` on error and is the
  in-process route: the consumer supplies the iterator.
  (https://docs.rs/clap/4.6.10/clap/trait.Parser.html — trait
  definition and method docs.)
- "Deriving requires the `derive` feature flag" — the `Parser`
  derive is feature-gated (§5).
  (https://docs.rs/clap/4.6.10/clap/trait.Parser.html — NOTE.)
- `CommandFactory` has two required methods, `command()` ("Build a
  `Command` that can instantiate `Self`") and
  `command_for_update()`; it is "Derived as part of `Parser`".
  Calling `Cli::command().debug_assert()` in a test is the
  documented way to validate a command definition in-process: the
  estate surface tests pair it with `try_parse_from` argument
  vectors, asserting parsed values on valid input and
  `Error::kind()` on invalid input — no subprocess, no terminal.
  (https://docs.rs/clap/4.6.10/clap/trait.CommandFactory.html —
  trait definition; https://docs.rs/clap/4.6.10/clap/struct.Command.html
  — `debug_assert`.)

## 4. Error model

- Parse failures are `clap::Error`; `Error::kind()` returns the
  `#[non_exhaustive]` enum `clap::error::ErrorKind` with variants
  `InvalidValue`, `UnknownArgument`, `InvalidSubcommand`,
  `NoEquals`, `ValueValidation`, `TooManyValues`, `TooFewValues`,
  `WrongNumberOfValues`, `ArgumentConflict`,
  `MissingRequiredArgument`, `MissingSubcommand`, `InvalidUtf8`,
  `DisplayHelp`, `DisplayHelpOnMissingArgumentOrSubcommand`,
  `DisplayVersion`, `Io`, `Format`. Because the enum is
  non-exhaustive, matches over it need a wildcard arm.
  (https://docs.rs/clap/4.6.10/clap/error/enum.ErrorKind.html —
  variant list and per-variant examples.)
- Two variants are not failures of the user's input in the domain
  sense: `DisplayHelp` ("Not a true 'error' as it means `--help` or
  similar was used. The help message will be sent to `stdout`") and
  `DisplayVersion` (same shape for `--version`). A binary's `main`
  using `Parser::parse()` lets clap print and exit; library-style
  callers using `try_parse_from` see these as `Err` values and
  decide themselves.
  (https://docs.rs/clap/4.6.10/clap/error/enum.ErrorKind.html —
  `DisplayHelp` / `DisplayVersion` sections.)
- The estate pattern: the surface maps a core domain error to its
  own process exit (printing the typed error), and lets clap own
  parse errors entirely — the two error channels never mix.

## 5. Feature graph (Amendment A2.5)

From the docs.rs feature page for clap 4.6.10: "This version has
**20** feature flags, **6** of them enabled by **default**."
(https://docs.rs/crate/clap/4.6.10/features — header and flag list.)

- Default (6): `std`, `color`, `help`, `usage`, `suggestions`,
  `error-context`.
- Non-default, stable-facing: `derive` (the `Parser`/`Args`/
  `Subcommand`/`ValueEnum` derives — §3's NOTE), `cargo` (the
  `crate_name!`/`crate_version!`/`crate_authors!`/
  `crate_description!` macros and the `command!` macro, listed on
  the crate root with the `cargo` gate marker), `env` (reading
  argument values from environment variables), `string`,
  `unicode`, `wrap_help`, `deprecated`, `debug`.
- Unstable (never selected by an estate template): `unstable-doc`,
  `unstable-ext`, `unstable-markdown`, `unstable-styles`,
  `unstable-v5`, `unstable-derive-ui-tests`.
- The scaffold's feature set, chosen against this graph: default
  features + `derive` — the documented derive API is the brief's
  surface of record, and nothing else is needed. `env` stays off
  (a template CLI reads its arguments, not the environment);
  `cargo` stays off (name/version/about are stated literally in
  the `#[command(...)]` attribute, not pulled from Cargo.toml).

## 6. Subcommands

- A `#[derive(Subcommand)]` enum gives one variant per subcommand;
  each variant's fields (or nested `Args` struct) are that
  subcommand's arguments. The root `Parser` struct carries the enum
  in a `#[command(subcommand)]` field. Parsing yields the typed
  variant; dispatch is an ordinary `match` in the surface crate —
  the core crate never sees clap types.
  (https://docs.rs/clap/4.6.10/clap/ — crate root item list,
  `Subcommand`; https://docs.rs/clap/4.6.10/clap/trait.Parser.html
  — the git-derive / repl-derive examples dispatching on the parsed
  subcommand enum.)

## 7. Core/surface split notes

- Surface-only: the `Parser` struct, the `Subcommand` enum, all
  `#[command]`/`#[arg]` attributes, `Cli::parse()` in `main`, and
  the translation from parsed values into core calls. Anything
  naming `clap::` is surface by definition.
- Core: the domain service the CLI drives (here: a validated,
  bounded in-memory item store with typed errors). It takes plain
  values (`u32`, `&str`), returns typed results, and is testable
  with no argument vector in sight.
- The seam is one direction: surface → core. A parse error is
  clap's; a domain rejection is the core's typed error, printed by
  the surface's `main` and mapped to a non-zero exit.

## 8. Pitfalls (digest level)

- Forgetting `features = ["derive"]`: the derives simply do not
  exist without it (§3 NOTE). The build error names the missing
  derive macro; the cure is the feature, not a builder-API rewrite.
- Matching `ErrorKind` exhaustively: the enum is
  `#[non_exhaustive]` (§4) — a match without a wildcard arm fails
  to compile, by design.
- Treating `DisplayHelp`/`DisplayVersion` as failures in
  `try_parse_from` tests: `--help` in a test vector returns `Err`
  with kind `DisplayHelp`; assert the kind, not `is_err()` alone.
- Letting clap types leak into the core crate "just for one
  attribute": the core's manifest grep gate exists to catch
  exactly this.
