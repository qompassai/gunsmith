---
name: local-diver-lsp-config
description: Regenerate Neovim LSP configs in qompassai/diver with code-action support. Use when adding code actions to a diver lsp/<server>_ls.lua config, or when the Owner asks to regenerate diver LSP configs.
metadata:
  content_label: sfw
---

# Diver LSP Config Regeneration

## Purpose

Regenerate `lsp/<server>_ls.lua` configs in the Owner's diver repo, adding
code-action support while keeping diffs surgical and preserving repo
conventions. The Owner's todo list tracks ~60 servers confirmed for code actions;
this skill encodes the workflow so each one is handled the same way.

## Repo location

Live shallow clone at `~/workspace/repos/diver`. Refresh before work:

```sh
git -C ~/workspace/repos/diver pull --ff-only
```

## Workflow

1. Work from the clone's current file; diff any user-supplied copy against it
   so you edit the live version.
2. Read the repo's `AGENTS.md` and the relevant `SKILLS.md` section before
   editing. Repo rules are authoritative: strict LuaLS profile in
   `lsp/lua_ls.lua` (`checkTableShape=true`, type-check Error,
   `undefined-field` Error), formatter profile in `lsp/stylua_ls.lua`.
3. **Verify the server's code-action kinds from upstream docs or source
   before hardcoding them in an `only` filter. Never invent kinds.**
   - Verified examples: biome → `quickfix.biome`,
     `source.organizeImports.biome`, `source.fixAll.biome` (Biome 2.x);
     astro-ls → TypeScript-family `source.*` kinds, read at runtime from
     `client.server_capabilities.codeActionProvider.codeActionKinds`.
   - If support can't be verified: use the guarded, capability-driven
     command pattern (see ansible_ls.lua) and state the assumption loudly.
     Never add `BufWritePre` save-hooks speculatively.
4. Apply the repo's established patterns:
   - **Save-hook auto-fix** (ruff_ls.lua, biome_ls.lua): module-local
     `*_action(bufnr, kind)` helper or inline `buf_request_sync`,
     per-buffer augroup (`<name>_..._ .. bufnr`), `BufWritePre`.
   - **Data-driven command** (ts_ls.lua): buffer-local
     `Lsp<Name>SourceAction` filtering `vim.startswith(action, 'source.')`
     from the server's advertised kinds.
5. LuaLS's `lsp.*` types are closed-world and cannot express every real
   request: `lsp.CodeActionKind` is a fixed union with no server-specific
   kinds (`quickfix.biome` fails it), `lsp.CodeActionContext.diagnostics`
   is required, and `make_range_params`'s `{ uri: string }` shape does not
   satisfy `lsp.TextDocumentIdentifier`. Never fight an annotation with
   casts or suppressions: build request tables as plain literals in one
   shot (no post-hoc field injection like `params.context = ...`) and
   leave them unannotated when the annotation cannot express reality.
   `vim.lsp.buf_request_sync` accepts a plain `table`.
6. Keep the diff surgical: touch only what the task needs, don't reformat
   neighbors, match the file's existing indent/quote/annotation conventions
   (do not migrate files to a different style). Flag pre-existing oddities;
   don't fix them unasked.
7. Validate (updated 2026-12-01, U-DIVER — the gates of record per the
   diver command audit, superseding the old "no nvim in this
   environment" text):
   - `luac -p` on every touched file, `git diff --check` from the clone.
   - **Headless Neovim nightly load check** — headless nvim nightly
     exists in this environment at
     `~/workspace/tools/neovim-nightly/bin/nvim` (used by the moonwalk
     harness and by the command audit, which ran the full diver config
     headless). Load the config headless; a clean parse is not a load.
   - **Luacheck alphabetization sweep** — mandatory after any reorder
     of top-level definitions (`~/AGENTS.md`, 2026-10-06 hazard):
     reordering `local function` definitions alphabetically breaks Lua
     lexical scoping silently (the call compiles as a global lookup);
     `luac -p`, line-multiset diffs, and headless startup all pass on
     the broken file. The gate that catches it is luacheck scope
     analysis: an "accessing undefined variable X" warning paired with
     an "unused function X" for the same name in the same file is the
     signature. The command audit's gate of record: "luacheck on all
     four touched Lua files: 0 warnings / 0 errors (the
     alphabetization-hazard sweep)".
   - Still not in this environment: stylua / lua-language-server —
     say so explicitly; the Owner runs `stylua --check --config-path
     .stylua.toml` and the LuaLS gates locally per the repo's SKILLS.md.

## The theodolite bridge and the Rust route (standing route)

Config files are only half the surface. **Theodolite is the estate's
unified LSP bridge** (MEMORY.md; deployed 1.0.0, `~/AGENTS.md`
2026-11-09) — diver LSP work routes through it, and a lane working
from this skill alone must know the bridge exists before changing
what it serves.

**Rust route — the bacon-ls cure of record** (`~/AGENTS.md`, proven
2026-11-10, theodolite-rust-route-review; full record
`~/workspace/theodolite-rust-route-review-20261110/REVIEW.md`). The
route silently zeroed at three layers; the standing configuration in
primo's `bacon_ls.lua` / bridge config carries the cure:

1. bacon-ls 0.23.0's default backend is Cargo; the Bacon backend
   engages only via `initialization_options { useBaconBackend = true }`.
2. The Cargo fallback's project-root search dies on non-git trees
   under the bridge.
3. `line_format` in bacon.toml must be **single-line** (the wrapped
   multi-line form eats a separator the parser needs).

Operating rule: the bacon locations file must exist and be current
**when the session starts** (mid-session creation is not picked up) —
producer first (`bacon --headless -j bacon-ls` or editor bacon), then
theodolite. A zero diagnostic count counts as VERIFIED only with a
same-session-shape positive control; `session_status` printing
`not_started` is not a failure signal. Past Rust-lane zeros taken
before the cure are unverified until re-run. A lane regenerating the
Rust LSP config without this cure re-ships the silent-zero bug.

## Operating Rules

- Match the file's existing conventions; `---@type`/`---@param` annotations
  where the repo uses them; module-local helpers above the returned table.
- Hardcode `only` kinds only when verified upstream; otherwise filter
  advertised kinds at runtime.
- No `BufWritePre` code-action hooks for servers without verified support.
- If the server's `cmd` doesn't speak LSP (e.g. a bare CLI like
  `statix check --stdin`), don't wire LSP code actions — flag it and ask.
  (statix code actions exist via the none-ls CLI wrapper, a different
  mechanism from `vim.lsp.Config`.)
- Deliver regenerated files/diffs; never push to the user's repo without
  explicit confirmation.

## Output Contract

Regenerated `*_ls.lua` files that parse cleanly, contain only task-serving
changes, follow repo conventions, and come with any unverified assumptions
stated in the handoff — not buried in the code.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
