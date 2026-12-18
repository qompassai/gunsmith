# Sources and Documentation Surfaces

Detail for [TIGER_STYLE_YAML.md](TIGER_STYLE_YAML.md). Open when verifying a
claim in the guide against its primary source, or when YAML appears inside
documentation rather than configuration.

## Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are
adapted, not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-14; use documentation matching
your pinned version):

- **[Y1]** [YAML 1.2.2 specification](https://yaml.org/spec/1.2.2/) — §3.2.1.1 (mapping keys are unique), §7.1 (alias nodes), §10.3 (core schema resolution)
- **[Y2]** [GitHub Docs: Security hardening for GitHub Actions](https://docs.github.com/en/actions/security-guides/security-hardening-for-github-actions)
- **[Y3]** [GitHub Security Lab: Untrusted input in GitHub Actions](https://securitylab.github.com/research/github-actions-untrusted-input/)
- **[Y4]** [GitHub Changelog: Actions YAML anchors (2025-09-18)](https://github.blog/changelog/2025-09-18-actions-yaml-anchors-and-non-public-workflow-templates/)
- **[Y5]** [PyYAML: yaml.load deprecation and loader safety](https://github.com/yaml/pyyaml/wiki/PyYAML-yaml.load(input)-Deprecation)
- **[Y6]** [yamllint changelog (1.38.0)](https://github.com/adrienverge/yamllint/blob/master/CHANGELOG.rst)
- **[Y7]** [yaml-language-server (Red Hat), 1.25.0](https://github.com/redhat-developer/yaml-language-server)
- **[Y8]** [zizmor documentation](https://docs.zizmor.sh/) and [zizmor repository](https://github.com/zizmorcore/zizmor)
- **[Y9]** [kubeconform (yannh), 0.7.0](https://github.com/yannh/kubeconform)
- **[Y10]** [actionlint checks, incl. YAML anchors](https://github.com/rhysd/actionlint/blob/main/docs/checks.md#yaml-anchors)
- **[Y11]** [go-yaml: duplicate-key checking and Node decoding](https://github.com/go-yaml/yaml/issues/814)
- **[Y12]** [Prettier options (printWidth default 80)](https://prettier.io/docs/options)

Where a behavior is attributed to a parser, the matrix in
[parser-matrix-and-consumers.md](parser-matrix-and-consumers.md) is a
snapshot reviewed on the date above; the fixtures in
[reference-document-and-tests.md](reference-document-and-tests.md) are how a
project keeps the snapshot honest.

## YAML inside documentation

Use images only when they explain a relationship better than text — for this
guide, the one diagram that earns its place is the pipeline (document →
lint → safe parse → schema → consumer) drawn as a sequence. Give each image
descriptive alternative text, ship the asset in the same repository, and
keep the contract available as prose so an image failure cannot hide a rule.

Styling must not carry meaning that disappears when CSS is removed.
Documentation sites are frequently configured by YAML (static-site config is
one of the format's largest habitats), so the configuration rules apply to
the file that selects the stylesheet — but no styling choice is part of
this standard, and the guide remains fully readable unstyled.

For architecture drawings, use static SVG with a title, description,
explicit view box, and no scripts or external resource loads. Treat an
untrusted SVG as active document content until sanitized — the same posture
the guide takes toward untrusted YAML, for the same reason: a data format
with an execution feature is an execution surface.

A video can demonstrate a formatter or validation workflow; it must not be
the only source of a rule. Provide the commands as text, playback controls,
and captions where practical. Do not autoplay.

The YAML toolchain readers meet in a browser — playgrounds, schema-aware
editors, the language server's web integrations — is JavaScript, and its
defaults are the dialect many readers will assume YAML has. Documentation
does not require it: the standard remains readable with scripts disabled,
examples remain copyable text, and no rule depends on a live parser being
embedded in the page. The guide itself contains no required remote assets
or executable scripts.
