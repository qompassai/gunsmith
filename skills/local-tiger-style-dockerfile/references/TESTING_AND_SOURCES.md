# Testing, Review, Anti-Patterns, and Sources

Detail for `TIGER_STYLE_DOCKERFILE.md`. Open when gating an image for
release, reviewing a Dockerfile against the checklist, or checking a
claim against its primary source. The main guide's rules govern; this
file holds the full test split and the evidence trail.

## Testing

Testing splits in half, per estate practice: validation proves the
image does what the contract says; adversarial tests attack it the way
its threat model says someone will.

**Validation (the contract holds):**

- Clean-build test: `docker buildx build --no-cache` succeeds from the
  committed files alone (proves no cache or context smuggling).
- Budgets enforced: final image size and layer count within the stated
  bounds; the default `--target` is the runtime stage.
- Runtime smoke: the container starts as the numeric non-root user,
  serves on the declared port, answers its healthcheck within
  `--start-period`, and stops cleanly on SIGTERM within the stop
  timeout (PID 1 discipline).
- File-set test: the enumerated shipped files match the expected
  list — binary present, sources and toolchain absent.
- Reproducibility spot-check: a second build from the same commit
  produces the same digest, or the differing inputs are identified.

**Adversarial (the contract resists attack):**

- **Secret leakage scan of the final image, history included:** dump
  `docker history --no-trunc`, extract every layer, and grep the whole
  tree for planted canary secrets (a fake token committed to the
  context in the test fixture, CI-variable patterns, private-key
  headers). Any hit fails the release — and the fix is removal from
  the offending layer, never a later whiteout.
- **Privilege checks:** starting the image and attempting to run as
  root fails the contract test if the workload does not need it;
  `find / -perm -4000` inside the image returns only the expected
  setuid set (an empty set is the usual right answer).
- **Surface scan:** no unexpected interpreters or network tools in the
  runtime image (`curl`, `wget`, `nc`, a package manager) beyond what
  the header declares; each present tool is attack surface with a name
  and a reason, or it is removed.
- **`.dockerignore` bypass test:** the planted canary (a `.env`, a key
  file) provably does not enter the context or the image.
- **CVE gate:** scan with Trivy or Grype as the verification lane;
  fixable Critical/High findings in the shipped layers fail the build,
  unfixed ones are recorded with owner and review date — the scan is a
  gate, not a report nobody reads.
- **Base-substitution test:** CI fails closed if a base digest changes
  without the corresponding reviewed pin commit.

## Review Checklist

- [ ] Builder, frontend pin, platforms, and engines declared.
- [ ] Multi-stage shape; runtime stage builds nothing.
- [ ] Every base pinned tag+digest; no `:latest` anywhere.
- [ ] Package installs locked or version-pinned, one RUN with cleanup.
- [ ] No secrets in ARG/ENV/layers; secret mounts only.
- [ ] `.dockerignore` present, boundary-reviewed, canary-tested.
- [ ] Final stage: numeric non-root USER, read-only-rootfs compatible.
- [ ] Budgets for size, layers, and context stated and enforced.
- [ ] Exec-form ENTRYPOINT; PID 1 story named; SIGTERM tested.
- [ ] Shell discipline: pipefail where pipelines exist; ShellCheck clean.
- [ ] hadolint clean at the pinned version; build checks set to error.
- [ ] HEALTHCHECK probes the real service; EXPOSE matches reality.
- [ ] Provenance + SBOM attached; distribution verification path named.
- [ ] Adversarial split passes: secret scan, setuid scan, surface scan, CVE gate.

## Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| `FROM debian` / `FROM x:latest` | `FROM debian:13-slim@sha256:<digest>` |
| `ARG PASSWORD` / `ENV API_KEY=...` | `--mount=type=secret` at build; runtime injection at run |
| `COPY . .` | Named paths + boundary `.dockerignore` |
| Delete a secret in a later layer | Never let it in; rotate if it landed |
| `RUN apt-get update && apt-get upgrade` | Refresh the base digest deliberately |
| `curl ... \| sh` | Download, `sha256sum -c`, then run |
| Shell-form `ENTRYPOINT app` | Exec form; app as PID 1 |
| `USER root` "just for the build's last step" | `--chown` at COPY; numeric non-root throughout the final stage |
| `RUN ... \|\| true` to get the build green | Fail the build; fix the cause |
| Floating `# syntax=docker/dockerfile:1` | Pin the frontend version |
| One fat stage with the toolchain inside | Multi-stage; build junk never ships |
| Healthcheck that curls a tutorial port | Probe the service the image actually runs |

## Renderer and Format Compatibility — Evidence

Re-verified against Podman 6 on 2026-10-15: the OCI-default build
format and the `--format docker` remedy are unchanged in the Podman 6
documentation, and the OCI image-spec's reserved status for
`Healthcheck` is unchanged [D10] [D11]. The other compatibility rules
in the main guide state no Podman-version-specific behaviour that
changed in the 6 line. Documentation renderers (GitHub and friends) may
strip styling and disclosure behavior varies; keep the content whole
without them.

## Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the
document structure and engineering priorities. Its language-specific
rules are adapted, not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Tool and language references (reviewed 2026-10-14; use documentation
matching your pinned versions — the versions below are the baseline this
guide was written against, not a claim about today's latest):

- **[D1]** [Dockerfile reference](https://docs.docker.com/reference/dockerfile/)
  — instructions, parser directives (the `check` directive since
  frontend v1.8.0), variable-substitution semantics, exec vs shell form.
- **[D2]** [BuildKit v0.34.0 release notes](https://github.com/moby/buildkit/releases/tag/v0.34.0)
  — baseline BuildKit; bundled Dockerfile frontend v1.28.0;
  `SOURCE_DATE_EPOCH` and provenance maintenance.
- **[D3]** [BuildKit v0.33.1 release notes](https://github.com/moby/buildkit/releases/tag/v0.33.1)
  — the 2026 security-fix release (the pinned-builder argument).
- **[D4]** [hadolint releases](https://github.com/hadolint/hadolint/releases)
  — v2.15.1 baseline; v2.15.0 added DL3064 (sensitive data in ARG/ENV)
  and DL3066 (non-numeric user id).
- **[D5]** [buildx v0.37.2 release notes](https://github.com/docker/buildx/releases/tag/v0.37.2)
  — baseline buildx.
- **[D6]** [Docker Engine releases](https://github.com/moby/moby/releases)
  — Engine 29.8 line, which packages BuildKit.
- **[D7]** [ShellCheck releases](https://github.com/koalaman/shellcheck/releases)
  — v0.11.0 baseline for embedded-shell checks.
- **[D8]** [Podman releases](https://github.com/podman-container-tools/podman/releases)
  — the Podman 6 line; Buildah builder and image-format behavior.
- **[D9]** [Docker Language Server](https://github.com/docker/docker-language-server)
  — LSP for Dockerfiles, Compose, and Bake: BuildKit/Buildx linting and
  hover for Dockerfiles; formatting for Compose and Bake files.
- **[D10]** [podman-build documentation](https://docs.podman.io/en/latest/markdown/podman-build.1.html)
  — `--format` controls the built image's manifest and configuration
  format; `oci` (OCI image-spec) is the default, `docker` is the
  alternative (re-verified for Podman 6 on 2026-10-15).
- **[D11]** [OCI Image Configuration (opencontainers/image-spec)](https://github.com/opencontainers/image-spec/blob/HEAD/config.md)
  and its compatibility matrix — the config `Healthcheck` property is
  *reserved* in OCI: only present in Docker, and reserved in OCI.

The numeric budgets, naming choices, stage conventions, and the
reference Dockerfile are this guide's policy choices, not claims that
the Dockerfile specification mandates them.
