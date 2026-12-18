---
name: local-tiger-style-dockerfile
description: >
  Write or review Dockerfiles in the Owner's Tiger Style: safety-first container
  build standard with digest-pinned inputs, multi-stage builds, and
  least-privilege runtime images. Use when writing, regenerating, refactoring,
  reviewing, or debugging Dockerfiles (Containerfiles) - especially images
  that ship, CI build definitions, and supply-chain-sensitive artifacts.
  Toolchain pairing: docker-language-server for LSP (BuildKit/Buildx linting,
  hover), hadolint as the lint gate, no dedicated formatter - style is
  convention enforced by hadolint and review. Covers digest pinning (never
  :latest), reproducibility, BuildKit secret and cache mounts, non-root
  numeric users, .dockerignore as a security boundary, and half-adversarial
  image testing (secret-leakage scans of history and layers, CVE gates with
  trivy/grype). Trigger keywords: Dockerfile, Containerfile, base image,
  digest pin, multi-stage, BuildKit, buildx, hadolint, layers, non-root,
  secret mount, dockerignore.
license: Apache-2.0
compatibility: >
  Requires a BuildKit builder (Docker Engine 29 with buildx, or Podman 6 / Buildah) with the pinned Dockerfile frontend, docker-language-server for LSP support, and hadolint for the lint gate. Built for Neovim with the Owner's diver config (docker-language-server wired as the Dockerfile LSP); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: dockerfile
    lsp: docker-language-server
    formatter: none
    dap: none
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Dockerfile

## Purpose

Apply the Owner's Tiger Style standard to Dockerfiles. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_DOCKERFILE.md](references/TIGER_STYLE_DOCKERFILE.md);
this file is the operational core. When the two disagree, the full guide
wins. A Dockerfile defines a shipped artifact: supply-chain discipline —
pinned inputs, reproducibility, least privilege, verified output — is the
spine, not a garnish.

## Workflow

1. Declare the builder (BuildKit version or Podman/Buildah), the pinned
   frontend via `# syntax=`, target platforms, and the artifact's budgets
   (image size in MiB, layer count, context size) in the header comment,
   together with the runtime contract: uid, ports, writable paths, health
   probe.
2. Lay the file out: parser directives, header contract, global version
   ARGs, then named stages base → deps → build → test → runtime. The
   runtime stage is last, minimal, and builds nothing.
3. Pin every input: base images tag+digest, packages from lockfiles in
   locked mode or version-pinned, remote files by checksum. No `:latest`,
   no floating tags, no `curl | sh`.
4. Keep secrets out of the artifact entirely: BuildKit secret mounts for
   build-time credentials, runtime injection for run-time ones; neither
   `ARG` nor `ENV` ever carries one. Write `.dockerignore` as a boundary
   before the first build.
5. Gate before calling it done: pinned hadolint clean, build checks set to
   error, clean-cache build, and the §28 test split — validation plus
   adversarial (secret scan of history and layers, privilege and surface
   checks, trivy/grype CVE gate).

## Operating Rules

- **Contracts first.** Every stage answers: what it consumes (base,
  context paths, ARGs), what it emits (named artifacts only), what it must
  never emit (toolchain, caches, credentials). The final stage's contract
  is the runtime contract in the header.
- **Digest pinning is the pin.** `FROM image:tag@sha256:<digest>` — the
  tag states intent, the digest decides. Pin the builder image and the
  `# syntax=` frontend version the same way; a rolling builder tag is an
  unpatched builder waiting to be noticed.
- **Multi-stage by default.** Build junk never ships: compilers, package
  caches, and source history stay in build stages; the runtime stage
  copies named artifacts with `COPY --from`, `--chown` set in the same
  instruction.
- **Layers are forever.** A file deleted in a later layer still ships in
  the earlier one, history included. Secrets, `.git`, and credentials
  therefore never enter any layer; a leak is a rotation event.
- **Least privilege.** Final stage sets a numeric non-root `USER`
  (uid:gid), owns or reads its files as that id, and runs read-only-rootfs
  compatible — writable paths are named volumes/tmpfs in the contract.
- **Bound everything.** Layer count, image size, context bytes, download
  retries and timeouts, build cache retention: numbers in the header,
  enforced in CI. A budget may be raised by a reviewed edit, never by
  drift.
- **Determinism.** Locked installs (`cargo --locked`, `npm ci`,
  `--require-hashes`), `SOURCE_DATE_EPOCH` from the source commit,
  volatile-last instruction ordering. Attach provenance and SBOM
  (`--provenance=true --sbom=true`); distribution verifies them.
- **Errors fail the build.** No `|| true`, no downloads without `--fail`
  and checksum verification, pipelines run under a `SHELL` with
  `pipefail`. Distinguish input, build, and environment failures when
  reporting.
- **Absence discipline.** `${var:-default}` substitutes on unset *or
  empty*; `${var-default}` only on unset — write the one the contract
  means. An ARG without a default is a required input; an empty ENV is a
  shipped runtime value, not an absence.
- **Shell honesty.** Embedded shell is shell code: ShellCheck clean via
  hadolint's SC checks, `set -eu` semantics, quoted expansions. Exec form
  for `ENTRYPOINT`/`CMD` so the application is PID 1 and takes signals
  directly; an init (tini/`--init`) is named when the app is not one.
- **HEALTHCHECK honesty.** The probe exercises the real service (in
  shell-less images, the binary's own health subcommand), with interval,
  timeout, start-period, and retries someone chose. `EXPOSE` documents;
  it does not filter.
- **Naming and order.** Stages lowercase and named for contracts (`deps`,
  `build`, `runtime`), never ordinals; ARGs `UPPER_SNAKE_CASE` with units
  (`APP_UID`); package lists one per line, alphabetical; instructions
  uppercase; one instruction per logical line. No canonical Dockerfile
  formatter exists — these conventions, gated by pinned hadolint, are the
  formatter.

## Output Contract

A Dockerfile you produce for the Owner must: build under the declared pinned
builder/frontend, pin every base by tag+digest, install dependencies
locked or version-pinned, carry no secrets in any layer, run its final
stage as a numeric non-root user, state and meet its size/layer budgets,
pass pinned hadolint and the builder's checks as errors, attach provenance
and SBOM, and pass the full test split — validation plus adversarial.

## Review Checklist

- [ ] Builder, frontend pin, platforms, and budgets declared in the header.
- [ ] Every `FROM` is tag+digest; no `:latest`; frontend pinned by version.
- [ ] Multi-stage; runtime stage assembles artifacts and builds nothing.
- [ ] Dependencies locked/version-pinned; one RUN per install with cleanup.
- [ ] No secrets in `ARG`/`ENV`/layers; BuildKit secret mounts only.
- [ ] `.dockerignore` boundary present and canary-tested.
- [ ] Numeric non-root `USER`; read-only-rootfs compatible; writable paths named.
- [ ] Exec-form `ENTRYPOINT`; PID 1 / init story explicit; SIGTERM behavior tested.
- [ ] hadolint (pinned) clean; `# check=error=true`; ShellCheck findings resolved.
- [ ] Provenance + SBOM attached; adversarial split (secret/setuid/surface/CVE) green.
