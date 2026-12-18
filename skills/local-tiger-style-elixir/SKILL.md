---
name: local-tiger-style-elixir
description: >
  Write or review Elixir code in the Owner's Tiger Style: safety-first Elixir standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Elixir - especially services, OTP processes, and data pipelines on the BEAM. Toolchain pairing: ElixirLS for LSP, mix format for formatting (Diver's mix_format adapter), Credo as the catalogued linter (run as the mix credo project task; no standalone binary), and the ElixirLS debug adapter for DAP. Covers contract-first design with {:ok, _}/{:error, _} results, pattern-match validation, atom-exhaustion discipline, bounded process and message work, supervision as a failure contract, and half-adversarial test splits. Trigger keywords: Elixir, OTP, GenServer, supervision, pattern matching, pipe, mix format, Credo, atom exhaustion. See references/TIGER_STYLE_ELIXIR.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Elixir 1.20 on Erlang/OTP 29 (reference build) with ElixirLS for LSP and DAP support. Built for Neovim with the Owner's diver config (lsp/elixir_ls.lua, formatters/mix_format.lua, linters/credo.lua, lua/dap/elixir.lua); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: elixir
    lsp: elixir-ls
    formatter: mix_format
    dap: elixir-ls
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Elixir

## Purpose

Apply the Owner's Tiger Style standard to Elixir. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_ELIXIR.md](references/TIGER_STYLE_ELIXIR.md);
this file is the operational core. When the two disagree, the full
guide wins.

## Workflow

1. Declare the runtime up front: Elixir and OTP versions (reference:
   Elixir 1.20.4 on OTP 29) and the project shape — a Mix project, or a
   bare script that this guide will push you to make a Mix project.
   Behaviour differs across OTP releases; pin the pairing in `mix.exs`.
2. Lay the code out top-to-bottom: `@moduledoc` carrying the contract,
   types and specs, public functions, private helpers. One module, one
   responsibility; a GenServer's callbacks stay grouped and boring.
3. Validate external input where it enters — function heads with
   guards and explicit matches, returning `{:error, reason}`. Data
   that crossed a trust boundary is never pattern-trusted downstream.
4. Bound everything with named module attributes: item counts, byte
   sizes, message rates, queue depths, timeouts on every call.
5. Review against the checklist below before calling the code done.

## Operating Rules

- **Contracts first.** Every public function answers: permitted
  inputs, rejected inputs and their `{:error, _}` shape, max work,
  what state changes (including none — say so), failure behaviour.
- **Errors:** expected failures return `{:ok, _}`/`{:error, _}` (or a
  documented domain struct); invariant violations raise. Use the
  bang/non-bang convention honestly: `File.read!/1` crashes, and the
  caller chose that. Never rescue-and-swallow; a `rescue` that
  returns a default has converted a bug into data.
- **Bound everything.** Enumerables consumed whole are bounded first
  (`Enum.take` is a cap only if the producer is also bounded — prefer
  `Stream` with explicit limits), process mailboxes are drained or
  shed, `GenServer.call` always carries a timeout, retries carry a
  count and a deadline.
- **Control flow:** pattern matching and guards first, `with` for
  multi-step happy paths with an `else` that names every failure it
  can meet, plain recursion or `Enum`/`Stream` for stateful work.
  Deep `case` nesting is a design smell, not a style.
- **Absence discipline:** `nil` is a value with a meaning you assign;
  distinguish "key absent" from "key present with nil" (`Map.fetch`
  vs `Map.get`). Missing data is `{:error, :not_found}`-shaped, not
  a `nil` that detonates three modules later.
- **Names:** `snake_case` functions/variables, `PascalCase` modules,
  units in names (`timeout_ms`, `payload_bytes_max`). Predicates end
  in `?`, dangerous variants in `!` — the convention is the contract.
- **Formatting:** `mix format` is the formatter, configured only by
  `.formatter.exs`. No hand-formatting against it; a diff with
  `mix format` output is a failure of the format gate.
- **Functions:** ordinary functions stay near or below 70 lines.
  Public functions carry `@doc` and `@spec`; the spec describes the
  real values, including the error tuples.
- **Resources:** the owning process is the owner: files, ports, and
  sockets opened by a process are closed by it or by the VM when it
  dies — which is a reason to keep ownership single and obvious,
  not a reason to skip explicit `close` on orderly paths.
- **Security:** never create atoms from data (`String.to_atom/1` on
  input is an atom-exhaustion denial of service; `to_existing_atom`
  or an explicit allowlist map). Never `Code.eval_string/1` or
  `:erlang.binary_to_term/1` on untrusted bytes. Charlists from
  Erlang boundaries are data, not strings.
- **Processes:** OTP is a contract, not a garnish. A GenServer names
  its state shape, bounds its mailbox exposure (no unbounded casts
  from the world), and its supervisor names the restart strategy.
  "Let it crash" applies to invariant violations inside supervised
  processes — never to unvalidated input at the boundary.
- **Determinism:** map iteration order is not contractual — sort
  explicitly before serialising or comparing. Keyword lists preserve
  order; use them when order is the meaning. Inject clocks
  (`DateTime.utc_now` at the edge) instead of reading them deep in
  logic.
- **Comments explain why**, not what. `@moduledoc` carries the public
  contract: state shape, bounds, failure behaviour, supervision.

## Output Contract

Elixir you produce for the Owner must: run on the declared Elixir/OTP
pairing, validate boundary input into `{:error, _}` shapes, bound
collections/messages/retries with named attributes, carry `@spec` on
public functions, never create atoms or evaluate code from data,
name every process's state and supervisor, and pass `mix format`
plus `elixirc --warnings-as-errors`-equivalent gates for its shape.

## Review Checklist

- [ ] Boundary input validated by match/guard into explicit
      `{:error, _}` results; no downstream re-trusting.
- [ ] Collections, mailboxes, calls, retries bounded by named
      attributes; every `GenServer.call` has a timeout.
- [ ] `nil` vs absent deliberate (`Map.fetch` where the difference
      matters).
- [ ] No `String.to_atom`, `Code.eval_*`, or `binary_to_term` on
      untrusted data.
- [ ] Process ownership single; supervisor and restart strategy
      named; cast/call discipline stated.
- [ ] Map iteration never feeds output order; serialisation sorts.
- [ ] `@spec` and `@doc` on public functions; names carry units.
- [ ] `mix format --check-formatted` clean; compile warnings zero.
