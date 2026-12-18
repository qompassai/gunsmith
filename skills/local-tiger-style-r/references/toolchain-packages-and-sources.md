# Tiger Style R — Toolchain, Packages, and Sources

Detail for `TIGER_STYLE_R.md`: open when setting up or checking the R toolchain on primo/Arch, when the code is a package rather than a script, or when verifying a claim's source. Census facts are dated 2026-10-17; recheck before relying on installed/absent status.

## Toolchain pairing (from §2)

The tools this guide assumes, with the role each one carries:

- **LSP:** air — Posit's air is the R language server as well as the
  formatter; Diver's LANG_TODO tracker names `air` as the R entry.
- **Formatting:** air (`formatters/air.lua`: `air format` over stdin with
  `--stdin-file-path`). Diver also catalogues the styler package for the
  r filetype (`formatters/init.lua`: `r = { 'air', 'styler' }`); one
  formatter per tree (§23). Installed/absent status: §27 census.
- **Lint:** no linter is catalogued for R in Diver, so this guide names
  no lint gate for R; the gates are parse, checks, and format. Claiming
  a lint pass nobody ran would be worse than the gap.
- **Debugging (DAP):** vscDebugger (Diver: `dap/r.lua`) — attach-only:
  the R package runs a DAP listener inside a live R session
  (`.vsc.listenForDAP()`, default port 18721) and the editor attaches;
  launching is a VS Code extension-host capability and is not claimed
  here. Where the package is absent (§27), the attach path is
  configured in Diver but not runnable.

---

## 27. Arch Linux Development

Use a supported Arch installation and a coherent full-system update;
avoid partial upgrades. Census (primo, 2026-10-17): R 4.6.1 (Arch
package `r`), air 0.8.0 (in `~/.cargo/bin`). The R packages styler,
lintr, testthat, and vscDebugger were absent at census — gates
depending on them are unavailable there, not passed (§2).

Build and run as an ordinary user. The commands below are the
validation recipe, not installation scripts:

```sh
Rscript --version           # R 4.6.1 at census
air --version               # 0.8.0 at census

# Parse gate: syntax only, executes nothing.
Rscript -e 'parse("summarise_readings.R")'

# Behaviour gate: the reference checks inside the file run.
Rscript summarise_readings.R

# Warning promotion: the same checks with warnings as errors.
Rscript -e 'options(warn = 2); source("summarise_readings.R"); run_checks()'

# Format gate: exits non-zero if any file would change.
air format --check .
```

For batch runs whose results must reproduce, state the startup policy
(`Rscript` reads user profiles unless told otherwise; §18 records why
that matters) and record `sessionInfo()` beside results that publish
numbers (§17).

---

## 32. Packages, Tests, and R CMD check

A package is the lane where R code is a product:

- Layout is conventional and not redesigned: `R/` for code,
  `man/` generated from roxygen2 (§24), `tests/` for the suite,
  `DESCRIPTION` carrying versioned dependencies (§25),
  `NAMESPACE` generated, never hand-edited into disagreement.
- `R CMD check` is the package gate — examples run, tests run, docs
  match signatures. A NOTE is reviewed text, not a pass to ignore by
  default; the estate's posture is zero unexplained NOTEs.
- testthat is the ecosystem's standard runner; where it is not
  installed (§27), package suites are recorded as unrun. Script-lane
  checks carry no testthat dependency and run anywhere base R runs.
- Exported functions are the public contract (§12) with roxygen2
  contracts; internal helpers stay unexported and are named for their
  role, not decorated with a dot and a hope.
- Data in packages (`data/`, `inst/`) is bounded, documented, and free
  of secrets (§18–19) — a shipped dataset is a publication.

---

## 35. Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities, following the Lua and Python
guides' structure. Its language-specific rules are adapted, not
mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation matching
your pinned version):

- **[S1]** [Writing R Extensions](https://cran.r-project.org/doc/manuals/r-release/R-exts.html)
  and [R Language Definition](https://cran.r-project.org/doc/manuals/r-release/R-lang.html)
  — vectors, recycling, lazy evaluation, environments, conditions.
  Primo census R: `Rscript (R) version 4.6.1 (2026-06-24)` (§27).
- **[S2]** [Air documentation](https://posit-dev.github.io/air/) — the
  formatter and language server, `air.toml`, `air format --check`.
- **[S3]** [CVE-2024-27322](https://nvd.nist.gov/vuln/detail/CVE-2024-27322)
  — deserialisation of untrusted data in R via promise evaluation,
  fixed in R 4.4.0; the basis of §2's version floor and §18's rule.
- **[S4]** Diver catalogs in this workspace: LANG_TODO (R entry: air),
  `formatters/air.lua` (air invocation, root markers, stdin contract),
  `formatters/init.lua` (r formatter list: air, styler),
  `dap/r.lua` (vscDebugger attach model, `.vsc.listenForDAP()`, port
  18721, and the documented launch limitation).
