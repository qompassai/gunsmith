# Debug session recipe

Concrete mechanics for a Moonwalk session. Adapt the existing probes in
`~/workspace/moonwalk-live/` rather than inventing new scaffolding.

## Pieces

- Adapter: `~/workspace/repos/moonwalk/publish/bin/moonwalk` (renamed
  from `lua-debug`, which no longer exists in either tree — corrected
  2026-12-01, U-DIVER; rebuilt from `~/workspace/repos/moonwalk` via
  `make.lua` / luamake, then re-published).
- DAP client: `~/workspace/moonwalk-live/dapclient.py` — `Session(log, port)`
  speaks DAP Content-Length framing over the adapter's stdio.
- Existing probes: `~/workspace/moonwalk-live/probe_*.py` — copy the newest
  one as a template.
- Debuggees: `~/workspace/moonwalk-live/debuggees/` — small Lua programs that
  `require` the real diver module under test and exercise it.

## Session shape (attach flow — the only working nvim mechanism)

`Session.launch()` cannot run Neovim: it forwards no `runtimeExecutable`,
and the adapter's bootstrap hardcodes `<exe> -e 'dofile(...)'` — nvim's `-e`
is Ex mode, broken by construction. Use attach instead: the debuggee starts
the adapter in listen mode itself, the probe connects to it.

```python
from session import Session, SessionLog

TARGET = "/home/hatch/workspace/repos/diver/lua/<module>/init.lua"
PROG = "/home/hatch/workspace/moonwalk-live/debuggees/<name>.lua"

log = SessionLog("<name>")
with Session(log, <port>) as s:
    # Debuggee (started separately, see below) calls
    #   dofile(publish/script/debugger.lua)
    #   dbg:start({address='@/tmp/<name>.sock'})   -- listen
    #   dbg:event('wait')                          -- releases at configurationDone
    # Probe: spawn headless nvim, poll for the socket, then attach.
    s.attach({"stopOnEntry": False, "client": True})
    bps = s.set_breakpoints(TARGET, [{"line": N}, ...])["body"]["breakpoints"]
    # On attach, setBreakpoints returns verified=false with
    # "Wait verify (source not loaded)" -- that is normal. Judge acceptance
    # by the echoed line numbers and hitBreakpointIds, not the flag.
    assert len(bps) == <expected>, "breakpoints rejected"
    stopped = s.configuration_done()
    tid = s.stopped_thread(stopped)
    # continue, inspect scopes, assert variable values
```

`stopOnEntry` belongs on the attach (or launch) config, not on `initialize`
(else the entry stop lands inside `debugger.lua`).

## DAP rendering quirks (empirically confirmed 2026-09-27)

- DAP integers render as floats (`'2.0'`) — compare numerically, never as
  strings. Binary strings render as `<binary, N bytes: …>`.
- `variables` on numeric-keyed tables: pass `filter='indexed'` **plus
  explicit `start`/`count`** — there are no defaults; omitting them returns
  empty.
- The DAP `Global` scope is a filtered cache; the full `_G` lives under the
  `Standard` scope.
- A breakpoint on the last line of a chunk fires a duplicate `stopped` event
  after continue (native-hook behavior) — expect it and continue past it.
  Similarly, a breakpoint on a line containing function calls may deliver
  extra `stopped` events (2x for one call, 3x for two); characterization
  proved side effects do not re-execute (duplicate delivery, not
  re-execution).
- Debuggee stdout goes to DAP `output` events and races process exit — do
  not assert on captured stdout. Use side-channel marker files for
  completion signals, and assert response content in the standalone phase.
- Attach completion is signaled by `terminated`, never `exited`. On
  teardown, nvim needs SIGKILL — it ignores SIGTERM when headless.

## Running the debuggee under Neovim nightly

The debuggee must execute inside headless nvim nightly with diver on the
runtimepath, so `vim.*` calls in the module under test are real:

```sh
~/workspace/tools/neovim-nightly/bin/nvim --headless --clean \
  --cmd "set runtimepath+=/home/hatch/workspace/repos/diver" \
  -l /home/hatch/workspace/moonwalk-live/debuggees/<name>.lua
```

(`-l` runs a Lua script; `--clean` keeps the nightly's own defaults while the
`--cmd` adds diver. Verify the module under test resolves to the refreshed
diver checkout before trusting a session.)

## Before blaming Moonwalk

Run the debuggee standalone with the exact command above and assert:

1. It exits 0.
2. Every line you set a breakpoint on actually executes (add a temporary
   `print` or counter if unsure — remove it after).
3. The `vim` API surface the module touches exists in the harness
   (`vim.deepcopy`, `vim.log`, `vim.fn.*`, `stat.size`, ...). The 2026-09-27
   incident was missing stubs, not a debugger bug.

## Rebuild / re-publish after a Moonwalk fix

1. Fix in `~/workspace/repos/moonwalk` per its AGENTS.md and the applicable
   tiger-style skill.
2. Rebuild with the repo's documented entry point (`make.lua` via luamake).
3. Re-publish so `publish/bin/moonwalk` is the fresh binary.
4. Re-run the failing probe — it must pass before the fix is committed.
5. Commit locally, push `qompassai/moonwalk@test`, report SHA + files.
