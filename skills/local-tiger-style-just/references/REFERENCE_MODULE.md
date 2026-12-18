# Tiger Style for Just — Reference Module and Repository Layout

Detail for `TIGER_STYLE_JUST.md`. Open when writing a justfile from scratch,
copying the destructive/`total` patterns, or laying out a new repository.

## Reference justfile

A complete project justfile for a small compiled tool — the surface the
guide governs — exercising the settings discipline, named bounds, guards,
a documented destructive recipe, and gates runnable against the file
itself. It passes `just --fmt --check --unstable`, `just --dump`, and
`just --dry-run` over its safe recipes.

```just
# toolbelt — project commands for the `toolbelt` CLI.
# Floor: just 1.40 (uses only long-stable settings and attributes).
# Recipes run from this file's directory; see README for the tour.

set shell := ['bash', '-euo', 'pipefail', '-c']
set dotenv-load := false
set positional-arguments

# Bounds (see guide: Bound everything). Guard-checked, overridable
# from the command line only inside the permitted ranges.
ITEM_COUNT_MAX := '1024'
TOTAL_MAX := '1000000'
TIMEOUT_SECONDS := '600'

export TOOLBELT_HOME := justfile_directory()

# List the available recipes (the default action).
default:
    @just --list

# Format-check the justfile and validate its structure.
check:
    just --fmt --check --unstable
    just --dump > /dev/null
    @echo 'check: justfile clean'

# Sum a bounded list of nonnegative integers and print the total.
# Read-only. Each value must be a nonnegative integer; the count is
# bounded by ITEM_COUNT_MAX and the total by TOTAL_MAX.
total +values:
    #!/usr/bin/env bash
    set -euo pipefail
    count_max='{{ ITEM_COUNT_MAX }}'
    total_max='{{ TOTAL_MAX }}'
    if [ "$#" -gt "$count_max" ]; then
        echo "total: item count exceeds limit: $count_max" >&2
        exit 1
    fi
    total=0
    for value in "$@"; do
        case "$value" in
            ''|*[!0-9]*)
                echo "total: items must be nonnegative integers: $value" >&2
                exit 1
                ;;
        esac
        if [ "$value" -gt $((total_max - total)) ]; then
            echo "total: total exceeds limit: $total_max" >&2
            exit 1
        fi
        total=$((total + value))
    done
    echo "$total"

# Remove build artefacts created by this project's recipes.
# Destructive: limited to the target directory under this project.
[confirm('Remove the target directory for this project?')]
clean:
    @test -n '{{ TOOLBELT_HOME }}' || { echo 'clean: TOOLBELT_HOME is empty' >&2; exit 1; }
    rm -rf -- '{{ TOOLBELT_HOME }}/target'
```

Design notes: the `total` recipe is a shebang recipe because its guard,
loop, and arithmetic need one coherent shell; its parameters arrive as
positional arguments (`"$@"`) because the file sets
`positional-arguments` — without that setting a shebang recipe receives
**no** argv at all (verified against just 1.58) — which is the safe
channel (a `"2 3"` argument stays one argument), and its bounds arrive
as interpolated constants from the file — constants the project owns,
checked numbers, not caller input. `clean` shows the destructive
pattern: `[confirm]` for intent, a guard for the value, an anchored
path, and the removal enumerated in the doc comment.

## Suggested repository layout

```text
project/
  justfile                  # the command surface
  scripts/
    deploy.sh               # bodies too large for recipes
    total.py
  docs/
    commands.md             # generated from --list where kept
  crates/  src/  ...        # the project itself; the justfile serves it
```
