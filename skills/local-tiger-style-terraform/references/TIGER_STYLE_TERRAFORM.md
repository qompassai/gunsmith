<!-- TIGER_STYLE_TERRAFORM.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Terraform

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0 · **Target:** Terraform 1.15 (OpenTofu 1.13 dialect-compatible), HCL2 native syntax · **Format:** `terraform fmt` output (two-space indent, aligned `=`) · **Review threshold:** ~70 physical lines per `.tf` file section · **Emphasis:** Arch Linux, remote state, no provider downloads at review time.

The "program" is a module, the "execution" a plan, the persistent mutable state the state file; nothing here needs a cloud account to review. Numeric limits, naming, and the example are this guide's policy, not HashiCorp/OpenTofu mandates.

## 1. The Tiger Style Contract

Every module and root answers in its own files, without oral tradition:

- **Inputs:** which variables exist, their types and accepted ranges, which are required. `variables.tf` is the complete list; a variable read from anywhere else is a defect.
- **Outputs:** which values are promised, their types and sensitivity. Outputs are the only way out (resources are unreachable); reaching into state is forbidden (§11).
- **Effects:** which resource types may be created, updated, or destroyed, and the maximum scale of each — the blast radius (§5).
- **Failure behaviour:** bad input fails at `terraform validate` or early in `terraform plan` with an actionable message (§7). Applying "successfully" into a wrong shape has failed the contract.
- **Ownership:** one root owns each resource's state entry. Shared infrastructure is consumed through data sources or remote state with a minimal published interface, never by two roots managing one resource.

A plan that cannot hurt production beats a fast plan; a fast plan beats a clever expression. Declare the lane first:

- **Module lane** (libraries): no backend block, no credentialed provider blocks, no environment-specific values. A module that names an account, refuses to parameterise a region, or will not take a CIDR as input is a root wearing a module's clothes.
- **Root lane** (programs): exactly one backend, provider configuration in one place, one `.tfvars` per environment, a reviewed plan artifact for every apply.

## 2. Language and Runtime Assumptions

- **Terraform 1.15.x** is the target (1.15.9 verified on the reference machine, 2026-10-17). Declare the floor per root/module as `required_version`; this guide's floor is `>= 1.7.0` because testing uses `mock_provider` (§28), and `>= 1.10.0` where ephemeral values are used (§18).
- **OpenTofu 1.13.x** (1.13.1 verified) reads the same HCL2 dialect for everything here; where the CLIs differ (state encryption details, registry hosts), name the difference instead of assuming interchangeability.
- **HCL2 native syntax only** for new work. JSON syntax (`.tf.json`) is a generation target, exempt from formatting rules, produced by a program and never edited by hand.
- **No provider is assumed.** Examples use the built-in `terraform_data` resource so they validate offline; provider resources follow the same rules with provider-specific schemas.
- Toolchain: `terraform-ls`, `terraform fmt`, `tflint` 0.64.0; no DAP/SCIP catalogued — the plan is the trace. Verified 2026-10-17: `terraform-ls` catalogued in Diver but **not installed** on the reference machine (others at `/usr/bin`); be correct without an LSP, its diagnostics a bonus, never the only gate. Pairing/Diver paths: Detail Files.

## 3. Module and Root Layout

`versions.tf` (version contract), `variables.tf` (inputs), `main.tf` (locals, data, resources), `outputs.tf` (described outputs), `README.md`, `tests/` (`*.tftest.hcl`, §28). Tree: Detail Files.

- After `main.tf` outgrows ~200 lines, split one subject per file by resource family (`network.tf`, `storage.tf`), never by resource (`bucket.tf`, `bucket2.tf`). File order means nothing to Terraform; do not encode meaning in it anyway.
- Roots add `backend.tf` (backend block only) and `providers.tf` (provider blocks only). Modules contain **neither**.
- `terraform.tfvars` holds non-secret environment values and is the only `.tfvars` committed. Secrets arrive by environment variable (`TF_VAR_*`), an encrypted file decrypted outside Terraform, or a secret-store data source (§18).
- Generated files are never edited by hand — except `.terraform.lock.hcl`, which *is* committed (§25).

## 4. Assertions: Validation, Checks, and Lifecycle Conditions

Terraform has no `assert` statement; three assertion systems, distinct failure times; use all three at the layer owning the invariant.

1. **Variable `validation` blocks** fail during input evaluation, before any provider call. Every constrained input gets one (example: Detail Files).
2. **`check` blocks** (1.5+) hold invariants belonging to no single input, evaluated at the end of plan and apply. A failed check **warns and does not halt** — monitoring-grade, not enforcement. Use checks for invariants worth surfacing continuously (cross-resource health, expiry windows); invariants that must *stop* a change go in validation or lifecycle conditions.
3. **Lifecycle `precondition` / `postcondition`** hold invariants involving resource attributes (computed values via `postcondition` with `self`). A precondition failure stops the apply before the resource changes — the home for "production retention may not drop below 30 days", which variables alone cannot see.

For all three: `error_message` names constraint, range, and reason (audience: the operator at 03:00; "Invalid value" fails). Assertions never mutate — reject, don't clamp. One invariant, one site; preconditions depend on validated values, not restated numbers.

## 5. Bound Everything

Every module names its maxima, as literals in validation blocks and prose in the README:

| Bound | Enforced by | Example ceiling |
| --- | --- | --- |
| Instances per `for_each` | validation on input collection `length` | 64 services |
| Replicas per service | variable validation | 16 |
| CIDR block size | validation with `cidrhost`/`netmask` arithmetic | no larger than /16 |
| Retention windows | variable validation | 7–365 days |
| Name lengths | validation with `length()` | 32 characters |
| Plan size | review rule | plan touching > 50 resources needs a second reviewer |
| Provider parallelism | `-parallelism` at apply | default 10; lower for fragile APIs |

Unbounded `for_each` is an unbounded loop: a pasted 4,000-entry map schedules a 4,000-resource apply. Reject oversized collections in validation, ceiling in the message. Data sources are inputs too — filter-bound, never fed unfiltered into `for_each`.

## 6. Control Flow: Expressions and Iteration

Conditionals choose values, not resource shapes. `for` keys are explicit; a filter that can silently drop everything needs a non-emptiness assertion (§4). `for_each` for identity, `count` only as a boolean 0/1 toggle; `aws_x.this[0]` outside its file is a smell — export an output. Module nesting past three levels needs a README diagram. `try()` only for a meaningful fallback; `can()` in validation, not arguments.

## 7. Error Handling: Fail at Validate, at Plan, or Never

Earliest first: `fmt -check`/syntax, `validate` (static, no credentials/state — every gate), `plan` (validation, preconditions, data reads), apply (provider failures). Forbidden: **silent success into the wrong shape** — unchosen defaults, `try()` swallowing missing keys, filters matching nothing; correct fallbacks are commented with their reason. Provider errors: stop, read partial state, re-plan; no `local-exec` retries (§20).

## 8. Absence, Null, and Defaults

`null` = omitted (provider default); `""`/`[]` = present. Caller-decided absence: nullable variable, `default = null`; indispensable variables set `nullable = false`. Sparse inputs use `optional(type, default)`; meaningful absence is `optional(type)` tested `!= null`, never truthiness. Absent outputs return `null`, stated in their `description`.

## 9. Numbers, Counts, and Units

Numbers serialise to providers as JSON: past 2^53 integers lose exactness, so large IDs are strings. Units in names and descriptions (`size_gib`); bare `size` is a defect. Percentages: one validated 0–100 convention, never mixed with fractions. Money: integer minor units or string decimals, never float. Count arithmetic validated for sign and ceiling (§5).

## 10. Collections and Data Shapes

Maps keyed by stable identifiers are canonical; convert lists to maps at the boundary (duplicate keys error — desired). Closed object types, not `any`; new attributes `optional()` first. Sets are membership-only; `sort(tolist(...))` where order shows. Keys are strings, numeric IDs stringified in visible `locals`. Splat/`count` tuples are legacy; export `for_each` maps.

## 11. State and Mutation

One locked writer per state; `-lock=false` only in documented recovery. Never hand-edit state: declarative `moved`/`import`/`removed` first, CLI surgery last; keep `moved` a full release cycle, refactor cited — rename without it is destroy-and-recreate. State holds secrets: encrypted, access-logged, never in tickets/chat/CI (§19). Drift means outside mutation: investigate, import or revert, never blind-apply.

## 12. Module and Function Design

A module is a function: inputs, outputs, resource effects, nothing else observable; new needs grow outputs, never reconstructed internals. Split unreadable modules by family into child modules. One function per step, named `locals`; alias-only locals are noise, deriving locals are the mechanism. Provider-defined functions are declared dependencies.

## 13. Scope: Variables, Locals, and Visibility

Variables public; locals module-private, one block per concern. Prefer static inputs via locals over computed attributes that ripple. Data sources named for the thing read, filter-pinned (§5). `terraform.workspace` selects a name suffix only; environments differ by `.tfvars` data, not conditional paths.

## 14. Resource Lifetime: Create, Update, Destroy

`create_before_destroy` only where the platform forces it, commented. `prevent_destroy` guards the irreplaceable, with a manual-removal procedure. `ignore_changes` names its external owner; `= all` forbidden. `replace_triggered_by` states why. Deletion is a planned destroy; `removed` + `destroy = false` stops managing without destroying.

## 15. Plan Size and State Growth

Instances are permanent state entries: high-churn objects go in bounded lifecycle stores, or are count-bounded (§5) with churn as stated cost. Bookkeeping resources justify themselves or go. Export specific attributes, not whole objects. Data sources re-read every plan; stable reference data belongs in reviewed variables.

## 16. Performance: Graph Shape and Refresh

Provider APIs dominate; the graph is the lever — independent resources parallelise to `-parallelism` (default 10), accidental `depends_on` serialises. `-refresh=false`/`-target` are diagnostics, not workflows. §5 ceilings keep plans readable. Split roots by tier/failure domain: smaller states lock, plan, and fail smaller.

## 17. Determinism

Same inputs, same plan. `timestamp()`/`uuid()`/`plantimestamp()`, unpinned `most_recent`, unfiltered data sources: removed or fenced (stored, changed deliberately). Maps iterate key-sorted; list order does not survive sets. The committed lock file pins provider builds. Real randomness: `random_password`/`random_id` in state, never `uuid()` in a local.

## 18. Security: Secrets and Privilege

Secrets out-of-band only; a secret in `.tf` is in git history forever. `sensitive = true` redacts display, not state/plan cleartext (§19). Ephemeral values (1.10+) keep credentials out of state/plans where supported. IAM `"*"` action/resource fails review. Workload identity over long-lived keys. Public exposure: one place, default closed, named so.

## 19. Filesystem Safety: State, Plans, and Workspaces

`.terraform/` is a deletable cache, never committed/shared. Apply executes a reviewed plan file (`0600`, deleted after; stale = re-plan). Local state: experiments only; shared work: locked encrypted remote backend, config committed, credentials from environment. `.gitignore` covers `.terraform/`, state, plans, `crash.log`, overrides, secret tfvars. Never `sed`-mutate `.tf`.

## 20. Processes and Shells: Provisioners and External Data

Provisioners last: unmodelled and unrollbackable, commented why, bound by `triggers`. `local-exec` single, quoted, idempotent; sizable scripts are versioned files under the shell guide. `external` JSON is trusted completely: pin the program, schema-check so missing keys fail the plan, keep it fast (no timeout). `terraform_data` replaces `null_resource`.

## 21. Concurrency: Locks, Parallelism, and Workspaces

The backend lock is the primitive: lock error = wait/coordinate; `-lock=false` is runbook recovery. Lower `-parallelism` for rate-limited APIs; raise only measured. Workspaces suit short-lived same-root instances, not environments — one backend per environment. CI serialises per root and applies the approved plan, never re-planning.

## 22. Naming

Labels name the domain thing, never type-repeated or positional. Variables/outputs `snake_case`, units in name, booleans as assertions. Modules named for capability, versioned, never by environment. Cloud names from one validated `locals` prefix pattern. One tag vocabulary merged from locals; missing tags are a finding.

## 23. Formatting

`terraform fmt` sole formatter (one CLI per gate); `fmt -check -diff -recursive` in gates, fixed by running fmt. One blank line between blocks. Heredoc content reviewed under its own language's guide. `.tftest.hcl` same gate.

## 24. Comments and Documentation

Comments explain **why** — `depends_on`, lifecycle exceptions, bound 64 not 60, `moved` expiry. READMEs: purpose, generated interface table regenerated in the gate, valid usage, §5 bounds. Descriptions: meaning, unit, null behaviour. Deprecations documented with replacement and removal version.

## 25. Dependencies: Providers and Modules

All providers in `required_providers`, `source` + bounded constraint; lock file committed, regenerated deliberately. Built-in provider: no version constraint, stated in `versions.tf` (§31). Registry modules exact-version, git SHA/tag, never branches. Provider upgrades isolated, one per PR. Callers configure providers; modules declare `configuration_aliases`.

## 26. Language-Specific Engineering

The graph is the semantics; fix modelling gaps before `depends_on`. Data-dependent `count` renumbers and cascade-destroys (§6). Computed values cannot feed `for_each`/`count`/plan preconditions. Sensitivity propagates; `nonsensitive()` needs an audited comment. `jsonencode`, never hand-quoted JSON. `show`/`state list`/`output` inspect, never fix.

## 27. Arch Linux Development

Verified 2026-10-17: terraform 1.15.9, OpenTofu 1.13.1, tflint 0.64.0; `terraform-ls` absent (§2). Experiment in scratch copies; offline review via built-in-provider modules; `TF_PLUGIN_CACHE_DIR` bounds downloads. Pin the CLI per repo (§17). Detail Files has commands.

## 28. Testing

Three gates, all offline-capable, all in CI and pre-push:

1. **Format and validate** (seconds, no credentials): `terraform fmt -check -diff -recursive`, `terraform init -backend=false`, `terraform validate`, `tflint`.
2. **`terraform test`** (`.tftest.hcl`, 1.6+): `command = plan` runs exercise validation, preconditions, and outputs without touching infrastructure, split half validation, half adversarial. Validation runs accept documented boundary values (64 services, 16 replicas, 365 days); adversarial runs push one step past each boundary and name the expected failure in `expect_failures` — a run expecting failure and getting success is the test catching a missing contract. `mock_provider` (1.7+) extends this to unavailable providers; apply-mode runs use mocks or a dedicated sandbox account, never production.
3. **Plan review** (human gate): a named reviewer reads the plan for what tests cannot see — destroys, replacements, exposure changes (§18) — before apply.

Tests are formatted/linted like configuration (§23); happy-path-only "plan succeeds" is a labelled smoke check.

## 29. Review Checklist

- [ ] Lane declared; the module's surface is exactly its variables and outputs.
- [ ] `required_version` and every provider pinned; lock file committed and current.
- [ ] Every variable typed, described with units, `nullable` decided deliberately.
- [ ] Every constrained input has a `validation` block with an actionable message.
- [ ] Cross-field invariants sit in `check` blocks or lifecycle preconditions.
- [ ] Bounds named (§5) and enforced; `for_each` collections length-checked.
- [ ] Identity iteration uses `for_each` with stable keys; `count` only toggles.
- [ ] No secrets in committed files; sensitive flags set; ephemeral values where supported.
- [ ] Least-privilege policies scoped; public exposure behind one named, default-closed switch.
- [ ] Refactors use `moved`/`import`/`removed` blocks; no hand-edited state.
- [ ] No `timestamp()`/`uuid()`/unpinned lookups feeding resource arguments.
- [ ] `fmt -check`, `validate`, `tflint`, and adversarial `terraform test` runs pass.
- [ ] The plan itself was read by a human for destroys and replacements.

## 30. Anti-Patterns

`count` over named things (§26); a module with a backend/credential block; `any`-typed structured variables; `try()` everywhere; stringly-typed references; `local-exec` as integration (§20); copy-pasted roots with conditionalised tfvars differences; laptop applies against shared state (§19, §21); `ignore_changes = all` (§14); committing `.terraform/`, state, plans, or secret tfvars (§19). Full list with rationale: Detail Files.

## 31. Reference Module

Bounded **service registry** on only the built-in provider (`terraform_data`); `init`/`validate`/`terraform test` run offline — version contract (§2, §25), validated variables with collection bound (§4, §5), stable-key `for_each` (§6, §10), precondition invariant (§4), sorted deterministic outputs (§17), half-adversarial tests (§28). Full five files and extraction contract (`####` heading = target file): Detail Files.

## 32. Suggested Repository Layout

Many roots per repo (`infra/roots/<env>/`, own backend/lock/cadence, §21) composing `infra/modules/<name>/`; modules never live inside a root — that is composition by copy-paste (§30). Full tree: Detail Files.

## 33. Sources

Family Tiger Style structure (primary: TigerBeetle), adapted to Terraform's documented semantics; the earlier Diver draft was untrusted, nothing carried forward without a primary source. [T1]–[T8], reviewed 2026-10-17: Detail Files.

**Final rule:** a reviewer should be able to identify the module's inputs, bounds, effects, state owner, and failure behaviour from its files alone — and the plan should hold no surprises the files did not promise.

## Detail Files

- `references/REFERENCE_MODULE.md` — §31 verbatim: the complete service-registry module (all five files) and what it demonstrates. Open with `muse.read` when building or validating a module against the worked example.
- `references/ENGINEERING_DETAIL.md` — §3 tree, §4 example, §§6–15 in full (expressions, errors, null, numbers, collections, state, scope, lifetime). Open with `muse.read` for those topics beyond the summaries.
- `references/OPERATIONS_DETAIL.md` — §§16–26 and §30 in full (performance, determinism, security, filesystem, provisioners, concurrency, naming, formatting, docs, dependencies, anti-patterns). Open with `muse.read` for those topics.
- `references/TOOLCHAIN_LAYOUT_SOURCES.md` — toolchain pairing table with Diver paths, the verified Arch Linux baseline and commands (§27), the suggested repository tree (§32), and sources [T1]–[T8] with provenance (§33). Open with `muse.read` for toolchain setup, machine verification, repo scaffolding, or citations.
