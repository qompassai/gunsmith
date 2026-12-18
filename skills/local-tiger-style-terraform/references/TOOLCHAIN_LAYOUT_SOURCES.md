# Tiger Style Terraform — Toolchain, Arch Baseline, Layout, Sources

Detail file for `TIGER_STYLE_TERRAFORM.md`. Open for the verified toolchain pairing, Arch Linux baseline, suggested repository tree, or primary sources.

## Toolchain pairing

| Role | Tool | Source of truth |
| --- | --- | --- |
| Language server | `terraform-ls` (`serve`) | Diver `lsp/terraform_ls.lua`, filetypes `terraform`, `terraform-vars` |
| Formatter | `terraform fmt` (also `tofu fmt`) | Diver `formatters/terraform_fmt.lua`, stdin mode `terraform fmt -` |
| Linter | `tflint` 0.64.0, bundled `terraform` ruleset | Diver `linters/tflint.lua` |
| Debugger | not-configured | No DAP adapter is catalogued for Terraform; the plan is the execution trace |
| Indexer | not-configured | No SCIP indexer is catalogued for Terraform |

Honesty note, verified 2026-10-17: `terraform-ls` is catalogued in Diver
but the binary was **not installed** on the reference machine
(`command -v terraform-ls` empty; Arch package `terraform-ls` absent),
while `terraform` 1.15.9, `tofu` 1.13.1, and `tflint` 0.64.0 were present
at `/usr/bin`. Write configuration that is correct without an LSP; treat
LSP diagnostics as a bonus, never as the only gate.

## 27. Arch Linux Development

Verified on the reference machine (Arch Linux, 2026-10-17):

```sh
paru -Q terraform opentofu tflint   # terraform 1.15.9, opentofu 1.13.1, tflint 0.64.0
command -v terraform tofu tflint    # /usr/bin/{terraform,tofu,tflint}
terraform version                   # Terraform v1.15.9
tofu version                        # OpenTofu v1.13.1
```

- Install `terraform-ls` before expecting LSP features (§2); the CLI
  gates do not depend on it.
- Work in a scratch copy for experiments: `terraform init` writes
  `.terraform/` and the lock file into the working directory, so a
  module's repo stays clean only if experiments happen in a copy or a
  worktree.
- Provider downloads come from the public registry on first `init`;
  offline review uses modules (like §31's) that need only the built-in
  provider. Set `TF_PLUGIN_CACHE_DIR` to a shared directory on
  multi-repo machines to keep downloads bounded and inspectable.
- Pin the CLI per repository (a `.terraform-version` file consumed by
  a version manager, a distro package hold, or a documented package
  version — no version manager was installed on the reference machine
  at verification time, so the Arch packages above are the verified
  baseline): a plan produced by a different CLI version than the apply
  is a §17 determinism violation.

## 32. Suggested Repository Layout

```text
infra/
  modules/
    service-registry/
      versions.tf
      variables.tf
      main.tf
      outputs.tf
      README.md
      tests/
        registry.tftest.hcl
  roots/
    prod/
      backend.tf
      providers.tf
      main.tf            # module calls only, plus root-only resources
      terraform.tfvars   # non-secret values for this environment
  .terraform.lock.hcl    # per root, committed
  .gitignore             # §19 list
```

One repository may hold many roots; each root has its own backend,
lock file, and review cadence (§21). Modules never live inside a root's
directory — a module a root cannot import by path or registry reference
without reaching into the root's files is composition by copy-paste
(§30).

## 33. Sources

The supplied family guides supply the document structure and
engineering priorities; the language-specific rules are adapted to
Terraform's documented semantics, not mechanically renamed. Primary
conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation
matching your pinned version):

- **[T1]** [Terraform language documentation](https://developer.hashicorp.com/terraform/language) — expressions, `for_each`, validation, lifecycle, state.
- **[T2]** [Terraform CLI commands](https://developer.hashicorp.com/terraform/cli/commands) — `fmt`, `validate`, `test`, `plan`, `state`.
- **[T3]** [Terraform `fmt` command reference](https://developer.hashicorp.com/terraform/cli/commands/fmt) — canonical style, `-check -diff`, stdin mode (also cited by Diver `formatters/terraform_fmt.lua`).
- **[T4]** [Standard module structure](https://developer.hashicorp.com/terraform/language/modules/develop/structure) — `main.tf`/`variables.tf`/`outputs.tf` layout.
- **[T5]** [Terraform test framework](https://developer.hashicorp.com/terraform/language/tests) — run blocks, `expect_failures`, `mock_provider`.
- **[T6]** [OpenTofu documentation](https://opentofu.org/docs/) — dialect compatibility and CLI differences.
- **[T7]** [TFLint documentation](https://github.com/terraform-linters/tflint) — bundled `terraform` ruleset (also cited by Diver `linters/tflint.lua`).
- **[T8]** [terraform-ls](https://github.com/hashicorp/terraform-ls) — the language server Diver catalogues in `lsp/terraform_ls.lua`.

An earlier draft of a Terraform guide existed in the Diver tree
(`lua/config/lang/TIGER_STYLE_TERRAFORM.md`); it was treated as
untrusted input. Its standard-practice content (version pinning,
validation blocks, `for_each` discipline, secret handling) agrees with
[T1]–[T5] and is carried here in the family's structure; nothing was
copied forward without a primary source behind it.

The numeric limits, naming choices, and example module are this
guide's policy choices, not claims that HashiCorp or the OpenTofu
project mandates them.

