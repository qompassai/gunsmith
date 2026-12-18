# Bounds, Scope, Mechanics, and Arch — Specifics

Detail for `TIGER_STYLE_DOCKERFILE.md`. The main guide states the
rules; this file holds the specifics behind them that are not worth
reading every turn. Open when setting budgets, resolving ARG/ENV scope
or formatting questions, using Dockerfile mechanics, or building on
Arch with Docker/Podman.

## Specifics Behind Main §1–§3

- Test stages ideally test the exact runtime file set, not a near copy.
- BuildKit can rewrite layer timestamps to `SOURCE_DATE_EPOCH`; it
  generates both the provenance and SBOM attestations attached at
  build time.
- Secret-mount shape: `RUN --mount=type=secret,id=crates_token …` in
  the Dockerfile, supplied by
  `docker buildx build --secret id=crates_token,env=CRATES_TOKEN` from
  the CI secret store; the value sits in memory-backed storage for
  that instruction only.
- BuildKit resolves context symlinks under its own rules and rejects
  escapes it detects; the author still owns the audit of every
  symlinked path — no symlinks in the context the build has not
  accounted for.
- Base verification routes: cosign verification, or the registry's
  attestation API, in CI before the build consumes the base.
- Ownership example: `COPY --chown=10001:10001` in the copying
  instruction itself.

## Bounds, Performance, and Concurrency (main §4)

- Dangling images, stopped build containers, and cache growth are
  reaped on the builder host's schedule under the stated budgets, not
  discovered during an outage.
- Package caches are apt, apk, pip, and cargo writing into the layer
  unless redirected. `COPY --link` reuses a layer without re-copying
  content through the build's working set; prefer it where the pinned
  frontend supports it and the base allows. The context upload is paid
  on every build, so a bounded context is a memory and time budget,
  not tidiness.
- Three compiler stages at once can exhaust a small builder while each
  alone fits. A corrupted shared cache mount is mutable state with
  many writers. Multi-platform builds produce one manifest list.
- Package operations install a named, finite set; loops run over
  enumerated inputs, never over whatever a glob finds in an
  uncontrolled directory.

## Assertions and Errors (main §4)

- Precondition shape: a `RUN` that runs `tool --version` and compares,
  or `sha256sum -c`, is an assertion with teeth. Postcondition shape:
  `test ! -e` for forbidden files. Failing in second five beats minute
  forty.
- BuildKit lint checks (for example `JSONArgsRecommended`) warn by
  default; the `check` directive exists since frontend v1.8.0, and the
  frontend pin controls when new checks arrive.
- Cleanup on failure is the builder's job for layers, not for side
  effects: a `RUN` that registers something external (it should not)
  owns unwinding it.

## Scope, Values, Naming, Formatting, Comments (main §6)

- Factual ENV examples: paths, locale, feature switches with safe
  defaults. ARG history visibility is a second reason secrets take
  neither ARG nor ENV form. Named build contexts also scope
  separately-versioned inputs. A relative `WORKDIR` stacks on an
  inherited one and produces paths nobody wrote down.
- A bare `300` in a download command is a number waiting to be misread;
  document `--max-time 300` as seconds. Partial version pins are
  floating pins with extra steps.
- Stage names are hyphen-free because they become `--from` references,
  and never `temp` or `final2`. ARG examples: `APP_VERSION`, `APP_UID`,
  `SOURCE_DATE_EPOCH`; `BASE_DIGEST` is not an ARG — digests live in
  the `FROM` line. Variant files carry their purpose
  (`Dockerfile.dev`, `Dockerfile.ci`); Compose and Bake files keep
  their canonical names. Human-facing tags follow the project's
  versioning. Labels are lowercase and namespaced, with no invented
  near-duplicates of the OCI keys.
- The Docker Language Server formats Compose and Bake files and
  provides linting/hover for Dockerfiles; nothing holds the position
  Ruff or gofmt holds in its language. Parser directives are grouped
  at the very top.
- The header states which digests and lockfiles to refresh and the
  command a reviewer runs to check them. Inline comments never contain
  internal hostnames that aid an attacker.

## Mechanics and Lint (main §7)

- Heredocs create files and scripts inline without a shell round-trip.
- Mount purposes: `type=bind` reads from another stage or the context
  without copying; `type=ssh` fetches git-over-ssh without baking keys
  in.
- hadolint's failure threshold is `error` for the rules the guide marks
  MUST.

## Arch, Podman, and Format Compatibility (main §7)

- Distro toolchain package names: docker, docker-buildx, podman,
  buildah, hadolint, shellcheck, trivy/grype where packaged. Pins that
  matter are not inherited from whatever pacman delivered this week.
- Rootless Docker or a dedicated build VM is preferred for untrusted
  builds. Ownership flags at `COPY` time are why builds never need
  `sudo` for a permission problem.
- Know which image format the pipeline emits and what the registry and
  runtime accept, not only whether the healthcheck survives.
