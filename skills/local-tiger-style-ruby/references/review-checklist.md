# Tiger Style Ruby — Review Checklist and Anti-Patterns

Detail for `TIGER_STYLE_RUBY.md` §25. Open when reviewing Ruby code
against the guide.

- [ ] Interpreter, Prism, JIT/GC assumptions explicit.
- [ ] `# frozen_string_literal: true` every file; no literal mutated.
- [ ] Input bounded in bytes before parsing; collections count-budgeted.
- [ ] Named `StandardError` classes only; `Exception` never rescued.
- [ ] `nil`/`false`/`0` deliberate; `fetch` guards missing keys.
- [ ] Errors chain via `cause`; identifiers named, secrets/payloads never.
- [ ] Numeric domain, units, `Integer()` boundary documented.
- [ ] One owner per resource; cleanup on failure via block/`ensure`.
- [ ] Thread/Ractor/Fiber shared state has a synchronization rule.
- [ ] Path symlink/race policy stated; replacement writes atomic.
- [ ] Processes argv-form with env, deadline, output bounds, cleanup owner.
- [ ] No `Marshal.load`/`YAML.load`/`eval` family on untrusted data.
- [ ] Bundler-pinned deps; native extensions reviewed as C.
- [ ] Persisted output canonical (sorted keys); clocks/randomness injected.
- [ ] Methods reviewed near 70 lines; one formatter; RuboCop values chosen.
- [ ] Exceptions name owner, reason, evidence, review date.

Avoid → prefer: `rescue Exception`/bare retry-everything → named classes,
chained re-raise. `value || default` for maybe-false → explicit `nil?`,
`fetch`. `to_i`/`to_f` on external text → raising `Integer()`/`Float()`.
`system("cmd #{arg}")`/backticks with data → argv form, bounded `Open3`.
`Marshal.load`/`YAML.load` → `YAML.safe_load` permitted classes, JSON.
Mutating literals/dropping the magic comment → build new strings, keep
it. `x = a and b` in value position → `&&`. One global mutable config
hash → owned, frozen-after-load config object.
