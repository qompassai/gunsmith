# State, Operations, and Dependencies

Detail for `TIGER_STYLE_HCL.md`: scope and state lifetime, memory/performance/determinism, filesystem and process/concurrency rules, dependency/language-specific engineering, and the full testing split.

## Scope and State Lifetime

- The **root module** is the deployable unit: backend, state, blast
  radius — one thing destroyable and rebuildable without surprising
  neighbours. **Child modules** own no backend or state; their scope is
  their inputs. A child that "also works standalone" is two modules
  sharing a directory — split it.
- **Workspaces** share one root and backend across named states: for
  near-identical environments (per-region replicas), not divergent ones
  (dev vs prod with different shapes = separate roots composing the same
  children). The workspace name is apply-time data; names derived from it
  are validated.
- No globals: variables are module-local, locals module-visible. Shared
  constants are a child module with outputs, or a deliberately read data
  file.
- State outlives code: an upgrade plans cleanly against the previous
  version's state or ships the `moved`/`import` bridge. "Destroy and
  recreate the world" is a migration plan only when said out loud and
  agreed. Long-lived states accumulate orphans: a periodic clean-checkout
  plan proposing changes is scheduled drift review, not vibes.
- The lock file (`.terraform.lock.hcl` — provider versions and hashes per
  platform) is committed, updated only by `init -upgrade` in a reviewed
  change, its diff read like a dependency diff.
- Backend migrations (`init -migrate-state`) are rehearsed against a copy
  with a rollback note; serial and lineage are the tool's business, the
  decision to move state is a reviewed change.
- Raising the `required_version` floor is a breaking change for callers on
  older CLIs, announced like one.

## Memory, Performance, Determinism

"Memory" is plan/state size and provider API fan-out: a `for_each` over N
keys plans N instances — graph, state entries, and refresh calls all scale
with N, so set bounds are memory bounds (a 10,000-key input map is a
10,000-instance profile whether pictured or not). Enumerating data sources
(all subnets, AMIs, users) are allocations of the same kind: filtered
server-side where supported, bounded by validation where not.
`templatefile` materialises strings in memory — size templates fed
external content, prefer on-disk files by path where supported. Splitting
root modules is the allocator's partitioning tool.

Plan time is the feedback loop; keep it fast. Provider parallelism stays
at the tool default unless measured; refresh is scoped (`-refresh-only`
for drift audits, targeted refresh where supported). Apply
`-parallelism` rises only with evidence the provider tolerates it; rate
limits are a bound with the provider's name on it. External reads (`http`
data sources, external programs) pay network latency per plan and fail
when the network does — cache by design (a committed fixture) or justify
per call. `terraform graph`/plan JSON is the profiler: read a slow plan,
don't endure it.

Same configuration, state, provider versions, and CLI version produce the
same plan. `timestamp()`, `uuid()`, changing external data, and unordered
iteration are either the documented point (a named rotation trigger) or
removed. Maps iterate in key order, string sets lexically, in tool
presentation — depend on no deeper order; sort collection outputs where a
consumer diffs them. `random_*` resources are state-stable randomness,
the sanctioned stable random name; an external random source per plan is
churn. Lock file plus pinned CLI make plans reproducible; a plan differing
between operators' machines is version skew first, mystery second.

## Filesystem Safety

`.terraform/` and `*.tfplan` are untracked; the lock file is tracked;
crash logs are secret-bearing until read. Plan files are artefacts with
owners: written to a stated path, applied from that path, deleted or
archived per retention — applied promptly or discarded (a stale plan after
the world moved is the classic self-inflicted wound; saved-plan staleness
checks help, process decides). `file()`/`templatefile()` paths are
relative to `path.module`, never the caller's working directory; reading
outside the module tree via `../` is reaching. Deliberate local state for
a scratch root lives outside repositories or in an ignored path, `0600`,
destroyed with its scratch purpose.

## Processes, Tooling, Concurrency

Gate sequence, in order, each failure stops the line: `fmt -check -diff`,
`init` (`-backend=false` for pure-validation environments), `validate`,
`plan` reviewed, `apply <planfile>`. `TF_LOG`/`TF_LOG_PATH` output is
secret-bearing, off by default in shared environments. Tool versions are
pinned (wrapper script or version file); operators on different minors
getting different plans is skew, not personality. The `external` data
source is a process boundary: pinned, reviewed program, JSON contract,
caller-owned timeout, no ambient authority beyond its inputs. `console`
is read-eval for expressions, not an apply path.

State locking is mandatory where the backend offers it (S3 native lockfile
/ DynamoDB-era, GCS, azurerm, peers); a backend that cannot lock makes a
single-operator artefact that says so in its README. Two applies against
one state are a process error: pipelines serialize per root module, the
lock error is the coordination signal, force-unlocking is a named, logged,
human action. Within an apply, references are the happens-before edges; a
resource that must exist first without referencing the other is a missing
reference or an explicit `depends_on`, each commented — sprinkled "to be
safe" it destroys the graph's information. Provider read-after-write is
eventual more often than hoped: a data source reading what the same apply
created is designed around (pass values through references), not retried
around.

## Dependencies

Providers are pinned in `required_providers` (`~>` with a floor, exact pin
for high-blast-radius roots) and resolved through the lock file; `>=`
alone is an unreviewed upgrade subscription. Provider upgrades are
changes: changelog read, plan diff reviewed against current state, one
provider per change where blast radius argues for it. Registry modules
pin to a version; git sources to a commit SHA or annotated tag, never a
branch; local path modules are the project's own, versioned with it. A
module's `required_version` floor is published contract; raising it is a
release-note event. Vendored providers/modules commit their provenance
(source, version, hash) — without it, an unauditable binary by another
name.

## Language-Specific Engineering

- **References are the dependency graph** (`aws_subnet.tenant_a.id` wires
  ordering and data flow). Stringly references lose both — pass ids
  through variables/outputs, producer named in the description.
- **`sensitive` propagates and cannot be un-propagated**; plan redaction
  follows the marks. Marking everything sensitive marks nothing (operators
  stop reading); marking nothing leaks.
- **`for_each` over `toset()`** for string sets, over a map when per-key
  data differs; name the collection so `each.key`/`each.value` read well
  (`local.subnets_by_tenant` → `each.key` is a tenant).
- **Refactor blocks:** an `import` block with a hard-coded id belongs to
  one migration and is removed when its state commit lands; `moved`
  blocks may live while old states might upgrade across them — the
  project picks a retention window.
- **Ephemeral/write-only mechanisms** (1.10+ era) are adopted where they
  remove secrets from state, floor raised to match — never silently
  relied on by a module claiming an older floor.
- **`check` blocks** assert runtime truths (health endpoint responds,
  certificate valid), warning or error per project posture — monitoring
  written in configuration, reviewed as such.
- **Templates:** `templatefile` with typed variables or `jsonencode` of a
  typed object, never interpolation over raw JSON text (corrupts on the
  first quote in a value).
- The `null` resource / external-provisioner pattern is legacy: re-examine
  any design reaching for it before it ships.

## Testing

Split evenly between validation and adversarial cases. Native tests
(`terraform test`/`tofu test`, `.tftest.hcl` run blocks, mocked or real
providers per project posture) are the vehicle; `validate` + `fmt` are
the floor, not the suite.

Must pass: `fmt -check` and `validate` green for every root and child; a
fixture-variable plan with the expected resource count and `for_each` key
sets; boundary values (0, the maximum, documented defaults when optional
inputs are omitted); output shapes and sensitivity marks as documented.

Must be rejected at plan, or handled as specified: a variable one past
each bound; malformed CIDR; a name one character over the consumer's
limit; unknown enum-like string; `for_each` keys colliding after the
module's keying transform; duplicate object keys; a sensitive value routed
to a non-sensitive output (the tool rejects it — the test proves the
mark); a hand-mutated state fixture (drift) proposing exactly the designed
correction and nothing else; previous-version state planning with only
the migration the release notes promised.
