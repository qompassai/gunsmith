<!-- TIGER_STYLE_REGO.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Rego

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0 · **Target:** Rego v1 / OPA 1.x (1.21.2 on primo, 2026-10-17) · **`opa fmt` output is canonical; hand-measure nothing against it** · **One reason per rule**; a body not holdable in one look is split · Arch emphasis; policies platform-neutral, evaluators pinned

Adapted from the Lua/Python guides; the product is a *decision* other
systems act on. Plain Markdown, no remote assets or scripts. Examples,
census, bundle mechanics, sources: detail files.

## 1. Contract

Independent adaptation of TigerBeetle's Tiger Style and the supplied
**Tiger Style for Lua, version 1.0**; not an official TigerBeetle standard.
Hierarchy: (1) correctness, invariants, bounds, authority; (2) predictable
resource use; (3) readable, reviewable, testable implementation.

A policy is a **pure decision function over documents**: `input` + `data`
in, a value (allow/deny, reasons, partial object) out, revealing accepted
shapes, data read, failure outcomes, maximum work, postcondition. `opa
check` compiling is evidence, not a substitute for adversarial tests.

**MUST** = safety requirement. **SHOULD** = default changeable with a
documented reason. Language facts and project policy are separate; the
numeric limits, default-deny posture, and message rules here are guide
policy, not OPA mandates.

Per policy record: **input contract → data contract → rules → decision
shape → refusal for malformed input → evaluation bound**, covering
well-formed, shape-violating, and unanticipated input, so a reviewer needs
no reverse-engineered conventions.

## 2. Dialect and Toolchain

**Rego v1** only for new code: `if` rule bodies (`allow if { … }`),
`contains` partial/set rules (`deny contains msg if { … }`), `every x in
xs { … }` universals. `import rego.v1` / `import future.keywords` are v0
shims: new policies omit them; a migrating v0 package says so in its
package comment until conversion completes.

Census (primo, 2026-10-17, Arch `open-policy-agent 1.21.2-1`): `opa
version` reports 1.21.2. OPA may run as server, library, sidecar, or via
`conftest`; this guide binds the author, not the embedding. Regal is LSP +
linter; `opa fmt` formats; `opa check` compiles. At census `regal` and
`conftest` were absent on primo — `opa check`/`opa test` were the runnable
gates, Regal unavailable not passed; a missing tool is a missing gate. No
DAP in Diver; debug via `opa eval` and scratch-copy `trace()`, never
committed. Detail: `toolchain-bundles-and-operations.md`.

## 3. File and Package Layout

One file, one package; a package may span files (decisions/helpers/
constants), same `package` clause each. Order: `package` (dotted
owner-first, `qompass.deploy`); `# METADATA` (§13); sorted minimal imports;
entry `default`; entry rules; helpers, then functions; constants at the end
or above their only user — one idiom per package.

The first file's package comment states the contract (§1). Tests live in
`<name>_test.rego` beside it (§14). Files are `lower_snake_case.rego`
matching the package tail or decision (`deploy.rego`). Suggested repo
tree: `reference-module-and-layout.md`.

## 4. Assertions: Defaults, Check, Tests

No `assert` statement; assertion is threefold:

1. **`default` rules are the contract's floor** (`default allow := false`).
   No default = some inputs answered with silence; silence is never
   load-bearing.
2. **`opa check` is the compiler gate** (type/reference, unknown functions,
   unsafe variables). Unsafe variables = ungroundable variables refused:
   design feedback, not to route around with production `with`.
3. **Tests are executable assertions** (§14): a believed property is a
   `test_` rule or a hope.

Unused imports/locals: Regal's domain, else review's. Comment invariants
are also mechanical (test or default).

## 5. Bound Everything

The **caller** bounds documents (bytes, depth, count) before evaluation;
the **policy** keeps work proportional — no amplifying bounded input into
unbounded evaluation.

| Resource | Example | Exhaustion |
| --- | --- | --- |
| Input size | 256 KiB JSON | Caller rejects pre-evaluation. |
| Input depth | 32 | Caller rejects. |
| Collection items | 4,096 | Caller rejects; policy never counts past caps. |
| Data size | Deployment-owned, reviewed | Growth is a bundle-review change (§9). |
| Iteration | Input/data collections only | No generated cross-products (§11). |
| Deny reasons | One per violated rule | Flood = caller bug; sets deduplicate. |
| Evaluation time | Caller deadline, ms stated | Timeout → deny at entry point. |

Examples, not defaults; derive from the protected system's budgets. Banned:
nested iteration over two large collections without an equality join; a
set-materialising comprehension per element of another set; recursion over
untrusted depth (§10). Timeout "no decision" always resolves to **deny**.

Memory follows: comprehensions materialise (nested over two inputs →
N×M). Large `data` is indexed at load; walking a 100k-entry array per input
element wastes it — join on equality keys. Partial sets/objects accumulate
every match, so deny messages are a function of violation class, not each
element. The caller cap is the root bound; state non-obvious derivations
in the package comment.

## 6. Control Flow

Declarative: no statement order; a body is a conjunction succeeding when
every expression is true with all variables grounded.

- Order bodies for reader/indexer: cheap discriminating `input`
  equalities first, expensive comprehensions last.
- **One reason per rule**: five causes, five `deny contains` rules.
- `else` only for ordered fallbacks (function tiers); branches that could
  all fire are several rules. Complete rules yielding several values for
  one input error, not merge.
- `every` for universals, not helper + `not` (correct only if helper total, §7).
- Functions pure, positional, one output; one secretly reading half of
  `input` is a rule with extra steps — pass what it needs.

## 7. Undefined, False, Errors, Deny

Three outcomes never blur: **a decision** (entry yields a value);
**undefined** (no value — normal for helpers, contract breach at an entry
point unless a `default` converts it); **evaluation error** (conflicting
complete-rule values, provoked built-in error such as `object.get` misuse
or division by zero, function cycle — a bug or hostile shape; the caller
maps error → **deny**, recorded in the contract).

Three states, not two: a **defined value** including `false`, `0`, `""`,
`[]`, `{}`; **undefined** (missing key, body never succeeded, no function
branch); **`null`**, a value like any other.

Malformed input gets shape rules producing deny reasons — never undefined
field references plus hope. Undefined-because-garbage and
undefined-because-absent look identical to the evaluator; a validation rule
naming the shape violation separates them, tests prove both (§14). Prevent
built-in errors on valid input: guard divisions, `object.get(obj, key,
fallback)` where absence is legal, index after membership/count checks.

- Entry contract states which states callers can receive.
- `x == false` ≠ "x undefined"; test both. `not input.flag` requires `flag`
  total; else test absence explicitly (`object.get(input, "flag", false)
  == false`). One idiom per package.
- Optional fields: documented, with the absent-case decision written down.
- Missing `data` is louder than missing input: a failed allowlist load
  denies everything — exactly what default-deny over missing data does.
  Verify with `with data as {}`.

`not x` means "x cannot be proved from what is here", not "x is false" —
the most expensive misreading in Rego. Discipline: shape rules deny
malformed input by class (missing/non-string `image_tag` is itself a
denial); decision rules then compare now-total fields; `not` appears only
over total-after-shape rules or helpers defined for every contract input.
Canonical worked bug: `undefined-negation-and-with.md`.

## 8. Numbers, Units, Data Shapes

- Numbers are JSON numbers as 64-bit floats; integers exact only to 2^53.
  Larger counts/sizes/IDs travel as strings or split.
- Counts as counts: `count(xs) > max_items`, the constant named (§10) and
  its value stated in the contract (§5). Units in names and contract:
  `timeout_ms`, `size_bytes`, `rate_per_minute`; a bare `timeout` is a
  caller bug shape rules reject for ambiguity where the platform allows.
- `/` is float division, never truncating. Integer domains validate
  `x == floor(x)` integrality if fractional input must be rejected, not
  silently compared. Money is integer minor units or string decimal;
  comparing float prices compares rounding errors.
- **Sets** are the native policy output (`deny` = deduplicated, unordered
  reasons); a list where order is meaningless invites dependence on an
  accident. **Objects** model records; partial objects merge by key and
  conflicting values for one key are an evaluation error. **Arrays** are
  ordered; preserve or sort, never assume the producer sorted.
- Comprehensions build from bounded sources; comprehension-of-comprehension
  is a review finding — name the intermediate helper. Prefer
  `object.get`/`union`/`remove`; `object.union` conflicts resolve to the
  second argument — state that where contractual.
- Validate shapes before logic (§7): presence, types, caps as dedicated
  rules, so decision rules read as decisions.

## 9. State, Data, Lifetime

Rules mutate nothing. State is `input` (per-evaluation, untrusted, §12),
`data` (loaded documents and rules, versioned as bundles; data changes are
deployments), and the caller's world, which the policy never writes — a
policy needing an effect is in the wrong language; the caller acts.

Mutation discipline is change discipline: a data edit is reviewed like a
rule edit when meaning depends on it (an allowlist *is* a rule across two
files); a rule edit silently changing data's meaning is a finding.
Accumulating objects are definitions; conflicts are errors.

- Policy lifetime = guarded system's. Deleting a deny rule needs the
  evidence adding one did (contract, test change, reason in commit).
- Bundle revision is observability: a decision untraceable to a revision
  is unauditable. Build/signing/distribution:
  `toolchain-bundles-and-operations.md`.
- Deprecation: callers migrate, default flips to deny for the old shape,
  then the rule goes. "Deprecated but still allowing" is a finding.
- Expiring data carries `expires_unix_ms` in the document, compared
  against caller-supplied `input.now_unix_ms` — never the evaluator clock.

## 10. Rules, Functions, Scope, Language Engineering

- Entry rules few, decision-named (`allow`, `deny`, `decision`); helpers
  state their proposition (`image_pinned`).
- Constants are literal rules (`max_replicas := 10`) in the policy, not
  `data`, unless ops tune without a release — then contract-named data,
  `object.get`-guarded so missing data denies (§7).
- Functions: explicit parameters, one value, total over their domain or
  documented undefined cases; unguarded calls are the bug.
- One-user helper: inline unless naming teaches. Three-user: name, test.
- Recursion only for genuinely recursive `data` trees with a stated depth
  bound; input-controlled depth is evaluation denial-of-service.
- `input` is the request, `data` the world; reference
  `data.<owner>.<package>` explicitly. `import data.qompass.shared` is a
  dependency, reviewed as one (§13). Package/entry-rule renames are
  breaking changes, scheduled like ones.
- No local shadowing a rule name (legal, banned): the reader's model of
  which `deny` is which is a safety property. `xs[_]` for
  membership/existence; bind `x := xs[_]` where the element is used.
- **Complete vs partial**: complete yields one value or undefined; partial
  contributes to a set/object. Wrong choice = evaluation error or a
  silently-singleton set. The entry shape decides.
- Ground variables positively before negation, two-unknown comparisons, or
  the head. `in` reads three ways — arity says what you mean; bind names,
  not `_`, where the element matters. `some` locals document dense bodies.
- `trace()`/`print()`: scratch-copy debugging only, banned committed
  (stderr every evaluation; Regal flags both). `:=` declares and errors on
  rebinding; `=` unifies. New locals use `:=`.
- Lay `data` out keyed by the discriminator rules join on (object keyed by
  tenant, not an array of tenant records) so indexing works (§11).

## 11. Performance and Determinism

Measure with `opa eval` on representative documents and deployment
profiling. The evaluator indexes equality-discriminating bodies; hot rules
put the discriminating `input` equality first. `count()` over a large
collection per element of another is the classic quadratic — hoist into a
helper evaluated once per query. Prefer built-ins (`startswith`,
`glob.match`, `net.cidr_contains`); semantics are native and documented
(`regex.match` is RE2, no backtracking). `opa build -O` changes
performance, never meaning; only-behaves-optimised hides a bug — test
unoptimised. Obviously proportional cost beats clever hidden cross-products.

Same `input` + `data` + bundle → same decision, forever. Banned in
decision paths: `time.now_ns`/evaluator clock (time via `input` or not at
all), `http.send`, `rand.int`. Sets/objects are unordered; OPA's total
order stabilises serialisation, but a sorted-list contract calls `sort`.
Compare counts/integers, not computed floats (floats need a stated
tolerance). Logs with bundle revision + input hash make decisions
replayable in a test.

## 12. Security

- **Input is hostile until shaped**: §7 shape rules are the perimeter, §5
  caller caps its walls. Evaluation exhaustion (deep nesting,
  cross-products, recursive helpers) is denial-of-service; defence is
  structural, not a bigger timeout.
- `http.send` is an exfiltration/SSRF surface in a decision function; a
  policy calling it is reclassified a service and reviewed as one.
- Secrets never live in committed `data`: a bundle reaches every
  evaluator, so treat it as public inside the trust boundary; credentials
  stay in the caller's world.
- `io.jwt.decode` parses without verifying — not authentication. Verify
  with `io.jwt.decode_verify`, expected issuer/audience in constraints,
  key source named in the contract.
- Bundles signed or pinned where supported: a writable policy path is a
  root shell with extra steps.
- Deny messages may reach the attacker: name the violated rule class,
  never internal data values, unhit thresholds, or stack detail.

Filesystem/process/concurrency: `toolchain-bundles-and-operations.md`.

## 13. Naming, Formatting, Comments, Dependencies

| Element | Convention | Example |
| --- | --- | --- |
| Package | dotted lower snake, owner first | `qompass.deploy` |
| File | lower snake, package tail | `deploy.rego` |
| Entry rules | the decision's words | `allow`, `deny`, `decision` |
| Helpers | proposition asserted | `image_pinned` |
| Functions | verb/noun phrase, snake_case | `parse_port`, `quota_for` |
| Constants | the bound carried | `max_replicas` |
| Tests | `test_` + case | `test_deny_latest_tag` |
| Deny messages | stable, class-naming | §12; they are an API |

Deny messages are versioned surface, consumed programmatically and read by
operators; rewording breaks matchers. Prefer stable reason codes, human
string beside them.

`opa fmt` is the only formatter; its output (tabs, its alignment) is the
standard, gate-checked (`opa fmt --fail`). Hand-formatting against it
hides semantic diffs.

Package comment = contract, before the rules. `# METADATA` (descriptions,
entrypoints, JSON Schemas under `schemas:`) is its machine rendering;
disagreement is a finding. Rule comments state *why*, never restate the body.

Cross-package imports are dependencies (owner, version), riding the
bundle, never a relative path escaping the repo. Shared `data.lib` helpers
follow this guide fully, versioned with importers. Built-ins are the
standard library: prefer them (§11), pin OPA in deployment, state any
load-bearing minimum version in the package comment. Fixtures/`with` data:
synthetic, bounded, reviewed.

## 14. Testing

`test_` rules in `<name>_test.rego`, run by `opa test`, are half the
deliverable — about half validation, half adversarial.

Validation: happy path per entry; each deny on minimal input (one violating
field); boundaries (at cap allows where stated, one past denies).

Adversarial: malformed shapes (missing, wrong type, `null` for a string)
deny, never error; absence attacks (missing `image_tag` denies unpinned);
empty collections/strings, zero/gigantic counts (caller cap at the caller,
policy at the cap here); empty `data` denies; join-key collisions do not
widen access. Tests name their case, pin their world with `with`, assert
the decision or exact deny set — not merely "some deny exists" unless the
contract is that loose.

`with` replaces `input`/`data` (or a subtree) for one expression. Every
test pins its whole world; ambient test data tests fixtures, not policy.
Mock the smallest world exercising the case. Production `with` is banned —
a finding on sight. `count(deny) == 1` is the weakest assertion, only where
the message embeds a computed value checked elsewhere. Examples:
`undefined-negation-and-with.md`.

## 15. Review Checklist and Anti-Patterns

- [ ] Package comment: input/data/output contract, bounds, refusal behaviour.
- [ ] Explicit `default` resolving to deny at the entry point.
- [ ] Malformed input denies; no evaluation errors on valid or shape-invalid input.
- [ ] One reason per deny rule; messages stable, class-naming, leak-free.
- [ ] No clock/random/network built-ins in decision paths; time via `input`.
- [ ] Iteration bounded and join-shaped; no hidden cross-products.
- [ ] `not` only over total rules or contract-narrowed input.
- [ ] Counts as integers, units in names, no float money.
- [ ] Tests: allow path, each deny reason, boundaries, malformed shapes, empty data.
- [ ] `opa check`, `opa fmt` check, `opa test` green; `regal lint` green where installed.
- [ ] Exceptions name owner, reason, evidence, review date.

| Avoid | Prefer |
| --- | --- |
| Allow-by-silence (no default) | `default allow := false` + explicit allow rules. |
| One giant `deny`, five causes | One small `deny contains` per cause. |
| `input.tag != "latest"` as sole pin check | Presence + type shape check, then compare (§7). |
| `time.now_ns` in a rule | Caller-supplied `input.now_unix_ms`. |
| `http.send` in a decision path | Caller fetches; policy decides. |
| Two big collections compared pairwise | Equality-keyed join, or `data` keyed for it. |
| Hand-formatted Rego | `opa fmt` output, gate-checked. |
| Committed `print()`/`trace()` | Scratch debugging; tests as evidence. |
| Deny messages embedding input values | Stable class-naming messages (§§12–13). |
| Editing a built bundle | Edit policy; rebuild bundle. |

## Detail Files

Beside this file in `references/`; open with `muse.read`.

- `undefined-negation-and-with.md` — canonical undefined/negation bug
  worked in full; `with` mocking discipline and examples. Open when
  reviewing a `not`, a missing-field case, or writing tests.
- `reference-module-and-layout.md` — worked deployment-gate pair
  (`deploy.rego` + seven `test_` rules), its deliberately minimal
  shape-rule caveat, suggested repository layout. Open when starting a
  policy from the example.
- `toolchain-bundles-and-operations.md` — toolchain pairing and Diver
  paths, 2026-10-17 primo census, Arch validation recipe,
  filesystem/process/concurrency discipline, bundle build/signing/
  distribution, sources [S1]–[S3]. Open when setting up gates or shipping
  a bundle.
