<!-- Detail file for TIGER_STYLE_JULIA.md — toolchain, Arch, notebooks, docs, sources. -->
# Tiger Style Julia — Toolchain, Notebooks, Documentation, Sources

Detail for `TIGER_STYLE_JULIA.md` §2, §13, §14. Open when setting up
or diagnosing the Julia toolchain/editor pairing, promoting notebook
or REPL code, writing documentation examples, or checking sources.

## Toolchain pairing (as reviewed 2026-10-17)

- **LSP:** LanguageServer.jl (with SymbolServer/StaticLint) — Diver's
  `lsp/julia_ls.lua` launches it through the `julia` binary using the
  `nvim-lspconfig` depot environment
  (`~/.julia/environments/nvim-lspconfig` in the config's
  construction). The server therefore requires a working Julia
  installation and that depot environment to exist. Editor support
  appearing is evidence the toolchain works; its absence is diagnosed
  at the probe below, not in the editor.
- **Formatting:** `jlfmt`, the command-line interface of
  JuliaFormatter.jl — Diver's `formatters/julia_formatter.lua` runs it
  with `--config-dir` pointed at the buffer's directory, so the
  project's `.JuliaFormatter.toml` governs.
- **Debugging (DAP):** not configured in Diver for Julia.
  DebugAdapter.jl is recorded in Diver's adapter verdicts as an
  opt-in candidate only ("validate latest release + standalone entry
  point before adding") — it is not part of this pairing.
- **Indexing (SCIP):** not configured in Diver for Julia.

A missing tool is a missing gate, not a passed one. At review time
(2026-10-17) the Julia toolchain itself was **not installed** on the
development machine (verified by package query and PATH probe below),
so this guide's Julia gates are documented for the machine that has
the toolchain and are honestly reported as not-run where they were
not run. Toolchain validation scope — including that verified absence
from both machines at review time — is recorded in the Lang-25
program report. Re-probe before assuming either way now.

## Arch Linux development

The Owner's workstation is Arch Linux.

```sh
# Probe before assuming (this guide's own evidence, 2026-10-17):
paru -Q julia            # -> package not found on the workstation
bash -lc 'command -v julia jlfmt'   # -> absent from PATH

# Once installed (Arch 'julia' package, or juliaup for per-version
# management), the loop is:
julia --project=. -e 'using Pkg; Pkg.instantiate()'
jlfmt --config-dir=. src test      # format gate via Diver's pairing
julia --project=. -e 'using Pkg; Pkg.test()'
julia --project=. src/main.jl      # or the package's entry point
```

The toolchain is provisioned per machine and verified by the probe
above — a guide or script that assumes `julia` exists without
checking repeats the census error this section records. Arch's
`julia` package and `juliaup` (the version manager from the Julia
project) are the two sane sources; a project records which one its
gates run against, and the version itself, not "latest".

## Notebooks and interactive work

Pluto and Jupyter notebooks are the REPL lane: exploratory, reactive,
and the source of much production Julia by promotion.

- A notebook cell is a future function wearing a disguise: cells that
  compute keep inputs at the top, avoid mutating globals across cells
  (Pluto's reactivity punishes exactly this), and name their outputs
  like functions do.
- Promotion is a deliberate edit, not a copy: moving notebook code
  into a package re-runs the guide over it — types annotated, globals
  become arguments, bounds named, `using` lists made explicit and
  minimal.
- Notebooks committed to a repository pin their environment (a
  `Project.toml` beside the notebook; Pluto embeds its own) and are
  re-executable top-to-bottom; a notebook that only runs in the
  author's session state is a screenshot with extra steps.
- The REPL is for exploration: `Revise` workflows, `@edit`,
  `@code_warntype` spelunking. Nothing ships from a REPL transcript;
  it is transcribed into files and gated by the loop above.

## Julia in documentation

Code blocks in prose are real code: a `julia`-fenced example is run
(Documenter's doctest where the project uses Documenter, or an
extraction gate) before the document ships, or is visibly a fragment
and labelled as one. Output shown beside an example is the output the
current version produces — version-shaped outputs (the `1.13.2`-style
REPL renderings, `Vector{Int64}` spellings) are regenerated when the
floor moves, not hand-preserved. An example that violates the guide
(an unbounded `collect`, a pirated method) is rewritten, because
documentation is where the anti-pattern is taught or killed.

## Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the
document structure and engineering priorities. Its language-specific
rules are adapted, not mechanically renamed. Primary conceptual
source: [TigerBeetle Tiger
Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation
matching your pinned version):

- **[J1]** [Julia release history (endoflife.date index of
  record)](https://endoflife.date/julia) — 1.13 released 2026-09-10
  (1.13.2 current patch at review time); 1.10 is the LTS line;
  1.12/1.11 support windows.
- **[J2]** [The Julia Manual](https://docs.julialang.org/en/v1/) —
  semantics cited throughout: type stability and the performance
  tips, multiple dispatch, `missing` semantics, string indexing, the
  interfaces chapters.
- **[J3]** [Julia style guide (in the
  manual)](https://docs.julialang.org/en/v1/manual/style-guide/) —
  the community conventions the naming section states exactly.
- **[J4]** [JuliaFormatter.jl CLI
  documentation](https://github.com/domluna/JuliaFormatter.jl/blob/master/docs/src/cli.md)
  — the `jlfmt` program Diver's `formatters/julia_formatter.lua`
  declares as its source.
- **[J5]** [LanguageServer.jl](https://github.com/julia-vscode/LanguageServer.jl)
  — the server Diver's `lsp/julia_ls.lua` launches through the
  `julia` binary.

The numeric limits, naming choices, function-size review threshold,
and example API are this guide's policy choices, not claims that the
language specification mandates them.
