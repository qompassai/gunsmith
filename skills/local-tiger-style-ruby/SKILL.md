---
name: local-tiger-style-ruby
description: >
  Write or review Ruby code in the Owner's Tiger Style: safety-first Ruby standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Ruby - especially scripts, CLIs, services, Rake tasks, and Chef cookbooks. Toolchain pairing: ruby-lsp for LSP (diagnostics, completion, code actions, RuboCop integration), RuboCop for linting and autocorrect formatting (rubyfmt and standardrb also catalogued in Diver), rdbg (the debug gem) for DAP debugging. Covers frozen string literals everywhere, exception discipline (never rescue Exception), nil-vs-false absence semantics, pattern matching without fallthrough surprises, bounded I/O and retries, GVL-aware concurrency, and half-adversarial test splits. Trigger keywords: frozen_string_literal, RuboCop, rescue, GVL, Ractor, pattern matching, Data.define, Prism. See references/TIGER_STYLE_RUBY.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Ruby 3.4 (the house toolchain: ruby 3.4.10 with the Prism parser) with ruby-lsp and RuboCop for full LSP and lint support, and rdbg for DAP. Built for Neovim with the Owner's diver config (lsp/ruby_ls, formatters/rubocop, linters/rubocop, lua/dap/ruby); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: ruby
    lsp: ruby-lsp
    formatter: rubocop
    dap: rdbg
    scip_indexer: scip-ruby
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Ruby

## Purpose

Apply the Owner's Tiger Style standard to Ruby code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_RUBY.md](references/TIGER_STYLE_RUBY.md); this
file is the operational core. When the two disagree, the full guide wins.

## Workflow

1. Declare the runtime up front: Ruby 3.4 (Prism is the default parser;
   `--parser=parse.y` is a compatibility escape hatch, not a target).
   Pin the interpreter with `.ruby-version` and dependencies with a
   reviewed `Gemfile.lock`. Never assume a JIT (YJIT/ZJIT) or a GC
   module is active — probe `RubyVM::YJIT.enabled?` at the boundary
   that cares.
2. Lay the file out top-to-bottom: `# frozen_string_literal: true`,
   requires (stdlib, then external, then internal, alphabetical),
   constants, public API, private helpers. Loading a file must not
   start threads, open sockets, or mutate global state.
3. Validate external input by raising a precise domain error; reserve
   `raise` for caller-visible failures and keep internal invariants in
   explicit checks — Ruby has no removable `assert`, so do not invent
   one that production can skip.
4. Bound everything with named `UPPER_SNAKE_CASE` constants: input
   bytes, item counts, retries, queue sizes, captured output, deadlines.
5. Review against the checklist below before calling the code done.

## Operating Rules

- **Contracts first.** Every method answers: permitted inputs, rejected
  inputs, max work, what state changes, who owns each resource, failure
  behavior. State whether failure leaves state unchanged or partial.
- **Frozen strings:** every file carries `# frozen_string_literal:
  true`. Treat string literals as immutable; build new strings instead
  of mutating. Ruby 3.4 warns when a literal is mutated in a file
  without the comment — the comment is not optional.
- **Errors:** rescue `StandardError` descendants only; never rescue
  `Exception` (it swallows `Interrupt`, `SystemExit`, `NoMemoryError`).
  Re-raise with context via `raise DomainError, "..."` inside a rescue
  so `Exception#cause` chains. Bare `rescue` catches `StandardError` —
  write the class explicitly so the intent is reviewable. Never use
  exceptions for ordinary control flow; `throw`/`catch` is for
  non-local exits inside one subsystem, not error handling.
- **Bound everything.** No unbounded `read`, `each` over external
  collections, or retry loops. Retries need an idempotent operation, a
  shared deadline, bounded backoff with jitter from an injected source.
- **Absence discipline:** `nil` is the one absence value and is falsy
  together with `false` — nothing else is. Test `value.nil?`, never
  `value || default` when `false`/`0` is valid. Distinguish a missing
  hash key with `fetch` (raises) over `[]` (returns nil silently).
- **Names:** `snake_case` methods/variables, `CamelCase`
  classes/modules, `SCREAMING_SNAKE_CASE` constants, `?` for predicates,
  `!` only for the dangerous variant of a pair, `=` setters. Units in
  names (`timeout_ms`, `payload_size_bytes`).
- **Formatting:** 2-space indent, one configured formatter — RuboCop's
  autocorrect under the project's `.rubocop.yml` (TargetRubyVersion
  3.4, line length set deliberately; RuboCop's own default is 120).
  Never run two formatters over the same file (rubyfmt and standardrb
  are catalogued alternatives — pick one per project, not per file).
- **Methods:** ordinary methods stay near or below 70 lines; keyword
  arguments for options instead of a positional options hash; define
  methods in dependency order within a class, public before private.
- **Resources:** one owner per file, socket, and lock; `File.open`
  with a block or an explicit `close` in `ensure`. Never rely on GC
  finalizers for correctness.
- **Security:** never `Marshal.load`, `YAML.load` (use
  `YAML.safe_load` with permitted classes), `ERB` rendering, or
  `eval`/`instance_eval` on untrusted text. Shell commands take argv
  arrays (`system("cmd", arg)`, `Open3.capture3` with separate args);
  a single-string command is a shell injection surface.
- **Processes:** every subprocess gets explicit argv, environment,
  deadline, and output bounds; a timeout has a cleanup owner that
  terminates and reaps the child.
- **Concurrency:** threads share memory and the GVL only serializes
  Ruby bytecode, not C extensions or I/O waits — shared state needs a
  `Mutex`/`Queue`, not optimism. Ractors only share shareable
  (deeply frozen/`Ractor.shareable?`) objects; Fibers are cooperative
  and own no shared mutation without a stated rule.
- **Determinism:** hash iteration order is insertion order — make
  persisted output canonical by sorting keys explicitly. Inject clocks
  (`Time`/`Process.clock_gettime`) and randomness; `SecureRandom` for
  tokens, monotonic clocks for deadlines.
- **Comments explain why**, not what. RDoc/YARD comments on public API
  carry units, raised errors, and side effects.

## Output Contract

Ruby you produce for the Owner must: carry the frozen-string magic comment,
declare its Ruby version floor, raise precise domain errors on expected
failures, rescue only named `StandardError` classes, bound all
input/loops/retries/queues with named constants, close every resource
via block form or `ensure`, stay within 2-space indent and the project
line length, and pass the review checklist.

## Review Checklist

- [ ] `# frozen_string_literal: true` present; no literal mutated anywhere.
- [ ] External input validated by explicit raise; no `Exception` rescue.
- [ ] All input sizes, loops, retries, queues, output captures bounded by named constants.
- [ ] `nil` vs `false`/`0` semantics deliberate; `fetch` used where a missing key is a bug.
- [ ] Names idiomatic with units; keyword arguments over options hashes.
- [ ] Every resource has one owner; cleanup runs on failure paths via `ensure`.
- [ ] No `Marshal`/`YAML.load`/`eval` of untrusted data; subprocess uses argv form.
- [ ] Shared state under threads/Ractors/Fibers has a stated synchronization rule.
- [ ] Output deterministic where persisted; hash keys sorted at emission.
- [ ] One formatter only (RuboCop autocorrect by default); methods ≤ ~70 lines.
