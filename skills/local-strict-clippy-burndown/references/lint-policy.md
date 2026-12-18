# Starter workspace lint policy (estate)

Paste into a fresh workspace's root `Cargo.toml`, then relax entries as that
repo's reality demands. Member crates opt in with `[lints] workspace = true`.
Groups carry negative `priority` so explicit per-lint policy always wins.

Policy shape:

- **deny** — correctness, panics, safety. Never relaxed, even mid-burn-down.
- **temporary allow** — each carries `# TODO(strict-clippy)`, a site count,
  and a removal task in the tracker with an owner and a date.
- **permanent allow** — intentional project choices, with a reason comment.

```toml
[workspace.lints.clippy]
# Groups at negative priority so per-lint policy below wins.
all = { level = "warn", priority = -2 }
pedantic = { level = "warn", priority = -2 }
nursery = { level = "warn", priority = -2 }
cargo = { level = "warn", priority = -2 }

# deny: correctness / panics / safety — never relax
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
unimplemented = "deny"
unreachable = "deny"
indexing_slicing = "deny"
get_unwrap = "deny"
unwrap_in_result = "deny"
panic_in_result_fn = "deny"
await_holding_lock = "deny"
await_holding_invalid_type = "deny"
dbg_macro = "deny"
undocumented_unsafe_blocks = "deny"
missing_safety_doc = "deny"
enum_glob_use = "deny"
infinite_loop = "deny"
large_stack_arrays = "deny"
lossy_float_literal = "deny"
float_cmp = "deny"
mem_forget = "deny"
exit = "deny"
disallowed_macros = "deny"
disallowed_methods = "deny"
disallowed_types = "deny"
mutex_atomic = "deny"
as_underscore = "deny"

# nursery noise, silenced while the group stays warn
missing_const_for_fn = "allow"   # see the wasm rule in SKILL.md before ever fixing
suboptimal_flops = "allow"
imprecise_flops = "allow"
option_if_let_else = "allow"
return_self_not_must_use = "allow"

print_stdout = "warn"            # build.rs needs Cargo directive output
print_stderr = "allow"           # TODO(strict-clippy): structured logging

# permanent allow — intentional project choices
module_name_repetitions = "allow"
missing_errors_doc = "allow"
missing_panics_doc = "allow"
must_use_candidate = "allow"
cognitive_complexity = "allow"
multiple_crate_versions = "allow"  # revisit at the cargo tree -d audit
cargo_common_metadata = "allow"
too_many_lines = "allow"
allow_attributes = "allow"
allow_attributes_without_reason = "allow"

[workspace.lints.rust]
unsafe_code = "forbid"
irrefutable_let_patterns = "deny"
unused_must_use = "deny"
non_ascii_idents = "deny"
let_underscore_lock = "deny"
unit_bindings = "deny"
macro_use_extern_crate = "deny"
unused_lifetimes = "deny"

[workspace.lints.rustdoc]
broken_intra_doc_links = "deny"
invalid_html_tags = "deny"
invalid_rust_codeblocks = "deny"
bare_urls = "warn"
unescaped_backticks = "warn"
```

Estate notes:

- Do **not** add `warnings = "allow"` to `[workspace.lints.rust]` — it
  suppresses clippy itself and makes bare runs lie. If a repo already has
  it, removing it is step 1 of post-gate hardening, not a prerequisite.
- Temporary bucket entries (string-building, cast, clone classes) are added
  per-repo during a burn-down, below this block, each with `# TODO` and the
  measured site count from the tracker — never pre-emptively.
- After any lint-policy change: `cargo check`, then a full re-scan.
