# Toolchain, Bundles, and Operations

Detail for `TIGER_STYLE_REGO.md` §§2, 9, 12–13. Open when setting
up gates, building or signing a bundle, or checking what was actually
installed at census.

## Toolchain pairing

The tools this guide assumes, with the role each one carries:

- **LSP:** Regal — Diver's LANG_TODO tracker names `regal, rego` for the
  rego filetype; Regal ships the language server alongside its linter.
- **Formatting:** `opa fmt` (Diver: `formatters/opa_fmt.lua`, registered
  as the rego filetype's formatter, stdin mode). Its output is the
  definition of formatted. Flags: `opa fmt -d <file>` prints a diff when
  the file is unformatted; `opa fmt --fail <file>` exits non-zero
  instead; `opa fmt -w <file>` rewrites in place (the local fix). Diver
  runs the same formatter from the editor (stdin mode), so the buffer
  and the gate never disagree.
- **Lint:** Regal's `regal lint` (Diver: `linters/regal.lua`) and
  `opa check`. Diver also catalogues `opa_checks`
  (`linters/opa_checks.lua`), a conftest-based checker for Terraform
  plans written against Rego — a consumer of policies, not a linter of
  the policy language itself. Census note: the `regal` binary was
  **absent on primo** at census time, 2026-10-17 (and so was `conftest`,
  the executable `opa_checks` wraps); `opa check`/`opa test` are the
  runnable gates there, and the Regal gate is recorded as unavailable,
  not passed.
- **Debugging (DAP):** none is catalogued for Rego in Diver. Debugging
  is `opa eval` with targeted queries and `trace()` in a scratch copy —
  never in a committed policy.

A missing tool is a missing gate, not a passed one.

## Arch Linux development

Use a supported Arch installation and a coherent full-system update;
avoid partial upgrades. The evaluator is a distribution package on
primo (census 2026-10-17): `open-policy-agent 1.21.2-1`, `opa version`
reports 1.21.2. Regal is catalogued in Diver but was absent at census;
install it deliberately before treating its lint as a gate, and record
the version when you do.

Build as an ordinary user; never use `sudo` for project tooling. The
commands below are the validation recipe, not installation scripts:

```sh
opa version                 # 1.21.2 at census

# Compile gate: parses and compiles every file it is given.
opa check policy/

# Format gate: no diff printed, --fail carries the verdict.
opa fmt --fail policy/

# Test gate: every test_ rule in the package.
opa test policy/ -v

# Direct evaluation for development only (evidence lives in tests).
opa eval -d policy/ 'data.qompass.deploy.allow' --input input.json
```

Choose the file set deliberately: the recipe names the policy directory
the deployment ships, never "whatever `.rego` files are lying around".

## Filesystem safety

- Policies are loaded from bundle paths and data paths the deployment
  declares. A policy that "works" because a stray file sits in the
  working directory is a loading-order accident; `opa check` the exact
  file set the deployment ships.
- Test fixtures are documents in the repo: bounded, synthetic, free of
  real personal data and real credentials. A fixture copied from
  production is a leak with a `.json` extension.
- Generated bundles are build artifacts written by `opa build` to a
  dedicated output path the build may delete wholesale; never hand-edit
  a built bundle, and never load one from a writable path at runtime.

## Processes and shells

- Invoke `opa` and `regal` as argv from build files and editor configs,
  never via a shell string assembled from file names.
- Gates are separate results: `check` failure, `fmt` drift, `test`
  failure, and `lint` failure are four findings with four fixes; a
  wrapper that collapses them into one red light trains everyone to
  ignore it.
- Evaluation deadlines belong to the caller; the CLI's job in the gate
  is to be boring: same flags, same file set, recorded versions.
- `opa eval` one-offs during development are exploration, not evidence;
  evidence is a `test_` rule that stays in the repo.

## Concurrency: evaluation is not execution

- OPA evaluations are side-effect-free and safe to run concurrently;
  the concurrency risks live around them: bundle activation (a decision
  mid-rollout may come from either revision — the revision belongs in
  the log), and caller-side caching of decisions beyond their input's
  validity.
- Two policies guarding one resource must compose by contract (both
  must allow) — never by evaluation order. If order decides, the
  contract is unwritten.
- Shared `data` updated out of band (a mutable allowlist service) is a
  dependency with a freshness contract: the policy states the maximum
  staleness it tolerates, or reads the data through `input` where the
  caller owns freshness.

## Bundles and distribution

A bundle is the deployable unit: the `.rego` files plus data documents,
built by `opa build` into a tarball the evaluator loads.

- Build bundles in the build system from the reviewed file set, with
  optimisation (`-O`) for production and without it in the gate, so
  both forms are tested.
- Version and record the bundle revision with every decision log. "The
  policy denied it" is not an auditable sentence without the revision.
- Sign bundles where the evaluator supports verification
  (`opa build --signing-key` produces the signatures the loading side
  checks); where it does not, deliver over the same trusted channel as
  the evaluator binary and record the digest. An unsigned bundle from a
  writable bucket is a root shell with extra steps.
- Data documents ride the bundle or a declared data path — never a side
  channel the bundle review cannot see.
- Breaking policy changes (package rename, entry-point shape change,
  deny-message rewording) ship like API breaks: announced, versioned,
  and with the caller migration in the same plan.

## Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are
adapted, not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation matching
your pinned version):

- **[S1]** [OPA documentation — Policy Language (Rego)](https://www.openpolicyagent.org/docs/)
  — Rego v1 syntax (`if`, `contains`, `every`), undefined semantics,
  `with`, annotations, bundle building and signing; `opa fmt --help`
  confirms the `-d`, `-l`, `-w`, and `--fail` modes.
- **[S2]** [Regal](https://github.com/open-policy-agent/regal) — the
  Rego linter and language server; rule categories and
  `.regal/config.yaml`. Catalogued in Diver (`linters/regal.lua`).
- **[S3]** Diver catalogs in this workspace: LANG_TODO (rego LSP
  entries `regal, rego`), `formatters/opa_fmt.lua`,
  `formatters/init.lua` (rego formatter registration),
  `linters/regal.lua`, `linters/opa_checks.lua` (the conftest-based
  Terraform-plan checker; its `TOOLING` table names conftest as the
  executable and a 60 s timeout).
