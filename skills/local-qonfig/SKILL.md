---
name: "local-qonfig"
description: "Use qonfig, the estate's dotfile manager (Rust port): parse, validate, plan, and apply link/clean/create/shell configs in YAML, JSON, or JSONC via its CLI, MCP server (modern era only), or A2A face; view a config as a 3D scene in its TUI. Use when working with qonfig configs, previewing or applying dotfile changes, or wiring qonfig into fleet tooling."
metadata:
  content_label: sfw
---

# Qonfig — Fleet Skill

Qonfig (qompassai/Qonfig) manages dotfiles: a config file
lists tasks keyed by directive — `defaults`, `clean`,
`create`, `link`, `shell` — and qonfig links sources from
a base directory into their destinations. The Rust port
(0.2.0) carries one core with three faces over a single
dispatch, so CLI, MCP, and A2A calls return identical
results.

## Faces

- **CLI** (hand surface): `qonfig parse|validate|plan|apply
  -c FILE -d DIR`, `qonfig tui -c FILE`, `qonfig selftest`.
  The Python flag shape (`qonfig -d DIR -c FILE`) still
  works and means apply.
- **MCP**: `qonfig serve` on stdio, rmcp, **modern era
  only (2026-07-28)** — sessions open with
  `server/discover`; any `initialize` is refused `-32022`
  by the era guard. Tools: `config_parse`,
  `config_validate`, `config_plan`, `config_apply`,
  `scene3d`, `selftest`. Registry name `ai.qompass/qonfig`;
  `server.json` + `.well-known/` cards in the repo are
  derived from the live surface by `qonfig card` /
  `qonfig server-json` — never hand-edit them.
- **A2A**: `qonfig a2a` on `127.0.0.1:8737` (std::net
  HTTP JSON-RPC). Card at `/.well-known/agent-card.json`;
  `message/send` with a data part `{"tool", "arguments"}`
  runs the MCP tool of that name, synchronously.

## Discipline

- **Plan before apply.** `config_plan` is a pure dry run:
  every link gets an action (create / already-linked /
  relink / replace / blocked + reason). Apply executes
  exactly the plan and **refuses before mutating** if any
  step is blocked.
- **Shell entries never run by default.** Apply counts
  them refused unless the caller passes `allow_shell`
  (CLI `--allow-shell`). That flag runs the config's own
  commands — treat it with the same care as running the
  config by hand.
- **Formats are twins.** YAML, JSON, and JSONC decode to
  one model; the repo's shipped `qonfig.yaml` /
  `qonfig.jsonc` pair is the standing parity fixture.
- **Semantics:** `defaults` replace per-directive, never
  merge; link `null` is an explicit skip; link sources
  must live inside the base directory; `clean` removes
  only broken symlinks resolving into the base.
- **XDG:** qonfig's own discovery/state follows XDG by
  default (rootless; `$XDG_CONFIG_HOME/qonfig/qonfig.yaml`
  when no config is named). The files it manages are the
  user's declared destinations — its subject matter, not
  its own state.

## The 3D view

`qonfig tui -c FILE` renders the config as a 3D graph
(directive layers in depth, link edges source →
destination) in 24-bit colour. `--dump-frame` prints one
frame without a TTY; `--png PATH` captures one. The
`scene3d` tool returns the same frame to agents.
