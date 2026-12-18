# Reference Dockerfile, Layout, and Resource Models

Detail for `TIGER_STYLE_DOCKERFILE.md`. Open when writing a Dockerfile
from scratch, laying out a repository, checking toolchain versions, or
stating size/layer/cache budgets formally. The main guide's rules govern;
this file holds the worked example and the accounting.

## Reference Dockerfile

A small compiled service (Rust, the estate's default) built and shipped
under the guide. Digests are placeholders by necessity — resolve them
from the registry (`docker buildx imagetools inspect <image>`) and
commit the real values; the tag beside each digest states the intent.
The application provides a `healthcheck` subcommand because the runtime
base has no shell to probe with.

```dockerfile
# syntax=docker/dockerfile:1.28.0
# check=error=true

# service — one static binary, shipped on a distroless base.
# Runtime contract: uid:gid 65534:65534 (distroless nonroot), port
# 8080/tcp, no writable paths (state lives on the /data volume),
# health via `service healthcheck`. Refresh pins by bumping the
# digests below in a dedicated commit; budgets: <= 40 MiB, <= 8 layers.
ARG RUST_VERSION=1.99.0

FROM rust:${RUST_VERSION}-bookworm@sha256:<digest> AS build
WORKDIR /src
# Dependencies first: this layer survives source-only changes.
COPY Cargo.toml Cargo.lock ./
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    mkdir -p src && echo 'fn main() {}' > src/main.rs \
    && cargo build --locked --release \
    && rm -rf src
COPY src ./src
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --locked --release \
    && mkdir -p /out && cp target/release/service /out/service
# Postcondition: the artifact exists and is the only output.
RUN test -x /out/service

FROM gcr.io/distroless/cc-debian13@sha256:<digest> AS runtime
COPY --from=build /out/service /usr/local/bin/service
USER 65534:65534
EXPOSE 8080/tcp
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD ["/usr/local/bin/service", "healthcheck"]
ENTRYPOINT ["/usr/local/bin/service"]
CMD ["serve", "--port", "8080"]
```

Its `.dockerignore` (the context boundary):

```gitignore
.git
.env*
*.pem
*.key
target
**/*.md
```

Build, attest, and scan (the verification lane):

```sh
docker buildx build --provenance=true --sbom=true -t service:1.4.0 .
hadolint Dockerfile
trivy image --exit-code 1 --severity HIGH,CRITICAL service:1.4.0
```

Adapt the stages to the language at hand; the shape — pinned inputs,
cache-mounted build, artifact-only runtime stage, numeric user, honest
healthcheck — is the part that does not change.

## Suggested Repository Layout

```text
repo/
├── Dockerfile                  # the artifact's build definition
├── .dockerignore               # the context boundary
├── .hadolint.yaml              # pinned lint policy
├── docker/
│   ├── Dockerfile.dev          # variants with explicit names
│   └── docker-bake.hcl         # targets/platforms, if Bake is used
├── ci/
│   └── image.yml               # build, attest, scan, adversarial tests
└── src/                        # the application the image ships
```

Keep generated images, build caches, and exported layer tarballs out of
version control. Record tool versions in CI logs, with environment
values redacted.

## Arch Toolchain Validation Recipes

Run after reviewing the repository and its dependencies; these check,
they do not install:

```sh
hadolint --version
hadolint Dockerfile
docker buildx version
docker buildx build --check .
shellcheck --version
podman --version
```

## Resource Models

State the size budget as an inequality a reviewer can check, not a
vibe. For the shipped image:

$$
S_{image} = S_{base} + S_{runtime\ libs} + S_{artifact} + S_{config}
\;\leq\; S_{budget}
$$

Each term is measurable (`docker history`, a layer walk), and the
budget $S_{budget}$ is the number recorded in the header. A term that
grows without a corresponding edit to the Dockerfile is an anomaly to
explain — usually a cache or a dependency tree that leaked into a layer.

Layers obey a count bound of the same kind:

$$
L_{final} \;\leq\; L_{base} + L_{added,\ reviewed}
$$

And the builder's cache is a retained-cost model, not an accident:

$$
C_{retained} \;\leq\; C_{keep\ storage\ policy}
$$

with the pruning policy as the enforcing mechanism. No equation here is
a performance guarantee; they are accounting identities that make drift
visible.

## Documentation Media

- Diagrams of a layer stack or stage graph ship in the same repository
  as the Dockerfile they describe, with descriptive alternative text;
  strip registry hostnames, account identifiers, and digests of
  *private* images from screenshots before publication. The contract
  must remain available as prose.
- Use semantic Markdown first in build documentation; native
  `<details>` disclosure provides progressive enhancement without
  scripts. Do not embed unsanitized user HTML in generated build
  reports — a documentation renderer is a separate trust domain from
  the builder. Documentation of a build does not require JavaScript:
  publish build and scan reports as text or JSON readable with scripts
  disabled.
- Styling must not carry meaning that disappears when CSS is removed
  (a scan report that is only red-versus-green has hidden its content);
  keep documentation styles local, printable, and free of remote fonts
  and trackers.
- Stage-graph drawings use static SVG with a title, description,
  explicit view box, and no scripts or external loads; stages as boxes,
  `COPY --from` edges as arrows. If the drawing needs a legend, the
  graph is too complicated — simplify the Dockerfile, not the diagram.
- A recorded build walkthrough must not be the only source of a rule:
  provide the steps as text alongside, with captions where practical,
  never autoplay, and verify any media file exists before linking it.
