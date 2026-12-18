# Toolchain, Dialects, and Sources

Detail for `TIGER_STYLE_HCL.md`: Diver pairing, Arch commands, non-Terraform HCL consumers, the JSON variant, documentation examples, and sources.

## Diver toolchain pairing

- **LSP:** `nomad` filetype — `lsp/nomad_ls.lua` runs `nomad-lsp`; `terraform` filetype — `lsp/terraform_ls.lua` runs `terraform-ls serve`. The language tracker in `config/lang` lists `hcl` under the `nomad` server; plain `.hcl` files get the formatter below and whichever server the filetype resolves to.
- **Formatting:** Diver maps `hcl` to `hclfmt` (a gofmt-like HCL tidier) then `packer_fmt`, and `terraform`/`terraform-vars` to `terraform_fmt` and `tofu_fmt`. `terraform fmt`/`tofu fmt` is canonical for Terraform/OpenTofu modules.
- **Linting:** `tflint` is catalogued in Diver (`linters/tflint.lua`) for Terraform rules beyond `validate`.
- **DAP:** not applicable — a configuration language has no debugger; plan output and `TF_LOG` are the inspection tools.
- **SCIP indexing:** not configured in Diver for HCL.

A missing tool is a missing gate, not a passed one. Diver's pairing is editor support; the gates below are the contract, and the project gate names one CLI rather than whichever is first in `PATH`. Provider plugins come from the registry or the project's mirror — a developer machine's plugin cache is never the source of truth for a shared module.

## Arch Linux development

The Owner's workstation is Arch Linux; the development loop is:

```sh
# Confirm the CLIs actually installed (versions at time of writing:
# opentofu 1.13.1 / terraform 1.15.9 / tflint 0.64.0):
pacman -Q opentofu terraform tflint

# Format gate over the reference module, both CLIs:
tofu fmt -check -diff main.tf
terraform fmt -check -diff main.tf

# Lint where the project adopts tflint:
tflint --minimum-failure-severity=warning

# Full gate in a scratch checkout of a root module:
tofu init -backend=false && tofu validate
```

## HCL Beyond Terraform: Nomad and Packer

The syntax is shared; the contracts differ:

- **Nomad job specs** (`job`/`group`/`task` blocks): the "apply" is a
  job submission and the "state" is the cluster's. The same
  disciplines bind: variables typed via `variable` blocks where the
  job is parameterised, counts bounded (a `count = 10000` typo is a
  cluster event), `constraint`/`affinity` blocks named and commented,
  and secrets arriving via Vault integration or `template` with
  `env = true`, never literals in the job file. Diver pairs these
  files with `nomad-lsp` (above).
- **Packer templates** (`source`/`build` blocks): provisioners are
  the shell-injection surface of the main guide's Security section wearing a badge — validate every interpolated
  variable, pin the builder image by digest where the platform
  allows, and treat a template's variables file like `.tfvars`
  (the main guide's secret-handling rules).
- **Consul/Vault configuration files** are HCL as *daemon config*,
  not as a reconciled module: variable validation becomes the daemon's
  own config test command (`vault operator diagnose`-class checks,
  the tool's `-verify-only`-style flags where offered) run before
  reload; the rest of the state sections simply do not apply, and
  the guide sections that do (naming, secrets, formatting via the
  tool's own expectations) still bind.

## The JSON Syntax Variant

HCL has a JSON syntax (`.tf.json`, `.hcl.json`) expressing the same
model. Rules: it exists for machine generation, never for hand
authoring — a human writing JSON HCL by hand is generating diffs no
one can review. Generated JSON HCL is produced by a tool from the
native form or from a program's data model, validated by the same
gates (main guide, Filesystem/Processes), and committed only when the consumer requires the JSON
form as its input contract. Where both forms coexist in one tree,
each file declares its form by extension and the formatter gate
covers the native files; JSON files are formatted by the project's
JSON tooling (the JSON guide), not by `fmt`.

## HCL in Documentation

Examples in prose are real configuration: a fenced `hcl` block in a
README or article is extracted and passed through `fmt -check` (and,
for module examples, `validate`) before the document ships, or is
visibly a fragment (one block, elided surroundings marked) and
labelled as one. An example carrying a secret-shaped literal uses an
obvious placeholder (`example`, a documentation-range CIDR such as
`10.42.0.0/16` from RFC 1918 space named as an example) — never a
value copied from a real environment, which documentation then
publishes forever.

## Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are adapted,
not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation matching your
pinned version):

- **[H1]** [OpenTofu documentation](https://opentofu.org/docs/) — the CLI and language as the open-source line implements it; 1.13 release notes for the encryption and key-provider changes.
- **[H2]** [Terraform documentation](https://developer.hashicorp.com/terraform/docs) — the original language and CLI reference; `fmt` command page (v1.10.x line) as linked from Diver's `formatters/terraform_fmt.lua`.
- **[H3]** [HCL native syntax specification](https://github.com/hashicorp/hcl/blob/main/hclsyntax/spec.md) — the grammar the native form must satisfy.
- **[H4]** [Nomad LSP](https://github.com/juliosueiras/nomad-lsp) — the server Diver's `lsp/nomad_ls.lua` launches for Nomad-flavoured HCL.
- **[H5]** [TFLint](https://github.com/terraform-linters/tflint) — the linter catalogued in Diver's `linters/tflint.lua`.
- **[H6]** [hclfmt](https://pkg.go.dev/github.com/haggishunk/hclfmt) — the formatter Diver's `formatters/hclfmt.lua` declares for the plain `hcl` filetype.

The numeric limits, naming choices, file-layout conventions, and example
module are this guide's policy choices, not claims that the language
mandates them. Toolchain validation scope is recorded in the Lang-25 program
report.
