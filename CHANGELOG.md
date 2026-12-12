# Changelog — gunsmith

All notable changes to gunsmith are recorded here.

## 0.7.0 — 2026-12-12

- Launch-profile cards: a card may declare `params.profiles` — one entry per launch shape, each with its own invocation args and the exact tool set that launch serves. `declared_tools` reads the union of the profile sets; `card_verify` enumerates every declared launch and diffs its own set (plus a consistency diff of `params.tools` against the profiles union); `card_regenerate` re-fetches every declared launch and rebuilds the union, the per-launch sets, the profile groupings, and the description from the measured surfaces. First profiled regeneration names the profiles via the op's `profiles` argument or the CLI's `--profiles <file.json>`; afterwards the card carries them forward. Commissioned by the fathom card cure (Owner ruling 2026-12-12): the card must reflect the server's current tools, not only its default launch's.

## 0.6.0 — 2026-12-11

- Fleet shape cure (2026-12-11): identity stamps refreshed to the current main tip (`97d8e94`); `server.json` already declares the 0.6.0 landing version. No code or tool-surface change.
- Added `flake.nix` (fleet devShell template) and README header-kit badges.
