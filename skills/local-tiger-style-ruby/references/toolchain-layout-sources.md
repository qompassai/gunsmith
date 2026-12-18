# Tiger Style Ruby — Toolchain, Layout, and Sources

Detail for `TIGER_STYLE_RUBY.md`. Open when setting up a Ruby project's
tools, pinning gems, laying out a repository, working on Arch Linux, or
checking a source behind a language fact.

## Toolchain Pairing (as catalogued in Diver)

- **LSP:** ruby-lsp — Shopify's language server (Diver: `lsp/ruby_ls.lua`,
  `cmd = { 'ruby-lsp' }`), carrying diagnostics, completion, and code
  actions, with RuboCop as its configured linter and `auto` formatting.
  Diver also catalogues solargraph, sorbet, steep, stree, and typeprof
  servers; those are alternate stacks, not layers over ruby-lsp — pick
  one type story per project.
- **Linting:** RuboCop (Diver: `linters/rubocop.lua`, JSON output) plus
  Diver's syntax linter `linters/ruby.lua`, which runs `ruby -c` over
  the buffer — the interpreter itself is the syntax gate.
- **Formatting:** RuboCop's autocorrect under the project's
  `.rubocop.yml` (Diver: `formatters/rubocop.lua`, `--autocorrect
  --stdin`); rubyfmt, standardrb, and cookstyle (Chef) also catalogued.
- **Debugging (DAP):** rdbg, from the `debug` gem (Diver:
  `lua/dap/ruby.lua`; socket DAP, launched by the adapter).
- **Indexing (SCIP):** scip-ruby, declared in Diver's SCIP config
  (`lua/dev/scip/config.lua`).


## Arch Linux Development

Use a supported Arch installation and a coherent full-system update;
avoid partial upgrades. The distribution `ruby` package is the house
interpreter (3.4.10 at this writing) — prefer it where it meets the
declared contract, and pin project interpreters with `.ruby-version`
consumed by the project's version manager where it does not. Gems
install per-user or per-project (Bundler paths), never with `sudo`.
Run project build code only after reviewing the repository and its
dependencies. Validation recipes, not automatic installation scripts:

```sh
ruby --version
ruby -c lib/bounded_sum.rb
ruby -w lib/bounded_sum.rb
bundle exec rubocop
bundle exec ruby test/bounded_sum_test.rb
```

Keep configuration, caches, state, and temporary runtime files in
their proper XDG locations when writing user applications.

## Gems, Bundler, and Version Pinning

The pinning stack, outermost first: `.ruby-version` (interpreter),
`Gemfile` (declared needs, with version constraints a human chose),
`Gemfile.lock` (resolved truth, committed for applications, reviewed
in diffs like code). `bundle exec` is the only supported way to run
project tools — a bare `rubocop` or `rake` may resolve to a different
gem set than the project's, and "works on my shell" is not evidence.
Frozen/deployment modes (`bundle config set frozen true`) belong in
CI so a lockfile drift fails loudly instead of resolving silently.
Updating a gem is a change with the same review as vendoring its
diff: read the changelog for native-extension and default-gem
changes, run the full suite, and keep the lockfile diff in the same
commit as any code the update forced.

## Suggested Repository Layout

A minimal repository places this guide at `docs/TIGER_STYLE_RUBY.md`,
library code under `lib/`, entry points under `exe/` or `bin/`, tests
under `test/` mirroring `lib/`, and tool configuration
(`.rubocop.yml`, `.ruby-version`, `Gemfile`, `Gemfile.lock`) at the
root under version control. Chef code follows the cookbook layout
with cookstyle as its RuboCop profile. Keep `vendor/bundle`, build
artifacts, credentials, and test scratch out of version control.
Record tool versions in CI logs, with environment values redacted.

## Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the
document structure and engineering priorities. Its language-specific
rules are adapted, not mechanically renamed. Primary conceptual
source: [TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language and tool references (reviewed 2026-10-17; use documentation
matching your pinned version):

- **[B1]** [Ruby 3.4.0 released](https://www.ruby-lang.org/en/news/2024/12/25/ruby-3-4-0-released/) —
  Prism default, `it`, modular GC, Happy Eyeballs v2.
- **[B2]** [Ruby 3.4 documentation](https://docs.ruby-lang.org/en/3.4/) —
  core classes, `Data`, pattern matching, Ractor, fiber scheduler.
- **[B3]** [The Ruby Style Guide](https://rubystyle.guide) — the
  community style reference behind RuboCop's defaults.
- **[B4]** [RuboCop documentation](https://docs.rubocop.org) — cop
  defaults (line length 120, single-quote string literals) as verified
  against RuboCop 1.82.0 on the house toolchain.
- **[B5]** [ruby-lsp](https://github.com/Shopify/ruby-lsp) — the
  language server Diver declares in `lsp/ruby_ls.lua` (0.26.10
  installed).
- **[B6]** [ruby/debug](https://github.com/ruby/debug) — rdbg, the DAP
  server Diver wires in `lua/dap/ruby.lua` (debug gem 1.11.1
  installed).

The numeric limits, naming choices, method-size review threshold, and
example API are this guide's policy choices, not claims that the
language specification mandates them.
