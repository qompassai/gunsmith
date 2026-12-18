# State, Security, Filesystem, Shells, and Concurrency

Detail for [TIGER_STYLE_YAML.md](TIGER_STYLE_YAML.md) §6 — the specifics
behind its binding rules. Open when a document carries state, paths,
embedded scripts, secrets-adjacent values, or multiple writers, or when
choosing a loader for external YAML.

- **State:** one owner is a person, a generator, or a deploy pipeline; a
  file that must be edited to deploy will be edited wrongly at 03:00.
  Hand-patching a generated file is a loan against regeneration, lost
  silently when it comes due.
- **Unsafe loaders:** language tags exist for Python (`!!python/object`),
  Ruby, PHP, and Java alike; `FullLoader` and friends have had their own
  exploits, which is why they are not a middle ground.
- **Anchor bombs:** the main guide's §4 expansion bound, parser-enforced,
  plus a bomb fixture in the test corpus.
- **Secrets:** a step that echoes its environment is a leak even when it
  prints no named secret; sealed/encrypted-at-rest mechanisms exist
  precisely because a manifest repository is not a secret store.
- **Paths and includes:** normalization is not authorization. Includes are
  schema `$ref` to local files, kustomize bases, and compose `extends`;
  a document moved is a document whose includes moved. The temp file is
  checked on flush and close before the rename. Symlinks: ConfigMap mounts
  are the deliberate everyday case, attackers the opportunistic one.
- **Embedded scripts:** Actions `run:`, Compose `command:`/`entrypoint:`,
  task runners, and generated systemd units are the surfaces. A value that
  must be a single shell word is validated to be one. Failure semantics are
  the document's: `set -euo pipefail` under bash where a script must stop,
  and chomping chosen deliberately for here-documents and checksums.
- **Concurrent writers:** shared state is a lock file, a generated manifest
  tree, or a values file two pipelines render into. Atomic rename makes a
  single write indivisible; it does not make two writers agree — hence the
  checked version/checksum key, or no multi-writer state at all.
