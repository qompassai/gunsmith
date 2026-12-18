# Tiger Style Terraform — Engineering Detail I (§§3–4 examples, §§6–15)

Detail file for `TIGER_STYLE_TERRAFORM.md`. Open with `muse.read` when writing or reviewing expressions, collections, state, scope, or lifetime (§§6–15) beyond the main guide's summary. §§16–26 and §30 are in `OPERATIONS_DETAIL.md`; §5 bounds live in the main guide.

## 3. Module layout (tree)

```text
versions.tf    # terraform block: required_version, required_providers
variables.tf   # every input, typed and described, grouped by subject
main.tf        # locals, data sources, resources
outputs.tf     # every output, described
README.md      # purpose, interface table, usage example
tests/         # *.tftest.hcl run files (§28)
```

## 4. Validation example

```hcl
variable "retention_days" {
  type        = number
  description = "Days each archive generation is retained before expiry."
  default     = 30

  validation {
    condition     = var.retention_days >= 7 && var.retention_days <= 365
    error_message = "retention_days must be between 7 and 365 days; the storage lifecycle cannot express shorter or longer windows."
  }
}
```

## 6. Control Flow: Expressions and Iteration

- **Conditionals** (`cond ? a : b`) choose values, not resource shapes. Changing which arguments exist belongs in two resources with `count` toggles or two modules, not a thicket of `null`-valued arguments.
- **`for` expressions** produce keys explicitly: `{ for k, v in var.services : k => v if v.enabled }`. A filter that can drop *everything* silently is a bug farm — assert non-emptiness where the module requires it (§4).
- **`for_each` for identity; `count` only as a 0/1 toggle** driven by a boolean variable. Indexing a counted resource (`aws_x.this[0]`) outside its own file is a smell: export an output.
- **No recursion exists in HCL.** Module composition is the recursion, bounded by review: nesting deeper than three levels needs a diagram in the README, because the plan graph is the real call stack.
- Prefer `try()` only where the fallback is a *value with meaning*, never to silence a schema error. `can()` belongs in validation conditions, not resource arguments.

## 7. Error Handling: Fail at Validate, at Plan, or Never

Design for the earliest of four surfacing times: (1) `terraform fmt -check` / syntax — the file does not parse; (2) `terraform validate` — static errors, needs no credentials or state, run it in every gate; (3) `terraform plan` — validation blocks, preconditions, data-source reads, the contract working; (4) apply — provider-side failures (quota, eventual consistency, permissions), operational rather than contractual. Classes 1–3 must catch everything they can.

Forbidden: **silent success into the wrong shape** — a default nobody chose, a `try()` that swallowed a missing key into an empty map, a filter that matched nothing. A genuinely correct fallback is named in a comment with its reason (§24). Provider apply errors are handled by process: stop, read the partial-apply state, re-plan. Never encode retry logic in `local-exec` provisioners (§20).

## 8. Absence, Null, and Defaults

- `null` means *omitted* — the provider default applies. `""` or `[]` is *present with that value*. Where callers decide, expose a nullable variable with `default = null`.
- Variables the module cannot operate without set `nullable = false`, so a caller passing `null` fails validation instead of planning provider defaults.
- Optional object attributes (`optional(type, default)`, 1.3+) are the contract for sparse inputs: a meaningful default is declared in the type; meaningful absence stays `optional(type)` and is tested with `!= null`, never truthiness — `false`, `0`, and `""` are legitimate present values.
- Outputs that may be absent return `null` via `try(x[0].id, null)` or a `for_each` map lookup, and say so in the `description`. Consumers test for null; they do not discover it by crashing a `join()`.

## 9. Numbers, Counts, and Units

- HCL numbers are arbitrary-precision in evaluation but serialise to providers as JSON numbers: integers beyond 2^53 lose exactness at that boundary. IDs that can exceed it are strings (§10).
- Every numeric variable's `description` names its unit, and names carry units: `size_gib`, `retention_days`, `timeout_seconds`. A variable named `size` is a defect.
- Percentages are numbers in a named, validated range (0–100), never fractions in one variable and percents in another within one module.
- Money never reaches billing APIs as a float: integer minor units or string decimals, named as such (`budget_limit_usd_cents`).
- Arithmetic feeding `for_each`/`count` is validated for sign and ceiling (§5); a count that can go negative is found by adversarial tests, not the operator.

## 10. Collections and Data Shapes

- **Maps keyed by stable identifiers** are the canonical iterated input. Convert lists of objects to maps at the boundary (`{ for o in var.items : o.name => o }`); a duplicate key errors during evaluation, which is the desired failure.
- **Object types are closed contracts:** `map(object({ replicas = number, public = bool }))`, not `any` or `map(any)`, which disable the checking that makes `validate` useful. Add new attributes as `optional()` first (§8) so old callers keep working.
- **Sets** are for membership only; iteration order is not a contract outputs may expose. Convert with `sort(tolist(...))` wherever order is observable.
- **Keys are strings, always.** Stringify numeric IDs at the boundary in a visible `locals` block, never inline in a resource.
- Tuples from `count` resources and splats (`aws_x.this[*].id`) are legacy; new code exports maps from `for_each` resources.

## 11. State and Mutation

- **One writer per state:** the backend is locked (DynamoDB lock, GCS/Azure native locking, or Terraform Cloud) and never bypassed with `-lock=false` outside a documented recovery.
- **State is never edited by hand.** Supported mutations are declarative `moved`/`import`/`removed` blocks first — reviewable, where CLI surgery (`state mv/rm/pull/push`, `terraform import`) is not.
- **Refactors are declarative:** rename or re-key with `moved` blocks (adopt with `import`), keep them at least one full release cycle, cite the refactor in a comment. A rename without `moved` is a destroy and recreate wearing a rename's clothes.
- **State contains secrets:** encrypted at rest in the backend, access-logged where supported, never copied into tickets, chat, or CI artifacts. Plan files get the same handling (§19).
- **Drift is signal:** changes on an unchanged root mean something outside Terraform mutated the world. Investigate, then import the change into configuration or revert it deliberately — never apply blindly to make the diff disappear.

## 12. Module and Function Design

- A module is a function: inputs, outputs, side effects (its resources), nothing else observable. If a caller needs a value, the module grows an output; callers never reconstruct internals from resource naming.
- A module whose `main.tf` cannot be read in one sitting splits by resource family into child modules with their own contracts, composed by the root.
- One function per expression step, intermediates in `locals` with real names. Rewrite four-deep nesting (`merge(map(...), tomap(try(...)))`) into named locals: plan errors point at the whole expression, and the operator deserves a line number with a name.
- A local that merely aliases a variable (`x = var.x`) is noise; a local that *derives* (merging tags, computing names, sorting keys) keeps resources declarative.
- Provider-defined functions (providers may ship them, 1.4+) are dependencies, declared in `required_providers` like any other.

## 13. Scope: Variables, Locals, and Visibility

- **Variables** are the public scope: typed, described, validated. **Locals** are module scope, invisible outside; name collisions across files are module-level defects. Keep one `locals` block per concern (`tags`, `names`), not one giant block or scattered singles.
- Treat another resource's computed attributes as an API with a stability cost: prefer passing the statically known *input* through a local so a provider-side computed change does not ripple.
- **Data sources** are reads of other scopes: name them for the thing read (`data.aws_vpc.shared`) and pin selection with filters specific enough that a new matching object cannot silently change the plan (§5).
- Workspaces are **not** variable scope: `terraform.workspace` may select a name suffix and nothing more. Environment differences live in `.tfvars`, so environments differ by data, not conditional code paths.

## 14. Resource Lifetime: Create, Update, Destroy

- `create_before_destroy` only where the platform requires it for zero-downtime replacement, commented with the behaviour that forces it. Not a default: it wedges applies against unique-name constraints.
- `prevent_destroy` guards the irreplaceable (state buckets, DNS zones, key material) — a seatbelt, not a design; such a resource also needs a documented manual-removal procedure.
- `ignore_changes` confesses something else owns an attribute; each use names the owner in a comment (an autoscaler, an external controller). `ignore_changes = all` is forbidden: it makes the module create-only while keeping the appearance of management.
- Replacement triggers are explicit: `replace_triggered_by` (or `terraform_data` input changes) document *why* a change must rebuild, in a comment beside the block.
- Deletion is a feature: removing a resource is a planned destroy with a creation's review weight. The `removed` block (1.7+) with `destroy = false` stops managing without destroying.

## 15. Plan Size and State Growth

State size and plan graph size grow monotonically unless pruned. Every instance is a permanent state entry until destroyed: high-churn objects (per-build artifacts, per-user resources) belong in bounded, lifecycle-managed stores, not state — or their count is bounded (§5) and churn is the design's stated cost. `terraform_data`/`null_resource` bookkeeping entries are state bought to run logic; justify each in a comment or delete it. Outputs embedding whole resource objects duplicate them into every consumer's plan; export the specific attributes needed. Data sources re-read every plan (N sources, N API reads, §16); cache-stable reference data belongs in variables reviewed like code.
