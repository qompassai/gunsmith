<!-- TIGER_STYLE_DOCKERFILE.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Dockerfiles

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0. **Baseline (reviewed 2026-10-14):** BuildKit
v0.34.0 with bundled frontend v1.28.0; Docker Engine 29 or Podman 6
(Buildah). These are the pins this guide was written against, not
today's latest — the pin in the file decides what a build may use.
**Line width:** 100 columns (§6). **Stages:** one responsibility each; a
stage needing a paragraph to explain is two stages. **Platform:** Arch
Linux development; the artifact is a portable OCI image.

A Dockerfile is the build definition for a shipped artifact, not a
shell script in a sandbox: every line adds a layer or shapes how the
artifact is produced. The Owner ships containers and is building Bunker
as a supply-chain-hardened distribution point, so the spine is pinned
inputs, reproducible builds, least privilege, and proof — by scan and
test — that nothing extra and nothing secret rides along. Convenience
is what remains after those are satisfied. This is an independent
adaptation of TigerBeetle's Tiger Style and the supplied **Tiger Style
for Lua, version 1.0**, not an official TigerBeetle standard. Hierarchy:
(1) correctness, invariants, bounds, authority boundaries; (2)
predictable resource use, measured costs; (3) readability, review,
testing, maintenance. **MUST** is a safety requirement, **SHOULD** a
default changeable with a documented reason. Budgets are review aids —
never damage a correct build for a metric; raise the budget in review
with the reason recorded. Each stage records **inputs → verification →
bounded work → artifact → cleanup**, including what it must never emit
(compilers, caches, credentials, source history).

Language facts shaping every rule: a Dockerfile is a declarative stage
graph; every `RUN`/`COPY`/`ADD` creates an immutable additive layer, so
a file removed in layer *n+1* still exists in layer *n* and the history
— the most consequential fact in container security. Shell-form `RUN`
runs `/bin/sh -c`; exec form runs the binary directly. BuildKit is the
builder (legacy is gone from current Docker Engine); Podman/Buildah
implements the same semantics with documented deltas (§7). A Dockerfile
that works only by accident on one builder is a defect. The context is
controlled only if `.dockerignore` makes it so.

## 1. Layout and Stage Design

Declare builder, frontend version, target platforms, and runtime
engines in the header or build docs; the `# syntax=` pin (§7) sets the
feature floor (mounts, heredocs, build checks, `--link`,
`ADD --checksum` are in the baseline frontend — never rely on a feature
your pin predates). Order: parser directives first (the builder stops
looking after the first non-directive line), header contract (§6),
global `ARG`s for `FROM` lines (versions only; digests live in the
`FROM` line itself, §6), named stages in
dependency order — conventionally **base → deps → build → test →
runtime** — and the final stage ending `USER`, `EXPOSE`,
`HEALTHCHECK`, `ENTRYPOINT`, `CMD`.

Multi-stage is the default, not an optimization; a single stage ships
its toolchain, which is a finding. Keep `.dockerignore` beside the
Dockerfile. One Dockerfile per artifact: variants are `--target`
selections or named files (`Dockerfile.dev`), never env-var forks;
generated Dockerfiles are committed and reviewed like hand-written
code. A stage is a function — named inputs, one job, declared output.
Name stages for contract (`deps`, `build`, `runtime`), lowercase,
referenced by name only (`--from=build`, never `--from=2`, which breaks
silently on insertion). Inputs are explicit (pinned base, named context
paths not `.`, named contexts, ARGs); outputs are minimal named
artifacts copied individually, never whole trees. The runtime stage
builds nothing — a compiler or package transaction there means the
boundary leaked. Test stages test the artifact, run via `--target
test`, and don't ship (default target is runtime); branching is
`--target`, not `if` residue. Stages communicate only via
`COPY --from`; shared-path side channels become named stage outputs.
The final file set is enumerable (`docker export`, CI layer walk) —
"probably just the binary" is not an enumeration. Labels use OCI keys
(`org.opencontainers.image.title`/`.version`/`.revision`/`.source`/
`.licenses`), build values via CI `ARG`, never hard-coded. Every
manifest-list entry for multi-platform images is held to this guide.

## 2. Pinning, Determinism, and Dependencies

Same inputs, same image, verifiably. **Pin bases tag+digest**
(`FROM debian:13-slim@sha256:<digest>`): tag is intent, digest is the
pin; tags float, `:latest` is forbidden, bumps are reviewed commits
checked with `docker buildx imagetools inspect` (hadolint DL3006/7).
**Pin builder and frontend too** — the build writes every byte of the
artifact, and 2026's BuildKit CVE fixes (v0.33.1) only protected builds
whose builder moved; rolling builder tags kept running the vulnerable
builder. Pin `moby/buildkit` in `driver-opts` and the frontend via
`# syntax=`. **Lock packages:** lockfiles in locked mode
(`cargo --locked`, `npm ci`, `pip --require-hashes`,
`go -mod=readonly`); system packages named-version where supported,
`--no-install-recommends`/`--no-cache`, one `RUN` with cleanup. Rolling
distro repos: snapshot archive (snapshot.debian.org) or a written
acceptance that reproducibility stops at base digest + recorded package
set; never `apt-get upgrade` in a build — refresh the digest. Set
`SOURCE_DATE_EPOCH` from the source commit; sort file lists; embed no
host paths, clocks, randomness, or build-minted UUIDs. Nothing ambient
(host files, operator env, time of day) may change the artifact except
through a named `ARG`. `--no-cache` is a CI diagnostic proving no stale
cache dependence, not a default. Shared build cache is trusted mutable
state: pin the builder, rotate caches if its integrity is questioned; a
cache mount's absence changes build time, never output.

**Attest:** `docker buildx build --provenance=true --sbom=true`. The
SBOM is the dependency inventory of record, archived with release
metadata. Bunker verifies attestations rather than relaying them; an
unattested image is an unsigned binary from the internet. Confirm the
distribution point preserves attestation artifacts for consumers.
Everything consumed is a dependency (bases, packages, remote files,
builder, frontend, lint toolchain); updates land as single reviewed
commits plus the full test split — split "update everything" PRs. Track
base EOL: fixes stop, CVE reports don't; the header names who watches.

## 3. Security and Filesystem Safety

The spine. **No secrets in layers, ever** — not `ENV` (persists to
runtime/children), not `ARG` (history metadata), not copied in and
"deleted" (whiteout; bytes stay recoverable). A secret, key, or `.git`
in any layer is published with the image; a leak is a rotation event.
The one path is a secret mount (`RUN --mount=type=secret,id=…`, supplied
from the CI secret store), alive only for that instruction; copying a
secret out of its mount is a critical finding. Registry/repo
credentials likewise; `.npmrc`/cargo config/netrc enter the context
only token-free.

**Least privilege:** numeric non-root `USER` (§6), files readable by
that uid, writable paths only declared volumes/tmpfs, read-only-rootfs
compatible by design. The image is immutable; runtime mutation is the
operator's. The Dockerfile declares needs (ports, volumes, health
endpoint), never creates resources outside itself. **Minimal surface:**
artifact, runtime libraries, CA certificates — no compiler, package
cache, or (where the app allows) shell. Distroless/scratch is a real
gain and a real debugging cost; choose per artifact, record it, remove
unneeded setuid/setgid binaries. **Verify downloads** by
`ADD --checksum` or fetch + `sha256sum -c`; `curl | sh` is forbidden.
Official/verified bases are the default trust tier (others need a
header reason); verify base signatures/attestations in CI where
supported. **`.dockerignore` is a security boundary:** exclude `.git`,
`.env*`, `*.pem`, `*.key`, editor/OS residue, build outputs, recreated
dependency trees, credential fixtures; allow-list back only proven
needs; review on layout changes; canary-test (§8). Builders stay
patched, ephemeral in CI, unshared with untrusted builds — a
compromised builder ships compromised images with perfect paperwork.
`COPY` named paths, never `COPY . .` (imports today's context, kills
cache discipline); audit context symlinks for escapes; `--chown` at
copy time, not a layer-doubling later `chown -R`; image paths absolute
and few. `HEALTHCHECK` and `EXPOSE` are not security controls.

## 4. Bounds, Performance, Assertions, and Errors

Name bounds in the header, enforce checkable ones in CI: final layer
count (justify every layer past the base's), maximum image size in MiB
(exceeding it fails until a human raises it with a reason), context size
class (gigabytes means the ignore file is the bug), and cache retention
pruned on policy (`docker buildx prune --keep-storage` ceiling), not by
hand when the disk fills. Bound count *and* bytes. Performance is
avoided work, build and pull: order instructions least-to-most volatile
(tooling, dependency manifests, install, source, build — copying source
first is the classic cache defect); mount package/compiler caches
instead of layering them (delete package caches in the same `RUN` or
redirect to a cache mount; later deletion reclaims nothing); shrink
what ships (pruning, `--no-cache` installs, stripped binaries, no doc
payloads), measured against the budget; never trade the checksum or
scan for speed. Parallel stages multiply memory — exhaustion is a
capacity bug, not a retry; concurrent cache-mount writers need
`sharing=locked`; QEMU multi-arch steps are slow, prefer native
builders; CI parallel-build admission has a number. Downloads carry
capped retries/timeouts (`curl --fail --retry 3 --max-time 300`);
loops run over enumerated inputs; no daemons left by `RUN`.

A build that cannot verify its assumptions fails loudly at build time.
Assert preconditions (tool/version/OS/checksum after base selection)
and postconditions before the final stage closes (binary executable,
expected files present, forbidden absent); cheap validation precedes
expensive work. `# check=error=true` makes BuildKit lint checks fail
the build. Chain `RUN` commands with `&&` — `;` continues after
failure (§5 covers pipelines). Never `|| true`, `--keep-going`, or
downloads without `--fail`; a failed build leaves no partial image
tagged as good. Report failures by class — input (digest/checksum:
the supply chain working), build, environment — each has a different
owner. Retries only for idempotent fetches, capped; never retry a
compile. Builds stay side-effect-free beyond image and cache.

## 5. Processes, Shells, and the Runtime Contract

- **One `SHELL` decision per stage that runs shell:** if any `RUN` uses
  a pipeline, set `SHELL ["/bin/bash", "-o", "pipefail", "-c"]` (or the
  `/bin/sh` equivalent the base actually provides) before it. A base
  without bash gets `sh -e`-style discipline or exec-form commands —
  never an unnoticed default.
- **Embedded shell is shell code.** Every `RUN` script and script copied
  into the image meets the estate's shell standards: ShellCheck clean
  (v0.11.0 baseline) on the extracted text, `set -eu` semantics, quoted
  expansions. hadolint runs ShellCheck rules over `RUN` (its SC series)
  in the lint gate; a clean hadolint run with dirty shell is a
  contradiction — configure both.
- **Exec form for the process that ships.** `ENTRYPOINT` (exec form) is
  the program; `CMD` is its default arguments, overridable at run time.
  Exec form makes the application PID 1 so it receives signals
  directly; shell form wraps it in a shell that forwards signals poorly
  and adds attack surface. Shell-form ENTRYPOINT is banned except an
  intentional shell wrapper, which then owns signal forwarding
  explicitly.
- **PID 1 duties are real:** an application not written as an init must
  reap zombies and handle SIGTERM itself, or the deployment runs an
  init (`docker run --init`, which injects tini, or tini as the
  exec-form ENTRYPOINT where the image must self-contain it). Pick one,
  name it in the header, test shutdown.
- **`HEALTHCHECK` honesty:** it asserts the property it actually
  probes, with `--interval`, `--timeout`, `--start-period`, and
  `--retries` someone chose. The probe exercises the service, not the
  shell's existence; in shell-less images the binary provides the probe
  subcommand. A healthcheck curling a tutorial port the app does not
  serve manufactures confidence and is worse than none. It only
  reports — orchestrators decide; an image whose correctness *depends*
  on its healthcheck has moved a build obligation to runtime.

## 6. Scope, Values, Naming, Formatting, Comments

Global `ARG` (before first `FROM`) serves `FROM` lines and must be
redeclared bare (`ARG NAME`) inside a stage — the classic empty-version
bug. `ENV` persists to child images and the container, so it is public
runtime contract: few, factual, never secret; build-only values are
`ARG` (non-persistent, but `RUN` values surface in history). Named
build contexts scope large inputs; `WORKDIR` is explicit and absolute
per stage. `${var:-word}` substitutes on unset *or empty*,
`${var-word}` only on unset — write the form the contract means. An
`ARG` without a default is a required input (document it); a default is
policy reviewed like code, never a floating tag (`1.99.0`, not
`latest`; the digest is the pin). Empty `ENV FEATURE=` is a shipped
third state, not absence. Defaults never carry secrets (hadolint
DL3064). `USER` is numeric uid:gid (`10001:10001`) — names resolve
against the image's `/etc/passwd` and fail on scratch/distroless
(DL3066). `EXPOSE 8080/tcp` carries its protocol; sizes/durations carry
units (`IMAGE_SIZE_BUDGET_MIB`); versions are complete. Stages are
lowercase contract names, never `stage1`; ARGs `UPPER_SNAKE_CASE` with
units/role (digests live in `FROM`, not an ARG); deployable references
are `name:tag@digest`. There is no canonical
Dockerfile formatter — convention plus pinned hadolint is the
formatter: one instruction per line, four-space continuations,
uppercase instructions, package lists one-per-line alphabetical, blank
line between stages, comments on their own lines, exec-form JSON with
double quotes (single quotes parse as shell form). Pin hadolint:
v2.15.0's new rules failed previously clean files the day it shipped.
The header comment is a contract: what runs, runtime contract (uid,
ports, writable paths, health endpoint, required env names only), pins
and refresh procedure, budgets and dated exceptions. Inline comments
say *why*, never narrate, never carry credentials or ownerless TODOs.

## 7. Mechanics, Lint, Arch, and Format Compatibility

`# syntax=docker/dockerfile:1.28.0` pins the frontend (tracking `:1`
re-floats it); add `# check=error=true`; directives precede all lines.
`FROM … AS name` with `--platform` stated when multi-arch. `COPY`
before `ADD` (ADD only for tar extraction or checksum-verified remote
files); `COPY --from` a named stage or digest-pinned image, with
`--chown`/`--chmod`/`--link` in the same instruction. Heredocs keep
small files/scripts in the reviewed Dockerfile. `RUN --mount`:
`type=cache`, `type=bind`, `type=secret`, `type=ssh` — BuildKit
features the legacy builder never had. Lint is two layers: build checks
at error, plus hadolint (v2.15.1 baseline) pinned, committed
`.hadolint.yaml`, threshold `error` for MUST rules, zero blanket
ignores (per-line exceptions name the reason). Dead: `MAINTAINER` (OCI
`authors` label), `ONBUILD`, undocumented required `ARG` in `FROM`.

On Arch both Docker and Podman/Buildah are supported and the Dockerfile
must not care: shared semantics, genuine deltas named in the header,
features needed on both verified on both (mounts/heredocs/checks are
BuildKit-frontend features; Buildah coverage differs). Prefer distro
toolchain packages with versions in CI logs, but pins that matter live
in the repository, not in whatever pacman delivered. Rootless is the
default; the `docker` group is root-equivalent — a knowing sudo
decision; never `sudo` a build past a permission problem. `archlinux`
bases roll: digest-pin and refresh deliberately, never `pacman -Syu`
in a build; fixed-release bases are usually the honest choice; review
AUR PKGBUILDs before AUR tools enter the build path. Podman builds OCI
format by default and OCI reserves the `Healthcheck` config property
(Docker-only), so an OCI build can drop `HEALTHCHECK` — where it is
contractual, `podman build --format docker`, stated in the header
(re-verified for Podman 6, 2026-10-15).

## 8. Testing Gate

Half validation, half adversarial, per estate practice. Validation:
clean `--no-cache` build from committed files, budgets enforced with
runtime as default target, smoke as numeric non-root (declared port,
healthcheck within `--start-period`, clean SIGTERM stop), shipped file
set matches the expected list, reproducibility spot-check.
Adversarial: secret scan of history and every layer against planted
canaries, privilege/setuid checks, surface scan for undeclared
interpreters/tools, `.dockerignore` canary, Trivy/Grype CVE gate
(fixable Critical/High fail; unfixed recorded with owner/date),
base-substitution check failing closed on unreviewed digest changes.
Full split, checklist, and anti-patterns are in the detail files.

**Final rule:** a reviewer can enumerate the image's inputs, prove they
built the artifact, list everything it ships, and name the user it runs
as — without trusting anything the build merely claims.

## Detail Files

- `~/workspace/custom-skills/local-tiger-style-dockerfile/references/REFERENCE_AND_LAYOUT.md` — worked reference Dockerfile
  (Rust service on distroless) with its `.dockerignore` and
  build/attest/scan commands, suggested repository layout, Arch
  toolchain validation recipes, formal size/layer/cache budget models,
  and documentation-media rules. Open with `muse.read` when writing a
  Dockerfile from scratch or laying out a repository.
- `~/workspace/custom-skills/local-tiger-style-dockerfile/references/BOUNDS_SCOPE_AND_MECHANICS.md`
  — specifics behind §1–§7: secret-mount shape, cache/context costs,
  assertion shapes, naming and formatting details, mount purposes,
  Arch package names. Open with `muse.read` when a §4/§6/§7 rule needs
  its concrete detail.
- `~/workspace/custom-skills/local-tiger-style-dockerfile/references/TESTING_AND_SOURCES.md` — full validation/adversarial
  test split, the 14-point review checklist, anti-pattern table,
  format-compatibility evidence, and primary sources [D1]–[D11]
  (reviewed 2026-10-14). Open with `muse.read` when gating a release,
  reviewing a Dockerfile, or checking a claim against its source.
