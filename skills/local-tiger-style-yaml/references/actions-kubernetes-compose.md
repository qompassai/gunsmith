# GitHub Actions, Kubernetes, and Compose

Detail for [TIGER_STYLE_YAML.md](TIGER_STYLE_YAML.md) §8 — the specifics
behind its binding rules. Open when writing or reviewing a workflow file,
Kubernetes manifests, or a Compose file.

## GitHub Actions

- **Expression injection, the safe shape:** bind the untrusted expression
  in `env:`, reference the quoted shell variable:

  ```yaml
  - name: Greet the issue author
    env:
      ISSUE_TITLE: ${{ github.event.issue.title }}
    run: echo "Issue: $ISSUE_TITLE"
  ```

- **Permissions:** once a `permissions:` block exists, unspecified scopes
  are `none` — the danger is only the workflow with no block, inheriting
  the repository default. Audit that default; do not assume it.
- **SHA pins** carry the version in a trailing comment:
  `uses: actions/checkout@<40-hex>  # v4.x`. Dependabot's
  `github-actions` ecosystem is how pins move.
- **Privileged triggers:** the safe two-phase shape is an unprivileged run
  uploading artifacts and a separate privileged run consuming only the
  data — never checking out or executing the PR's code.
- **Anchors:** GitHub rejected them for years ("Anchors are not currently
  supported") before supporting them on GitHub.com on 18 September 2025;
  actionlint 1.7.10+ checks for undefined and unused anchors. The trigger
  key trap in full: Python tooling reading an unquoted `on:` looks for a
  key named `True`.
- **Auditors:** zizmor covers template injection, unpinned uses, excessive
  permissions, and known-vulnerable actions; actionlint covers workflow
  correctness, expressions, and shell.
- **Concurrency:** without a group, two runs deploying one environment
  interleave reads and writes of cluster state — a decision by omission.

## Kubernetes and Compose

Kubeconform validates against the target cluster's version, `-strict` so
unknown fields fail; never let a templating pass emit a quantity (`500m`,
`512Mi`) unquoted by accident. Compose's `x-` blocks are the sanctioned
anchor idiom because the rendered output is gated; review signs off
`docker compose config`, not the source.
