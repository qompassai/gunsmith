# Toolchain, Layout, Sources, and Review Aids

Detail for `TIGER_STYLE_CSHARP.md`. Open with `muse.read` for Arch Linux setup and validation recipes, repository layout, source provenance, the full review checklist, or the anti-pattern table.


---

## 27. Arch Linux Development

Use a supported Arch installation and a coherent full-system update;
avoid partial upgrades. Arch packages .NET per major version from the
official repositories (`extra`): the current line is `dotnet-sdk-10.0`,
and versioned packages (e.g. `dotnet-sdk-8.0`, `dotnet-runtime-8.0`) let
older lines sit side by side while projects migrate.
A repo's `global.json` pin (§2) selects among installed SDKs; record
which SDK a project was validated against, because Arch will move.

Install the project's tools through the project's own manifest
(`dotnet tool restore` from `.config/dotnet-tools.json`) rather than
global installs, so formatter and generator versions travel with the
code. Tools Arch does not package — netcoredbg, for example — come
from the AUR or upstream releases: review the `PKGBUILD`, sources, and
checksums before building, as with any AUR package, and build as an
ordinary user.

Keep configuration, caches, and state in their proper XDG locations
when writing user applications. Do not put credentials in a repo, a
build cache, an environment dump, or a command line. The commands
below are validation recipes, not automatic installation scripts; run
project build code only after reviewing the repository and its
dependencies.

```sh
dotnet --info
dotnet --list-sdks
# Install the project's reviewed, pinned tools (formatter, generators).
dotnet tool restore
dotnet build -c Release
dotnet csharpier check .
dotnet format --verify-no-changes --severity warn
dotnet test -c Release
```

Editor support follows the pairing in this guide's SKILL.md: the
Roslyn language server (`Microsoft.CodeAnalysis.LanguageServer`, the
server the current VS Code C# extension is built on) is the house LSP;
OmniSharp remains a fallback for projects the Roslyn server cannot
load (legacy .NET Framework / Mono solutions, `dotnet-script` and Cake
files) and is otherwise not the default — it is a community project
whose maintainers describe progress as slow, and the ecosystem's
center of gravity has moved to the Roslyn server. [C4] The debugger is
netcoredbg (3.2.0-1092, June 2026, is the current release line), driven
through DAP. [C5] [C6]

---

## 29. Review Checklist

- [ ] Target framework, `LangVersion`, and SDK pins are explicit;
      nullable is enabled and warning-free.
- [ ] External input is rejected by explicit throw; invariants are
      asserted, and rejection survives Release.
- [ ] Assertions diagnose bugs; no side effects inside `Debug.Assert`.
- [ ] Numeric domain, units, and overflow policy are documented.
- [ ] Collections have count and byte budgets; LINQ materializes once,
      at a named point, under a bound.
- [ ] Ownership and disposal are clear on success, failure, and
      cancellation paths.
- [ ] State commits only after validation, or partial mutation is
      documented with its recovery.
- [ ] Async is async all the way; no `.Result`/`.Wait()`; cancellation
      propagates and stops owned work.
- [ ] Library awaits use `ConfigureAwait(false)`; app/engine context
      capture is deliberate and documented.
- [ ] Paths use a stated symlink and race policy; string prefixes are
      not containment.
- [ ] Processes have explicit argv lists, working directory,
      deadlines, and output bounds; no shell anywhere.
- [ ] Secrets are absent from logs, command arguments, build outputs,
      and fixtures.
- [ ] Dependencies are pinned and scanned; build-time code (targets,
      generators) has been reviewed.
- [ ] Ordering, culture, clocks, and randomness are explicit where
      output persists or is tested.
- [ ] Boundary, exhaustion, cancellation, and cleanup behavior are
      tested, validation and adversarial in equal measure.
- [ ] Ordinary functions are reviewed near 70 lines; formatting uses
      one tool (CSharpier) and its check passes.
- [ ] Exceptions to this guide name an owner, reason, evidence, and
      review date.

---

## 30. Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| `task.Result` / `task.Wait()` | `await` — async all the way (§21). |
| Empty `catch { }` | Handle it, translate it, or let it propagate. |
| `value!` to silence a nullable warning | Prove it (comment the proof) or redesign. |
| `new HttpClient()` per call | One long-lived instance or the factory. |
| A LINQ query enumerated three times | Materialize once, named, bounded. |
| `async void DoWork()` | `async Task DoWork()` (event handlers excepted). |
| Interpolated SQL strings | Parameterized commands, always. |
| `BinaryFormatter` | A bounded, allowlisted serializer. |
| `lock (this)` | A private, dedicated lock object. |
| Mutable static cache | Owned, bounded state with an eviction story — or none. |
| `catch (Exception)` in mid-layer code | Catch what the layer can interpret. |

---

## 40. Suggested Repository Layout

A minimal repository can place this guide at `docs/TIGER_STYLE_CSHARP.md`,
production code under `src/<Project>/`, and tests under
`tests/<Project>.Tests/` beside the code they exercise. The shared build
contract lives at the root: `Directory.Build.props`,
`Directory.Packages.props`, `global.json`, `.editorconfig`,
`.csharpierrc.json`, `.config/dotnet-tools.json`, and `nuget.config`.
Engine projects keep the engine's generated layout and add only the
guide's root policy files the engine tolerates.

In this skill, the guide lives in `references/` and the reference source in
`references/bounded-sum-reference.md`. No image/video files are required.
Treat the example as a teaching module and adapt its file/package layout
before adding it to a production repo.

Keep generated binaries (`bin/`, `obj/`), caches, credentials, and test
scratch directories out of version control. Record tool versions in CI logs,
with environment values redacted.

---

## 41. Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are adapted,
not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-14; use documentation matching your
pinned version):

- **[C1]** [.NET support policy: release types and end-of-support dates](https://dotnet.microsoft.com/en-us/platform/support/policy/dotnet-core)
- **[C2]** [C# language versioning: default language version per target framework](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-versioning)
- **[C3]** [Configure the C# language version (LangVersion values)](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/configure-language-version)
- **[C4]** [OmniSharp (omnisharp-roslyn): project status and editor guidance](https://github.com/OmniSharp/omnisharp-roslyn)
- **[C5]** [Samsung netcoredbg releases (3.2.0-1092, June 2026)](https://github.com/Samsung/netcoredbg/releases/tag/3.2.0-1092)
- **[C6]** [Arch Linux AUR: netcoredbg package](https://aur.archlinux.org/packages/netcoredbg)

The numeric limits, naming choices, function-size review threshold, and example
API are this guide's policy choices, not claims that the language specification
mandates them. Arch package facts (per-version `dotnet-sdk-*` packages in
`extra`) were checked against the Arch Linux package database on the same
date. No toolchain run is claimed for this guide beyond the source checks
recorded here; run the §27 recipes against your pinned SDK before relying
on them in CI.
