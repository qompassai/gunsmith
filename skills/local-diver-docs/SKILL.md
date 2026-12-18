---
name: local-diver-docs
description: Query versioned language-reference metadata instead of curling docs. Use before fetching any language documentation, stdlib reference, or syntax guide — the local store is version-accurate and costs no network.
metadata:
  content_label: sfw
---

# diver-docs

## Purpose

Versioned language-reference metadata for AI agents, introspected from
The Owner's installed toolchains — never scraped. Query it instead of
curling docs sites and parsing HTML.

## Rule

**Before curling any language documentation, stdlib reference, or
syntax guide, query diver-docs.** It is local, version-pinned, and
already parsed. Only hit the network when diver-docs has no entry for
what you need — and then say so in your report.

## Query

```bash
diver-docs <lang> [version] <query>
```

- `version` defaults to the newest cached. Pin it when the task needs a
  specific toolchain: `diver-docs python 3.14.10 asyncio.run`.
- Query matches dotted paths (`os.path.join`), keywords, and construct
  names. Rank: exact > prefix > substring. Top 10 hits, JSON out.
- Exit 0 on hit, 1 on miss (stderr lists cached versions).

```bash
diver-docs python print
diver-docs python 3.14.10 asyncio.run
diver-docs lua string.find
diver-docs lua 5.4 table.insert
diver-docs bevy World.spawn
diver-docs bevy 0.19 bevy_color.Color
diver-docs cuda cudaMalloc
diver-docs cuda 13.5.0 cuInit
```

## What's inside

Each hit carries the real signature from introspection plus a one-line
doc. Full docstrings stay in the toolchain — query the local `pydoc` /
`go doc` / `rustdoc` for depth, not the web.

| lang   | source                   | versions cached |
|--------|--------------------------|-----------------|
| python | pydoc introspection      | 3.14.10         |
| lua    | interpreter dump         | 5.5             |
| bevy   | rustdoc JSON introspection | 0.20 (built from 0.20.1), 0.19 (built from 0.19.1) |
| cuda   | header introspection (prototypes + Doxygen first lines + enum constants, from `/opt/cuda/include`) | 13.5.0 |

## Versions

- Store: `~/.local/share/diver/docs-meta/` (`$XDG_DATA_HOME`-aware).
- `manifest.json` lists cached versions newest-first.
- New toolchain installed? Run `:DiverDocsUpdate` in Neovim (or
  `lua/dev/docs/bin/py_introspect.py --out` directly) to add its version.
  Old versions stay cached for pinning.

## Adding a language

Write an introspector that dumps the schema JSON (see
`~/.config/nvim/lua/dev/docs/SCHEMA.md`) from the installed toolchain —
`rustdoc --output-format json` for Rust, `go doc` for Go — never by
scraping. Register it in `lua/dev/docs/init.lua`'s `M.update()`.

## In Neovim

- `:DiverDocs <lang> [version] <query>` — hits in a float.
- `:DiverDocsUpdate` — regenerate for installed toolchains.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
