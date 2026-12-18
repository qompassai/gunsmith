# Tiger Style for Just — Scope, Modules, Platforms, Documentation

Detail for `TIGER_STYLE_JUST.md`. Open when splitting a large justfile,
choosing `mod` versus `import`, reasoning about working directories, or
writing cross-platform recipes and documentation that names recipes.

## Scope, imports, and directory semantics

- Variables and recipes are scoped to the justfile (and its modules);
  there is no global justfile namespace to pollute, and the ancestor
  search means the *nearest* justfile wins — a subdirectory justfile
  deliberately shadows the root one only when that is the project's
  stated layout.
- `import 'path.just'` splices another file's items into this one
  (with the importing file's definitions winning conflicts per the
  manual); imports suit shared *settings/recipes across sibling
  projects inside one repo*, while `mod` suits a namespaced subtree.
  Optional imports (`import?`) that silently skip a missing file hide
  configuration drift — allowed only where absence is a real supported
  state, commented as such.
- Working directory: recipes run in the justfile's directory.
  `invocation_directory()` recovers the invoker's directory where a
  recipe genuinely operates on "the file where I stand" (a formatter
  for the caller's tree); `[no-cd]` opts a single recipe out of the
  chdir; `set working-directory` relocates the whole file's recipes
  and is a header-comment-level decision. `justfile_directory()` and
  `justfile()` anchor paths that must not depend on either cwd.
- Environment scope: exported variables are the justfile's contribution
  to its children; a recipe needing one extra variable for one command
  sets it on that command (shell prefix) rather than exporting it
  file-wide.

## Modules and large justfiles

- `mod name` (stable since 1.31) loads `name.just` or `name/mod.just`
  as a submodule invoked as `just name recipe`. A module owns a
  subtree of concerns (deployment, docs, data) with its own private
  recipes and variables — the top-to-bottom layout recurses.
- Modules share the root's invocation environment but not its
  variables; cross-module values pass as invocation arguments or env,
  both documented. A module that reaches up two levels for a path uses
  `justfile_directory()` semantics deliberately — inside a module,
  paths anchor to the *root* justfile's directory per the manual, and
  a recipe that needs its own module's directory says how it gets it
  (a module-local variable from `module_directory()` where the floor
  allows) in its doc comment.
- `import` remains the flatter tool for one shared block of settings
  across sibling roots; a tree mixing both states the rule it follows
  (modules for namespaced work, imports for settings) once, in the
  root header.
- Size signal: when the root passes ~15 public recipes or a second
  owner appears, a module split is proposed in review — the split is
  by concern, never alphabetically. A justfile whose `--dump` output
  dwarfs the project's source has become the project; modules are the
  exit.

## Cross-platform recipes

- The portability unit is the recipe, not the file: platform
  attributes (`[unix]`, `[windows]`, `[linux]`, `[macos]`) select
  per-platform bodies of one recipe name, so callers (and other
  recipes) depend on the name, not the platform.
- The shell differs by platform in fact (PowerShell/cmd on Windows
  unless `set windows-shell` or a shebang interpreter is used): a
  cross-platform file either confines shell-shaped recipes to `[unix]`
  and writes Windows bodies in its native shell honestly, or routes
  real logic through a portable interpreter via shebang recipes
  (python3 is the usual choice — and then the body is reviewed under
  the Python guide).
- Path separators and line endings are the platform's; recipes compose
  paths with just's path functions (`absolute_path`,
  `parent_directory`, `file_name`, `extension`) rather than
  interpolating `/` and hoping.
- A file that is Unix-only says so in its header instead of failing
  mysteriously on Windows; CI covers the platforms the header claims.

## Just in documentation

A `just` command shown in prose is a claim: `just test` in a README
names a recipe that exists, with the behaviour the prose describes.
Documentation examples are checked by summary/dump tests — the README's
command list is compared against `just --summary` in the gate where the
project keeps one. Recipes renamed in the file are renamed in the docs
in the same change (the alias window exists precisely to make that
survivable). A fenced justfile excerpt in an article is either the
whole file (small ones) or a labelled fragment; an excerpt that
silently drops a guard teaches the anti-pattern with the guard's
absence as the lesson.
