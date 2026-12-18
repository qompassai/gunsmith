<!-- TIGER_STYLE_HCL.md — Independent language adaptation; no active scripts. -->
# Tiger Style for HCL

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0 · **Target:** HCL2 native, OpenTofu 1.13 / Terraform 1.15+
(Nomad/Packer in Detail Files) · **Line width:** 100 columns, subject to
the formatter · **Threshold:** one module purpose per file · **Platform:**
Arch Linux; configuration is portable text.

Independent adaptation of TigerBeetle's Tiger Style and Tiger Style for
Lua v1.0 — not an official standard. **MUST** = safety requirement;
**SHOULD** = default changeable with a documented reason. Where HCL is
silent, this guide states its policy as policy.

## The Contract

1. Preserve correctness, invariants, resource bounds, authority boundaries.
2. Make resource use predictable; optimize measured costs.
3. Make it easy to read, review, test, and maintain.

A module's "runtime" is real infrastructure, its "memory" is state, its
failures are resources created, destroyed, or stranded; its contract
(variables, outputs, blast radius) must read from source without running
it. Record **inputs → validation → plan (bounded, reviewed diff) → apply
of that plan → state commit**, and whether a failed apply leaves things
unchanged, partially updated, or needing recovery — and what recovery is
(re-plan, import, documented manual step).

## Language and Toolchain

HCL2 native syntax (blocks, attributes, expressions) is specified in
`hashicorp/hcl`; a JSON variant also exists (Detail Files). OpenTofu/
Terraform, Nomad, Packer, and Consul/Vault share the parser, differing in
vocabulary, functions, and evaluation. This guide targets the shared
language plus the OpenTofu/Terraform model.

Versions at time of writing: **OpenTofu 1.13** (1.13.0, 30 September 2026,
Linux Foundation) and **Terraform 1.15/1.16** (Business Source License).
They accept the same HCL for the common core and diverge at the edges
(OpenTofu's client-side state encryption and provider `for_each`;
Terraform's HCP-only features) — a module states which CLI(s) it supports
in its settings block and is gated on those, not on hope.

Driving facts: expressions are **declarative, not sequential**
(dependencies from references, not file order); values are **two-phase**
(plan-known vs apply-known — an unknown in a `for_each` key, `count`, or
validation fails at plan, by design); **state is the memory** (drift is
data; refresh behaviour is contract). Diver pairing, Arch commands, and
sources: Detail Files. A missing tool is a missing gate, not a passed one.

## File and Module Layout

Conventional files: `terraform.tf` (settings: `required_version`,
`required_providers`, backend), `variables.tf` (inputs, alphabetical, typed
+ described + validated), `locals.tf` (derived values, constants, bounds),
`main.tf` (resources/data, grouped by purpose), `outputs.tf` (alphabetical,
described), `providers.tf` when the module owns provider configurations.

One purpose per directory; children under `modules/<name>/`, same layout.
Lifecycle/meta-arguments live with their resource; data sources with
their consumers (or `data.tf` when many); generated files (`.terraform/`,
plans, state) are never source. A module not holdable in one sitting
splits by purpose, not resource type.

## Assertions: Validation Blocks

Validation is HCL's assertion system, evaluated at plan before any
provider runs:

```hcl
variable "instance_count" {
  type        = number
  description = "Fleet size for this tier, in instances."
  validation {
    condition     = var.instance_count >= 0 && var.instance_count <= 64
    error_message = "instance_count must be between 0 and 64 instances."
  }
}
```

- Every variable that admits a wrong value validates it: ranges, lengths,
  allowed sets (`contains([...], var.x)`), shapes (`can(regex(...))` where
  a shape genuinely is the contract, kept simple).
- `error_message` is for the operator at 3 a.m.: variable, permitted
  range, unit.
- Cross-field rules (A requires B; counts fit a CIDR) go in validation
  where other-variable references are supported (Terraform 1.9+, current
  OpenTofu; floor must say so), failing before expression evaluation;
  otherwise `check`/precondition/postcondition blocks carry them. A rule
  in a wiki is not a rule.
- No side-effecting functions or data-source reads in a condition.
- Delete unfailable validations; test failable ones to fail.

## Bound Everything

The blast radius is the bound. Name limits in `locals.tf`, enforce in
validation: instance count (`fleet_max = 64`); `for_each` set size
(`tenant_count <= 200`, on the input map's `length()`); CIDR breadth
(reject tenant prefixes broader than /16, via `cidrhost` arithmetic or an
allowed set); string lengths (names ≤ 63 chars, the consumer's real
limit); timeout/retry values (`health_check_timeout_seconds` in 1..30);
plan size (a plan touching > 50 resources stops for a second reviewer);
state growth (one state per bounded unit, not per planet). A bound
exceeded is a plan-time rejection with the author's message — never a
partial apply, never an operator editing the count "just this once"
without the validation moving too. Defaults sit at or below the bound.

## Control Flow: Conditionals, count, for_each


- **`for_each`** is the default multiplier: map or set of strings, keys are
  stable identities, removing an element removes exactly that instance.
  Keys must be plan-known — build them from configuration, never
  apply-time reads.
- **`count`** only for a homogeneous fleet whose instances are
  interchangeable. Its hazard — removing a middle element re-indexes and
  re-plans every later instance — is commented wherever `count` is
  chosen; `count` over anything with attached identity (disk, DNS record)
  is a finding.
- **Conditionals** (`cond ? a : b`) select values; one layer per
  expression is the review target. Nested ternaries become named `locals`
  (one per arm) or a local map keyed by the discriminant — preferred when
  the discriminant is enum-like.
- **`dynamic` blocks** are the last resort: acceptable fed a validated,
  bounded local; fed raw variable input they are an unreviewed code
  generator.
- **`for` expressions** carry their inputs' bounds and use `if` filters
  explicitly, not downstream emptiness.

## Error Handling

- **Authoring errors** (syntax, unknown references, type mismatches) fail
  `validate`/plan fast — this language's compile errors. A module that
  does not `validate` clean does not ship.
- **Plan-time contract failures** are designed errors: the operator sees
  the author's message. Never rely on a provider's downstream error for
  what validation could have caught.
- **Apply-time failures** (quota, API errors, eventual consistency) leave
  partial state: recovery is re-plan against refreshed state, so modules
  are idempotent in shape — every resource creatable by re-running the
  same plan logic, no hand-steps between failure and retry.
- `try()`/`can()` swallow errors into values: allowed at exactly one
  seam, probing an optional shape (`try(var.config.retries, 3)`) with the
  fallback named and intent commented. A `try` around a whole expression
  tree is error handling by blindfold.
- Function failures (`element()` out of range, `regex()` no match) are
  prevented by validation, not caught — except where the failure *is* the
  validation (`can(regex(...))`).

## Absence, Null, and Defaults

- `null` is absence: a variable set to `null`, an omitted object
  attribute, an unset resource argument (the provider then applies its
  own default — which the author has read, not assumed).
- A default is a contract decision: `default = null` = optional, absence
  meaningful; a concrete default = right for most callers; no default =
  caller must decide. The description says which.
- Test null explicitly (`var.x != null ? ... : ...`); `coalesce` also
  skips empty strings in some positions — read its contract before using
  it as a null check.
- `optional()` attributes model partial inputs honestly;
  `optional(attr, default)` states the fill-in at the type, where
  reviewers see it, instead of in scattered `try` calls.
- `[]` means "none, deliberately"; `null` means "not specified". Document
  which a module accepts; never silently equate them in validation.

## Numbers, Counts, and Units

- HCL numbers are arbitrary-precision decimals; providers narrow them. A
  count stored as an integer validates as a whole number in range
  (`floor(var.x) == var.x` plus bounds) at the module boundary.
- Units ride in names: `timeout_seconds`, `size_gib`, `rate_per_minute`,
  `retention_days`. A bare `timeout = 30` is a defect.
- Money and quotas: integers in minor units or named-unit numbers matching
  the provider's model; fractional cents in a float-shaped field are
  rejected by validation.
- CIDR/port arithmetic uses `cidrsubnet`/`cidrhost` with validated
  inputs, never string concatenation (`10.0.1.0/24` becomes `10.0.1.0/241`).
- Percent/ratio values state their basis: `cpu_threshold_percent = 80`,
  not an unnamed `0.8`.

## Values, Types, and Data Shapes

- Types are always written: primitives, collections, and structural
  `object({...})`/`tuple` with every attribute named. `any` only at a
  genuine pass-through seam, flagged in review with its reason.
- Conversions are automatic and silent (string↔number↔bool where
  unambiguous); where the distinction matters (a numeric-looking ID), the
  type pins it and validation defends it.
- Sets are unordered and deduplicated: right for identity collections
  feeding `for_each`, wrong where order is output.
- Objects beat maps-of-maps: `object({ name = string, size_gib = number })`
  fails at plan with the attribute named; `map(any)` fails at apply,
  somewhere, maybe.
- Locals that reshape inputs are the module's data layer — named, typed by
  construction, the only place raw input shapes survive into expressions.

## State and Mutation

- State is a build artefact with a blast radius: never hand-edited, never
  committed (remote backends are the default; local state in a repo is a
  finding), backed up by the backend's versioning where offered.
- Refactors move through code: `moved` blocks for renames, `import` for
  adoptions, `removed` for deliberate orphans — reviewable, in the plan.
  Hand `state mv`/`state rm` is the emergency lane, followed by the block
  that makes it permanent.
- There is no transaction across resources: any prefix of an apply must be
  a safe state (`create_before_destroy` where supported and downtime
  matters; dependencies ordered by references, not hope).
- Drift is reviewed, not auto-absorbed: a plan proposing changes nobody
  edited signals out-of-band change, provider bug, or a lifecycle rule
  fighting reality — read it before apply.
- `lifecycle` rules (`prevent_destroy`, `create_before_destroy`,
  `ignore_changes`) are contracts with the future operator, each commented
  with its reason; `ignore_changes` over an attribute the module also
  sets is a contradiction resolved at review.

## Module and Block Design

- A module is a function over infrastructure; its interface is small —
  variables a caller must understand, counted on two hands, is the target.
- Children compose by data (outputs → variables), never reaching into
  siblings — data sources reading sibling state couple the states.
- Resources group by what they jointly realise; one needing a paragraph
  of purpose is a child module asking to exist.
- Providers are passed in (`providers` meta-argument), not conjured in
  children; roots own theirs. Data sources carry plan-time cost/failure;
  a large search is a bound and a cost, named for what it enumerates.
- Outputs expose what other modules need (ids, addresses, computed
  names), each described; "the whole resource object" is a leaky
  interface, allowed only for a deliberate facade.

## Scope, Lifetime, Performance, Determinism

Root module = deployable unit (backend, state, blast radius); child modules
own no backend or state. Workspaces suit near-identical environments, not
divergent dev/prod shapes. State outlives code — upgrades plan cleanly
against previous state or ship `moved`/`import` bridges; the lock file is
committed and its diff read like a dependency diff; raising
`required_version` is a breaking change. "Memory" is plan/state size and
API fan-out, so `for_each` bounds are memory bounds; plan time is the
feedback loop; same config/state/provider/CLI must produce the same plan
(no `timestamp()`/`uuid()` churn). Full rules: Detail Files.

## Security

- **Secrets:** `sensitive = true` on variables and outputs carrying them;
  ephemeral values and write-only attributes (both CLIs, 1.10/1.11 era;
  state the floor in `required_version` when relying on them) keep
  secrets out of state entirely. Never literals in `.tf`, committed
  `.tfvars`, examples, or fixtures. Real `.tfvars` are `0600`, untracked,
  named as the secret-bearing artefact they are.
- **State is secret-bearing** until proven otherwise (attribute values,
  sometimes returned credentials): remote backends encrypted at rest,
  authenticated, least-privilege; OpenTofu client-side state/plan
  encryption where the backend cannot be trusted with plaintext. State
  access == infrastructure access; grant it like that.
- **Injection:** interpolation into `local-exec` commands, user-data
  scripts, and policy documents is injection. Validate inputs to the
  template's grammar (a hostname is a hostname regex; a shell argument is
  argv-shaped or quoted by `jsonencode`-equivalent discipline); heredocs
  in user-data are code in review.
- **Supply chain:** providers are executables — from the registry with
  lock-file hashes or a project-controlled mirror, never an unpinned
  local path in shared code.
- **Policy as a gate:** OPA/Sentinel policies run over the plan in CI; one
  that cannot fail the build is a comment. Applying identity is
  least-privilege per root; short-lived per-run credentials, not a master key.

## Filesystem, Processes, Concurrency

`.terraform/` and `*.tfplan` untracked, lock file tracked, crash logs
secret-bearing; plans applied promptly from their stated path or
discarded; `file()` paths relative to `path.module`. Gates in order —
`fmt -check -diff`, `init`, `validate`, reviewed `plan`, `apply
<planfile>` — each failure stops the line. State locking is mandatory
where offered; applies serialize per root module; references are the
happens-before edges, every `depends_on` commented. Full rules: Detail
Files.

## Naming, Formatting, Documentation

Conventions: resources/data, variables, outputs, and locals are
`snake_case` (role names `aws_subnet.tenant_a`; unit-suffixed variables
`retention_days`; value-shaped outputs `subnet_ids_by_tenant`; derived
locals `tenant_keys`); module directories and workspaces are kebab-case
(`modules/tenant-network/`, `prod-us-east-1`); files use the conventional
names above.

A name says what it is *for* (`app`, `tenant_a`), not what it is
(`instance1`, `temp2`), chosen for the thing's life — renaming is a state
event. Physical names may carry provider random suffixes; the logical
name is the contract. Tags/`Name` derive from the same variables, so
console and code tell one story.

One formatter: the consumer's `fmt` (`tofu`/`terraform fmt`, byte-identical
for the common core; the project gates on its chosen CLI). Canonical:
2-space indent, aligned `=`; argument order is the author's — identity,
configuration, meta-arguments last. `fmt -check -diff` gates; unformatted
fails review regardless of content. Never hand-format against it —
restructure the block. Heredocs/templates are content: indentation follows
the target grammar (`<<-` keeps output honest); read the rendered form.

Every `description` *is* the documentation: value, unit, permitted range
(mirroring validation), non-obvious change consequences (replacement,
blast radius). Comments (`#`/`//`; `/* */` sparingly) explain why — the
incident behind a lifecycle rule, why the bound is 64 not 65; restating
comments are deleted. READMEs generate from descriptions where a
generator is used; hand-write only purpose, failure modes, examples.

## Dependencies and Language Engineering

Providers pinned (`~>` with a floor, exact for high blast radius) through
the lock file — `>=` alone is an unreviewed upgrade subscription; modules
pinned to a version, git sources to a SHA or annotated tag, never a
branch. References are the dependency graph; `sensitive` propagates and
cannot be un-propagated; templates via `templatefile`/`jsonencode`, never
raw-JSON interpolation; the `null`/external-provisioner pattern is legacy
and re-examined before shipping. Full rules: Detail Files.

## Testing

Split evenly between validation and adversarial cases, in native tests
(`terraform test`/`tofu test`, `.tftest.hcl`); `validate` + `fmt` are the
floor, not the suite. Must-pass: fixture plans with expected counts and
key sets, boundary values, documented defaults and output shapes.
Must-reject: one past each bound, malformed CIDR, over-limit names,
unknown enum values, colliding `for_each` keys, sensitive-to-non-sensitive
outputs, drift fixtures, previous-version state. Full list: Detail Files.

## Review Checklist and Anti-Patterns

- [ ] Consumer and version floor declared; `required_version` matches.
- [ ] Every variable typed, described, validated; no `any` without a recorded reason.
- [ ] Defaults deliberate; required inputs required on purpose.
- [ ] `for_each` keys stable and plan-known; `count` justified in a comment.
- [ ] Secrets sensitive/ephemeral; no secret literals in source or examples.
- [ ] Providers and modules pinned; lock file committed and current.
- [ ] Counts, sizes, CIDRs bounded by named limits with validation.
- [ ] `fmt -check` and `validate` green; plan reviewed before any apply.
- [ ] No provisioner/`local-exec` interpolation of unvalidated values.
- [ ] Outputs described, sensitive ones marked; backend encrypted.
- [ ] Refactors as `moved`/`import` blocks, not hand state edits.
- [ ] Validation and adversarial tests both present and green.

Avoid: untyped variables; `count` over named things; a secret
as a default; `>=`-only provider constraints; hand-editing state to
"fix" a plan; `local-exec` string-built shell; nested ternaries for a
lookup; `try()` around everything; one state for the whole organisation;
`timestamp()` in a resource name; applying a fresh plan nobody reviewed.

**Final rule:** a reviewer should be able to identify the configuration's
limits, invariants, state transitions, resource owners, failure behavior,
and external capabilities without reverse-engineering hidden conventions.

## Detail Files

- `~/workspace/custom-skills/local-tiger-style-hcl/references/reference-module.md`
  — the complete provider-free reference module (per-tenant subnet plan:
  bounded validated inputs, stable `tenant/index` keys, deterministic
  CIDR assignment), its caller example with expected output, and the
  suggested repository layout. Open with `muse.read` when writing or
  reviewing a module against a worked example.
- `~/workspace/custom-skills/local-tiger-style-hcl/references/state-and-operations.md`
  — scope/workspaces, state lifetime and lock-file discipline,
  memory/performance/determinism, filesystem safety, gate sequence and
  concurrency/locking, provider/module pinning, language-specific
  engineering, and the full testing split. Open with `muse.read` for
  module boundaries, state operations, upgrades, or test design.
- `~/workspace/custom-skills/local-tiger-style-hcl/references/toolchain-and-sources.md`
  — Diver LSP/formatter/linter pairing, Arch Linux gate commands with
  versions at time of writing, Nomad/Packer/Consul/Vault divergences, the
  JSON syntax variant, documentation-example rules, and sources [H1]–[H6]
  (reviewed 2026-10-17). Open with `muse.read` for toolchain setup,
  non-Terraform HCL, or provenance.
