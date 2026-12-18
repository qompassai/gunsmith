# TOML Reference Document, Layout, and Sources

Detail for `TIGER_STYLE_TOML.md`: the worked example, repository
layout, and source list. Open when writing a new hand-edited file from
scratch or checking provenance.

## Reference document

A complete hand-edited configuration that obeys the guide — the
`beacon` monitoring agent's file — plus the repository's pinned taplo
configuration it is formatted under. Extraction contract for
validation: each `####` heading names the file the following code
block is written to, under a scratch directory; the gates are
`taplo fmt --check` (config discovered beside the files) and
`taplo lint` over both.

#### beacon.toml

```toml
# beacon.toml - configuration for the beacon monitoring agent.
#
# Lane: hand-edited configuration. Baseline: TOML v1.0.0.
# Every value is validated at load time against beacon's schema; the
# ranges in comments are that schema's contract. Gates:
#   taplo fmt --check beacon.toml
#   taplo lint beacon.toml

[agent]
# Stable identifier printed in every report.
id = "beacon-01"
# Seconds between probe cycles. Schema range: 10-3600.
interval_seconds = 30
# Wall-clock time of the daily summary. A schedule, not an instant:
# a local time is the honest type for it.
summary_at = 06:30:00

[limits]
# Probe history retained on disk, mebibytes. Schema range: 64-8192.
disk_budget_mib = 512
# Probes in flight at once. Schema range: 1-32.
max_in_flight = 8
# Per-probe deadline, milliseconds. Schema range: 100-60000.
probe_timeout_ms = 5000

[server]
# Batches are posted here. The loader requires the https scheme.
endpoint = "https://reports.example.invalid/v1/batches"
# Start of the current reporting window, as an offset date-time:
# an instant, so it carries its zone.
window_opens_at = 2026-10-01T00:00:00Z

[[targets]]
address = "192.0.2.1"
name = "gateway"
port = 443

[[targets]]
address = "192.0.2.2"
name = "resolver"
port = 853
```

#### taplo.toml

```toml
# taplo.toml - taplo configuration for this repository.
#
# One formatter configuration per repository, pinned here so the CLI,
# the language server, and Diver's formatter spec apply the same
# rules. Option reference: the taplo formatter-options page [T4].

[formatting]
array_auto_collapse = true
array_auto_expand = true
array_trailing_comma = true
column_width = 100
indent_string = "  "
reorder_arrays = false
reorder_keys = false
```

What the example demonstrates: header carrying lane, baseline,
contract, and gates; absence used for every unset optional (nothing
commented out to *mean* anything); units in every numeric key name,
with the schema's ranges at the point of edit; datetime kinds kept
honest — a local time for a wall-clock schedule, an offset date-time
for an instant; repetition as an array of tables; documentation
addresses (TEST-NET-1, RFC 5737; `example.invalid`, RFC 2606) instead
of real infrastructure; and a pinned formatter configuration whose
`column_width` is the family's 100 with authored order preserved.

## Suggested repository layout

```text
service/
  beacon.toml          # the live configuration
  taplo.toml           # pinned formatter configuration
  schema/
    beacon.schema.json # the owning JSON Schema, where one exists
  examples/
    beacon.minimal.toml  # smallest valid document, keys commented
  tests/
    config/              # adversarial corpus: duplicates,
                         # redefinitions, bound-plus-one values
```

The layout's one rule: the gate is runnable from the repository root
(`taplo fmt --check **/*.toml && taplo lint **/*.toml`) without
knowing anything else about the project.

## Sources

The family guides supply the document structure and engineering
priorities; the format rules are adapted to TOML's specification and
taplo's documented behaviour, not mechanically renamed. Primary
conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Format/tool references (reviewed 2026-10-17; use documentation
matching your pinned version):

- **[T1]** [TOML v1.0.0 specification](https://toml.io/en/v1.0.0) — the baseline grammar and semantics.
- **[T2]** [TOML v1.1.0 specification](https://toml.io/en/v1.1.0) — the 2025-12-18 revision; the main guide records which of its syntax taplo 0.10.0 accepts (probe evidence, 2026-10-17: multi-line inline tables, `\e`, and second-less times rejected).
- **[T3]** [Taplo documentation](https://taplo.tamasfe.dev/) — CLI subcommands (`lint` with `check` alias, `fmt`, `get`, `lsp`), configuration discovery.
- **[T4]** [Taplo formatter options](https://taplo.tamasfe.dev/configuration/formatter-options.html) — option names and defaults cited in the main guide's formatting section.
- **[T5]** Diver catalogues, this estate: `lsp/taplo_ls.lua` (LSP), `lua/formatters/taplo.lua` (stdin formatter), `lua/config/lang/toml.lua` (language module).

The numeric limits, naming choices, and example document are this
guide's policy choices, not claims that the TOML specification or the
taplo project mandates them.
