---
name: local-nanolize-run
description: "Run a nano-freeze/1 rewrite: a repository rewritten from scratch into a compact implementation whose selected behavior is proven against checks frozen on the original, under a deterministic verifier neither the author nor the test designer can move. Covers the capability census and Owner feature selection, check strengthening with the per-capability knock-out census, the hash-bound freeze, blind author / blind test-designer roles, sentinel-pair verification with the paper's three-status delivery, and the refusal gates R-1 to R-7. Use when asked to nanolize a repo, shrink or rewrite a codebase while preserving behavior, freeze behavior checks before a rewrite, run a knock-out census on a test suite, or design a verified-compact rewrite of an estate tree."
metadata:
  content_label: sfw
---

# Nanolize Run — verified-compact rewrites under nano-freeze/1

## Purpose

One job: rewrite a repository from scratch into a compact
implementation that provably preserves the behavior the Owner
selected — where "provably" is a property of the tooling, not of any
worker's honesty. The author never sees the checks, the test designer
never sees the new code, the checks freeze under the verifier's sole
control before any new code is tested, and every verdict is bound to
content hashes.

Origin: adapted 2026-12-08 (Owner ruling) from Chen, Mao, Ge, Ren et
al., "nanolize Code with Agents" (NVIDIA Research, arXiv:2612.10354v1).
The estate imports the paper's verification mechanisms — frozen checks,
the knock-out census, the sentinel pair, hash-bound passes — and keeps
its own stronger law where the paper has none: provenance and licence
discipline, and the Owner's eye as the final quality gate. Review and
design of record: `~/workspace/nanolize-review-20261208/REVIEW.md`.
Protocol detail: `references/protocol.md`. What was and was not
consulted: `references/provenance.md`.

## When this applies — and when it refuses

A run is an Owner-gated event, not a service. The refusal gates are
hard: if one trips, the run stops at the census and the refusal is the
deliverable.

- **R-1. Live-config trees** (Diver) without a separate, specific Owner
  ruling naming the run — the default is no.
- **R-2. Wire-pinned surfaces whose consumers are not in the check
  net** — if a behavior has a consumer the frozen suite cannot
  exercise (a live client, a deployed service, a published crate's
  downstream), refuse until the consumer is in the net or the
  capability is whitelisted out of scope.
- **R-3. Safety gates and authorisation surfaces** (ache's `decide()`,
  phlowgard) under feature selection — and under all-features scope
  only with the safety surface's own gate battery added to the frozen
  suite by name.
- **R-4. Trees under an active landing train or with unattributed
  worktree state** — git-wip-guard governs; a rewrite multiplies
  attribution problems.
- **R-5. Thin-suite trees where the knock-out census cannot be made
  to detect the leaves** — if honest check-strengthening fails, the
  freeze is invalid and the run stops. A rewrite validated by a net
  that cannot see a feature die is worse than no rewrite: it
  manufactures confidence.
- **R-6. Third-party-provenance targets** under the paper's
  read-only-source rule, and any target whose licence posture is
  unresolved under estate law (see N-2).
- **R-7. Trees inside a standing stand-down or pause scope** (e.g.
  character trees during the character pause).

## The protocol (nano-freeze/1)

Roles: **Owner** (feature selection, all authorisations, final
quality gate), **host** (capability census), **test designer** (blind
to new code), **author** (blind to checks), **verifier** (the Rust toolset
— deterministic code, never a model), **controller**
(a phlow workflow or a Pax-dispatched lane set under the standard
clause set).

- **N-1. Capability census first.** The host produces the census
  artefact: the feature tree with per-feature source-token counts
  (the toolset's `sizecensus` operation) and dependency edges. The Owner selects
  target capabilities on it; foundations and required dependencies
  stay locked. No census, no run.
- **N-2. Source access, split by provenance.** For the estate's own
  code the author may hold read-only reference access to the original
  (the paper's rule; copying, importing, or executing it is barred).
  For any target with third-party provenance, estate clean-room law
  governs: the author works from the behavioral specification only,
  and the spec is built from public contracts. The run record states
  which rule held.
- **N-3. Strengthen, knock out, then freeze.** The test designer
  adapts existing checks onto public interfaces on the ORIGINAL tree
  and adds checks where coverage is missing. The toolset's
  `knockout` operation
  then disables each selected capability leaf in an isolated copy and
  reruns the suite: a leaf the suite cannot see die obliges new checks
  before freezing. The `freeze` operation snapshots the suite (check
  files copied into the freeze directory, sha256 per file), records
  the baseline from repeated runs on the original (a check that does
  not pass every run is excluded and named, never silently dropped),
  and refuses to freeze a stale census or an undetected leaf.
- **N-4. Rewrite blind.** The author builds the new implementation
  from the behavioral specification in a fresh workspace. Test files
  and commit history are blocked. Whitelisted files (data tables,
  kernels, toolchain configs) pass through unchanged; their hashes
  ride in the freeze manifest.
- **N-5. Verify under the freeze.** The toolset's `verify` operation copies the
  candidate into a sandbox, replaces any candidate-supplied checks
  with the frozen copies, injects the sentinel pair, and runs the
  suite. A candidate that carries altered frozen check files is
  INVALID (tamper, not repair). Failure feedback to the author is
  summaries only — failing check id, status, exception line — never
  check code. Repairs are bounded; correctness outranks size, and no
  selected feature is ever dropped to shrink.
- **N-6. Hash-bound delivery.** The verdict binds to the candidate's
  content hash; any post-pass edit voids the pass
  (`verify --validate-pass`). Delivery is a candidate branch plus
  the verification report. Landing is a separate Owner ruling under
  D-1304 discipline. A run never touches the original checkout.

## The sentinel pair (estate-wide, not just here)

Every verify run — and, per the AGENTS.md verifier-clause extension
(Owner adopted 2026-12-08), every estate gate battery — carries two
verifier-owned hidden checks: one engineered to pass, one engineered
to fail. If the must-fail sentinel passes, the must-pass fails, or
either is missing or modified, the run is **INVALID**: not PASS, not
FAIL — void, and re-run before any verdict rests on it. Planted-error
controls prove a gate can see a defect; the must-fail sentinel proves
the harness executed at all. Sentinels are verifier-owned: the lane
under verification does not choose, preview, or edit them.

## Delivery statuses

The paper's three statuses, adopted verbatim, recorded *in addition
to* the estate's per-gate TRIPPED / HELD-UNTESTED / NOT RUN
bookkeeping — never instead of it:

- **Succeeded** — all frozen checks pass, no unverified items.
- **Completed with gaps** — executed checks pass; gaps remain
  (excluded flaky checks, unresolved items). Read this as its own
  status, never as a pass.
- **Delivered with failures** — frozen checks failed; the failures
  are named in the report.
- **INVALID** (estate addition) — the run's evidence is void:
  sentinel trip, frozen-check tamper, or unreadable harness output.

## Size discipline

Size is a soft objective, secondary to behavior — and estate-side it
is tertiary, behind behavior *and* the Owner's quality gate. A
rewrite that passes every check and reads badly is a failed rewrite
here. `sizecensus` uses one deterministic token measure on both
trees (source + config; checks and whitelisted files excluded), so a
reduction figure is a property of the trees, not of the counter.

## Toolset

Of record: the estate's Rust toolset — the `nanolize` library
crate plus its thin CLI, at `~/workspace/nanolize-tool-20261208/`
(build + gate record: its RECORD.md; absorption record: its
ABSORPTION.md). Zero-dependency Rust; the five operations exist at
function grain (`nanolize::ops`) and as CLI subcommands of the same
names:

| Operation | Job |
|---|---|
| `sizecensus` | Token census per capability and per tree — the N-1 artefact's numbers |
| `knockout` | Per-leaf fault-disable census on the original; emits the undetected-leaf list |
| `freeze` | Suite snapshot + baseline + hashes into a freeze manifest; refuses stale or blind freezes |
| `verify` | Sandboxed frozen-check run on a candidate; sentinel injection; hash-bound verdict |

The stdlib-only Python scripts in `scripts/` are retained as the
protocol's reference implementation: the bunker pilot ran on them,
and the Rust toolset reproduces their artefacts byte-identically
(its freeze manifest is byte-identical to the pilot's). New runs
use the Rust toolset.

Check-suite contract: the target tree carries a checks directory
(default `checks/`) of Python `unittest` files, with the code under
test importable from the tree root. Other suite shapes are a toolset
extension, not an improvisation mid-run.

## Graduation

~~The toolset lives in this skill until demonstrated need promotes it:
only after **two completed runs** have consumed the scripts, with the
friction recorded, does a phlow-native tool surface (or a small Rust
crate beside phlow-checks) get designed. A standing rewrite MCP
server is rejected: runs are episodic, Owner-gated events, not a
service (skill-first, server-on-evidence doctrine).~~

**Superseded 2026-12-08 (rule 13).** The Rust toolset was built the
same day (Owner ruling 18:01 PT) and re-proved the pilot
byte-identically. A graduation to a fleet-member server was then
commissioned (Owner ruling 20:09 PT) and **superseded minutes
later by the absorption ruling (20:12 PT)**: the engine is a
library crate, and the consumers that need trim as a built-in
capability — gunsmith/bespoke (skill-trim, tree-trim) and bloch
(memory-trim) — **link the crate** and call its operations at
function grain, each on its own fleet side, with no cross-fleet
artefacts. There is no nanolize server, no /opt home, and no
service surface; the CLI + library are the whole toolset. What
survives of the struck text: a nanolize *run* is still an episodic,
Owner-gated event — the crate's existence is not a licence to trim
unsupervised. Consumer specs: the gunsmith build record's
TRIM-SPEC-v1.1.md (with bespoke's parity section) and the toolset
tree's BLOCH-TRIM-SPEC.md; the lane of record is the tree's
ABSORPTION.md.

## Census integrity

The sizecensus and knock-out counts are gate figures, so: filenames
are data — enumeration is NUL-delimited only, a filename never
passes through an unquoted shell expansion, and a census count is
reportable only after two mechanically independent enumerations
agree (the local-census-reconcile driver or equivalent). A
surprising count is a harness defect until reconciliation proves
otherwise.
