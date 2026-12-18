# Tiger Style for Just — Arch Gates, Testing, Review, Anti-Patterns

Detail for `TIGER_STYLE_JUST.md`. Open when running the gates on the
Owner's Arch workstation, writing justfile tests, or doing a full review.

## Arch Linux development

The Owner's workstation is Arch Linux; the development loop is
(versions shown were installed at guide review, 2026-10-17):

```sh
# Confirm the toolchain actually installed (note where it lives):
paru -Q just            # not the source on this machine; see below
bash -lc 'command -v just just-lsp'   # ~/.cargo/bin/just (1.58.0), just-lsp 0.10.0
just --version

# Gates over a justfile, from the project root:
just --fmt --check --unstable          # format
just --dump > /dev/null                # parse + canonical print
just --dry-run check                   # trace a safe recipe end to end
just --summary                         # the public surface, for review

# Diver formats a buffer the same way stdin-wise:
#   just --fmt --unstable --justfile -
```

Rules: `just` on this machine comes from cargo (`cargo install just`
artefacts in `~/.cargo/bin`) — a project records its own provisioning
(Arch's `just` package is equally valid) and its floor, because two
machines on different 1.x lines format and evaluate identically only
within the compatibility promise, and the gates above are how that is
verified rather than assumed. `just-lsp` (0.10.0 at guide review) is
editor support; the gates are the contract. A missing tool is a
missing gate, not a passed one.

Note the `[confirm]` trap (verified against just 1.58): the prompt also
fires under `--dry-run` — a dry-run of a `[confirm]` recipe reads stdin
and blocks on a terminal — so dry-run tests cover the
*non-destructive* recipes, and destructive recipes are reviewed from
`--dump`, not executed, in gates.

## Testing

A justfile is tested like the command surface it is. Split evenly
between validation and adversarial cases; tests run in a scratch
checkout (a temp copy of the tree) so destructive recipes can fail
safely.

Validation (must pass):

- `just --fmt --check --unstable`, `just --dump`, and `just --summary`
  succeed; every public recipe appears with its doc comment.
- `just --dry-run` over every non-destructive recipe shows the
  commands the doc comments promise.
- Happy paths: the project's `check` recipe green in the scratch tree;
  default parameters produce the documented effects.
- Guards accept the documented boundary values (a count at the max,
  the first allowed target name).

Adversarial (must be rejected or handled as specified):

- A parameter one past each bound; an empty required parameter; a
  target name outside the allowed set: the guard fires before any
  side effect (verified by the scratch tree being untouched).
- Injection probes: a parameter containing `; rm -rf`, `$(...)`, a
  backtick string, a newline: the recipe treats it as data or the
  guard rejects it — the probe asserts nothing executed.
- A filename with spaces and one with a newline through any
  enumerating recipe.
- Running a mutating recipe twice (idempotence) and killing a long
  recipe mid-run (its cleanup story holds).
- `just` invoked from a subdirectory (ancestor search) and from
  outside the tree (failure is a clean "no justfile" error, not a
  half-run).

## Review checklist

- [ ] Version floor, platforms, and shell stated; settings block minimal and explicit.
- [ ] Default recipe is a listing/help or the project's documented entry point.
- [ ] Every public recipe has a doc comment carrying its contract.
- [ ] Parameters validated by a guard before any side effect.
- [ ] Destructive recipes carry `[confirm]` plus a target guard.
- [ ] No bare interpolation of external values; `quote()`/positional discipline.
- [ ] No backtick variables doing work at evaluation time.
- [ ] Working-directory assumptions written down per recipe that cares.
- [ ] Loops and fan-out bounded by named variables.
- [ ] `just --fmt --check`, `just --dump`, `just --dry-run` over the safe recipes green.
- [ ] Helpers `[private]`; groups used where the recipe count earns them.
- [ ] Failure cleanup (temp files, background processes) has a named owner.

## Anti-patterns

| Avoid | Prefer |
| --- | --- |
| Bare `just` running a build with side effects | Default recipe = listing/entry point. |
| `{{param}}` straight into a destructive command | Guard + `quote()` + `[confirm]`. |
| `` version := `curl ...` `` in an assignment | A recipe that fetches, pinned and checked. |
| Recipes calling `just other` for sequencing | Dependencies. |
| `cd` on line 1, work on line 2 | A shebang recipe or path-anchored lines. |
| `@`-silencing every line | Echo as audit; `@` for output lines. |
| `set export` for one variable's sake | Per-variable `export`. |
| A 400-line justfile | Modules and `scripts/`. |
| `rm -rf {{dir}}` | Guarded, anchored, enumerated deletion. |
| An undocumented env var read in a body | A named variable via `env(...)`. |
| `|| true` "because it sometimes fails" | A named exception with its reason. |
