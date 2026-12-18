# Tiger Style D — the full guide (DRAFT)

Companion to `../SKILL.md`; the operational core lives there and this
guide carries the depth. Draft status (2026-10-26): the toolchain
facts below were verified on the estate's machines on that date;
everything else is the Tiger Style core (safety > performance > DX,
explicit contracts, bounded work, no hidden behavior) expressed in
D idiom.

## 1. Toolchain of record

Verified census, 2026-10-26:

| Tool | Role | Primo | Sandbox |
|---|---|---|---|
| LDC (`ldc2`) | compiler of record | 1.43.0 (`ldc` package) | absent (primo builds) |
| dub | build/dependency driver | 1.42.0 | absent |
| serve-d | LSP server | 0.7.6 packaged, **does not launch** (see §2) | absent |
| DCD (`dcd-server`/`dcd-client`) | completion engine under serve-d | 0.16.3, runs | absent |
| dfmt | formatter | 0.15.2, runs (stdin→stdout) | absent |
| D-Scanner (`dscanner`) | linter | **absent** — candidate: AUR `dscanner`, or `dub fetch dscanner && dub run dscanner` | absent |

Compiler choice: LDC is the estate's compiler (LLVM backend, the
optimization and DWARF quality the DAP path depends on). DMD is the
reference compiler and a useful second opinion for frontend bugs;
GDC is not in the estate's path. A project that only builds under
one frontend says so in its dub.json/docs.

## 2. The serve-d launch failure (evidence, 2026-10-26)

Primo's packaged serve-d 0.7.6-1 fails before printing anything:

```
serve-d: error while loading shared libraries:
libphobos2-ldc-shared.so.111: cannot open shared object file
```

`ldd` shows both `libphobos2-ldc-shared.so.111` and
`libdruntime-ldc-shared.so.111` unresolved; the system LDC 1.43
ships only the `.113` pair. The packaged binary was built against
an older LDC. Remedies, in order of preference: rebuild the AUR
`serve-d` package against the installed LDC; or build
Pure-D/serve-d from source with dub + LDC 1.43. Until one lands,
editor LSP for D is unavailable on primo — DCD and dfmt still run,
and the headless bridge (theodolite) refuses the entry at its
version probe, which is the designed behavior for a binary that
cannot start.

## 3. Language discipline in depth

### Attributes as contracts

D's attribute system is its contract language. `@safe`, `pure`,
`nothrow`, `@nogc`, `const`/`immutable` are not decorations; they
are the machine-checked half of the function's signature, and
review reads them as such.

- A function that loses `@safe` to do one pointer trick gets a
  `@trusted` wrapper around exactly that trick, with the safety
  argument in a comment: what is pointed at, who owns it, why the
  bounds/lifetimes hold.
- `@trusted` applied to a whole scope is a known anti-pattern
  (D-Scanner has a dedicated check) — new code inside the scope
  silently inherits trust it never earned.
- `pure` failures caused by impure leaf calls are fixed at the
  leaf or the design changes; `cast` tricks to fake purity are
  review failures.

### Ownership and the GC

D is garbage-collected by default, and Tiger Style does not
pretend otherwise. The discipline is about *knowing* where
allocation happens:

- Hot/bounded paths declare their allocation story: `@nogc` where
  provable, explicit allocator use
  (`std.experimental.allocator`) where not.
- Long-lived resources (files, sockets, subprocesses, mmap
  regions) are owned by structs with destructors and released by
  `scope(exit)` at the acquisition site when the lifetime is
  lexical.
- Returning slices of stack buffers, storing `scope` slices, and
  escaping references to loop locals are the D equivalents of
  use-after-free; `@safe` + DIP1000-era checks catch many, review
  catches the rest.

### Ranges

Phobos' range taxonomy is the standard library's spine. Write
algorithms against the weakest range kind that suffices, state it
in the template constraint (`if (isInputRange!R)` and friends),
and `static assert` the contract in unittests with both a minimal
conforming range and a deliberately non-conforming one (the
adversarial half). UFCS chains are readable exactly as long as
each step's element type stays obvious; when it stops being
obvious, name the intermediate.

### Errors

Two channels, never blurred:

- **Exceptions** for boundary failures a caller may recover from
  (I/O, parse, protocol): dedicated types derived from
  `Exception`, messages carrying bounded context (never a whole
  input buffer).
- **`assert` / contracts** for invariants: `in` parameters checks,
  `out` result checks, `invariant()` for class/struct state —
  with the standing rule that `-release` removes them, so nothing
  the program needs to *be correct* may live only in a contract.

`std.exception.enforce` is the bridge: boundary validation that
reads like an assertion and throws like an error.

### Bounded metaprogramming

Templates, mixins, and CTFE are compile-time execution with a
real budget. Rules: recursion depth in templates is capped by
construction or by a `static assert`; string mixins are confined
to named generator functions whose output a test pins; CTFE-heavy
initialization moves to `static immutable` data built once, with
the build-time cost noted when it is user-visible.

## 4. Tooling gates for a D change

In order, per change, with versions recorded:

1. `dub build` (or the project's build command) under the pinned
   LDC, project warnings as errors.
2. `dub test` — unit tests, half validation / half adversarial.
3. `dfmt` check: formatting is dfmt's verdict, not the reviewer's.
4. `dscanner -S` with the project's `dscanner.ini`; suppressions
   are per-check, named, and dated in the ini file.
5. Editor gate where applicable: serve-d through the live editor
   config reports zero diagnostics for the touched files (owed
   until §2 is resolved on primo; the headless bridge's refusal
   is the interim evidence, not a pass).

## 5. Debugging

No D-specific DAP server exists. The path is native: build with
`ldc2 -g` (dub `--build=debug`), debug under LLVM's `lldb-dap`
(LLDB carries D demangling and D type support in LLVM core) or
`codelldb`. Expression evaluation in the debugger is the weak
point of D debugging — prefer logging/assert-driven diagnosis for
D-specific values and the debugger for control flow and memory.
