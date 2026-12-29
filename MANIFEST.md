# OPT FLEET INSTALL — MANIFEST

**Commissioned:** 2026-12-08 11:21 PT (Owner ruling: "add every mcp/app binary
across the fleet"). **Executed:** 2026-12-08, Pax subagent lane.
**Placement rule:** `~/workspace/publish-pass-prep-20261208/PLACEMENT-RULE.md`
(per-name `/opt/<name>/{bin,config,specs,tools}`; bin/ is the only PATH part).

**Status of this manifest: PARTIAL — 5 of 14 homes populated and verified;
9 members' builds are queued, detached, and self-completing on primo**
(see §0 — the blocker is named, mechanical, and outside this lane's control).

---

## 0. The blocker (read first)

Primo's heavy-compute lock `/tmp/primo-heavy.lock` was held for the entire
execution window by another lane's GPU job
(`/mnt/bulk2/harness-smoke-20261208/work/orchestrate.py`, elapsed ≥45 min at
last check), behind a queue of at least seven other lanes' jobs (clippy,
cargo test --workspace, hands-on-app build, rederive.py, two CUDA inference
jobs, a gate rig). Per the estate rule (one heavy job at a time, flock-held)
this lane queued rather than contended. Both of this lane's build chains are
**detached on primo and will complete in queue order without further
intervention**:

- Chain 1 (bunker retry): remote bash still queued as
  `flock -x /tmp/primo-heavy.lock env RUSTC_WRAPPER= SCCACHE_DISABLE=1 cargo
  build --release -p bunker-server -p bunker-client -p bunker-proxy` in
  `~/opt-build/bunker`, build log `/tmp/bunker-build.log` (0 bytes = not yet
  started at last check). Its install echoes went to a stdout pipe orphaned
  by a runtime restart on the hatch side — the `cp` steps do not depend on
  that pipe, but the harvest pass must verify `/opt/bunker/bin` rather than
  assume it.
- Chain 2 (ache → fathom → lumen → phlow → ardor → torogao →
  spine-transcode → rose): running detached, log at
  `~/workspace/opt-fleet-install-20261208/buildRest.log`; per-member build
  logs at primo `/tmp/<member>-build.log`. Its first flock (ache-mcp) was
  queued and alive at last check.

**Harvest (for Pax):** when the lock queue drains, read the two chain logs,
then re-run the smoke + sha256 pass per member from the installed `/opt`
paths and append the results to this manifest. The `~/opt-build/<member>`
worktrees on primo (detached at the main tips recorded below) hold the
built `target/` trees the harvest needs — they are not cleanup candidates
until the harvest is recorded.

**Sentinel pair:** none was supplied to this lane by a verifier; the
positive controls in §3 are lane-run controls, not verifier sentinels.
Shortfall stated per the sentinel-pair clause.

---

## 1. Per-member sections

### fathom — QUEUED (chain 2)
- Repo of record: primo `~/.GH/Qompass/fathom`, local main
  `d2205af762ad64060da96af4ba8fdb3ce4593edc` (== GitHub main).
- Binary set (census from tree): `fathom` (crates/fathom-cli, `[[bin]] name =
  "fathom"` — the MCP server ships inside it: `fathom serve`, rmcp modern
  era over stdio/HTTP) → `bin/`; `fathom-tui` → `tools/`. The
  `fathom-mcp-server` crate is **library-only** (no `[[bin]]`, no
  src/main.rs) — no separate MCP binary exists by design.
- Build: `cargo build --release -p fathom-cli -p fathom-tui` in clean
  detached worktree `~/opt-build/fathom`. Specs: `server.json`
  (ai.qompass/fathom 0.2.0) → `/opt/fathom/specs/`. Config: none in repo
  (fathom.toml is operator-local).
- Note: builds from main `d2205af` only — none of the unlanded programme
  branches (audio/Zen/sprite/moc3/animclip/entry-cure stack) are in this
  binary; they land through the publish pass's own order (inventory §6).

### spine-transcode → **spina** — QUEUED (chain 2, last Rust step)
- **Naming (Owner, 2026-12-08 11:36 PT, recorded in MEMORY.md):** the
  transcoder is now named **spina** (repo home qompassai/spina). The /opt
  home renames `/opt/spine-transcode` → `/opt/spina` on the Owner's next
  one-line act; **until then installs stay under `/opt/spine-transcode`**,
  and the crate's binary is still named `spine-transcode` (package
  spine-transcode 0.1.0).
- Source of record: hatch `~/workspace/spine-transcoder-20261207/crate/`
  (not a git repo — file tree with md5 evidence). Copied to primo
  `~/opt-build/spine-transcode`; all six `src/*.rs` md5s verified identical
  to the tree of record (emit 220b7383…, main 2a38bbb0…, model d84bb780…,
  pose ed6a74f5…, read_json 9cefbb1f…, read_skel 8c20fa3e…).
- Binary set: `spine-transcode` (src/main.rs; subcommands verify/selftest/
  census class) → `/opt/spine-transcode/bin/`. Build queued:
  `cargo build --release` in the copied tree.
- State note: the tree of record carries the landed M7 files; the
  reader-completion stack (249/253) is NOT in it — that landing is the
  publish pass's S-2 step, not this install's.

### torogao — QUEUED (chain 2)
- Repo of record: primo `~/.GH/NTRanch/torogao-land`, local main
  `b03edeb5057ba554f0dee085296c7aed6049c757` (the `~/.GH/NTRanch/torogao`
  clone carries the same main).
- Binary set: `torogao` (torogao-cli `[[bin]]`, the server.json package,
  io.github.NTRanch/torogao 0.6.0) → `bin/`; `actor-mcp` (torogao-actor-mcp)
  → `bin/`; `torogao-app` (the app binary) → `bin/`; `rig-check`
  (torogao-cli's second bin) → `tools/`. Build:
  `cargo build --release -p torogao-cli -p torogao-actor-mcp -p torogao-app`
  in `~/opt-build/torogao`. Specs: `server.json` → `/opt/torogao/specs/`.
- The remaining ~17 workspace bins are internal lane tools, not the
  shipped surface; not installed.
- **The torogao-land push stays OWNER-HELD** (inventory §7.4) — this
  install is local-only and implies nothing about the push.

### lumen — QUEUED (chain 2)
- Repo of record: primo `~/.GH/Qompass/lumen`, local main
  `3fe8613f267ef15a36aff3b6b352667d4fc47d39`.
- Binary set: `lumen` (root package lumen-mcp, `[[bin]] name = "lumen"`)
  → `bin/`; `lumen-factory`, `lumen-gl-oracle` → `tools/`. Build:
  `cargo build --release -p lumen-mcp -p lumen-factory -p lumen-gl-oracle`
  in `~/opt-build/lumen`. Specs: `server.json` (ai.qompass/lumen 0.2.0);
  config: `lumen-policy.toml` → `/opt/lumen/config/`.
- **Name change at main:** no `lumen-mcp-server` binary is produced by
  main anymore — the Nov 15 `~/.cargo/bin/lumen-mcp-server` install is a
  stale name from a superseded layout (see §4).

### sam3rs — ✅ INSTALLED + MIGRATED
- Source: the adopted seat (sam3rs @ `0ff21ce`, Apache-2.0; SAM 3 weights
  Meta's under the SAM License, Owner-authorized). No rebuild — the seat
  was migrated whole, per the commission's preference.
- Migration mechanics (recorded because they will recur): `rmdir
  /opt/sam3rs` is **permission-denied for phaedrus** — unlinking an entry
  of `/opt` needs write on `/opt` itself, which is root-owned; ownership
  of the entry does not suffice. The seat's contents were therefore moved
  entry-by-entry into `/opt/sam3rs` (write inside the dir is phaedrus's),
  the emptied old dir removed, and the transition symlink left:
  `~/.local/share/pax/sam3rs` → `/opt/sam3rs` (exactly one transition;
  broker.py/selfcheck.sh/proof.sh/build.sh/run-all.sh reference the old
  absolute path and resolve through it).
- Installed: `/opt/sam3rs/bin/seat` (copy of
  `repo/target/release/examples/seat`), sha256
  `aed8c69376d2cb43334259c24464ee8290c050407a48167b6992f28a526d7382`.
  The full seat home (repo, broker.py, selfcheck.sh, assets, logs, proof
  evidence) lives at `/opt/sam3rs/`.
- Weights: `/opt/sam3rs/repo/models/sam3/model.safetensors` sha256
  `6d06f0a5f84e435071fe6603e61d0b4cc7b40e0d39d487cfd4d67d8cc11cc14a` —
  matches the adoption record exactly.
- Smoke: `/opt/sam3rs/bin/seat --help` prints usage (options --model
  [default models/sam3], --device, --precision) — PASS. (Seat default
  model path is relative; run from `/opt/sam3rs/repo` or pass --model,
  as the seat README specifies. Always `CUDA_DEVICE_ORDER=PCI_BUS_ID`.)

### gguf-radar — ✅ CONFIRMED PRESENT (pre-installed by the fold-in lane)
- `/opt/gguf-radar/bin/gguf-radar` (+ venv, specs/controls, VERSION.md),
  sha256 `627226d9fb9d78c526e4ba714ea98ef35f7a662ffa5569e418325dfaf05b2e6a`.
- Smoke: `--help` prints usage (`scan`, `compare-template`, `sanitize`)
  — PASS. Not reinstalled (per commission).

### model-gate — ✅ CONFIRMED PRESENT (pre-installed by the fold-in lane)
- `/opt/model-gate/bin/model_gate.py` v1.3 (gate of record), sha256
  `005439fcec7c9094608bd948ea1515c0b113480dc980b336c962cbe0385eded2`;
  specs/ carries both control families + CT2 set + battery script.
- Smoke: `--help` prints usage (path, --expected-sha256, --gguf-radar,
  --json) — PASS. Not reinstalled (per commission).

### ardor — QUEUED (chain 2)
- Repo of record: primo `~/.GH/NTRanch/ardor`, local main
  `5a9ce7999f71b4c80bf6d0c0ca823a09edc1e74d`.
- Binary set: `ardor` (inner workspace `ardor/ardor`, root package ardor)
  → `bin/`; `ardor-tui`, `ardor-cine` → `tools/`. Build:
  `cargo build --release` in `~/opt-build/ardor/ardor`. Specs:
  `server.json` (io.github.NTRanch/ardor 0.3.0) → `/opt/ardor/specs/`.
  (ardor-companion is a Gradle/Android app — not a primo binary.)

### meister — ✅ INSTALLED
- Repo of record: primo `~/.GH/Qompass/meister`, local main
  `2e377da9ebf6e0a6f7d77aa183a02018c71758d7`.
- Binary set at main: **exactly one binary, `meister`** (single-crate
  repo). `meister-console` and `meister-twine` exist only on the
  mirror's checked-out side branch (`pax/m2-renpy-vn-pipeline-20261130`),
  not on main — not installed, by the main-only rule.
- Installed: `/opt/meister/bin/meister`, sha256
  `caee292408ecf80718d273a9bb0593bfd4ce846ecc8e53072da7e583f7e4c894`;
  specs: `server.json` (ai.qompass/meister 0.7.0) → `/opt/meister/specs/`.
- Smoke: modern-era tools/list handshake from the /opt path — **4 tools**
  (meister_project_inspect, meister_project_list, meister_canon_check,
  meister_lane_check) — PASS (handshake method in §3).

### phlow — QUEUED (chain 2)
- Repo of record: primo `~/.GH/Qompass/phlow`, local main
  `fb4afcd4aaa81f01562328e10adcb927f21af0b1` (GitHub main == local main;
  the P2/P3 + proof-grants + history-stabilizer branches are NOT in this
  build, by the main-only rule).
- Binary set: `phlow` (phlow-cli `src/bin/phlow.rs`; the MCP face —
  server.json package phlow-mcp 0.1.3 — is served by this binary) →
  `bin/`; `randori`, `phlow-trainlab`, `phlow-autoresearch`,
  `phlow-gauntlet` → `tools/`. Build:
  `cargo build --release -p phlow-cli -p randori -p phlow-trainlab
  -p phlow-autoresearch -p phlow-gauntlet` in `~/opt-build/phlow`.
  Specs: `server.json`; config: root `config.toml` → `/opt/phlow/config/`.

### rose — QUEUED (chain 2, final step)
- Repo of record: primo `~/.GH/Qompass/rose`. **Contested state, recorded
  not resolved:** local main is `f59e824e22f64b89c3fda9c288c1c8c60c161c77`
  ("docs(memory): OAuth refresh-mechanism shapes design note (P4, note
  only)"); the commission brief's `d734d26a` is its parent and IS an
  ancestor of main — the tip commit is docs-only, so main's code ==
  d734d26a's code. GitHub main `221d59d7` remains diverged (merge-base
  `efef7bb0`); nothing was merged or pushed.
- Binary set: `rose` — a Go binary (ollama-fork tree; `main.go` at root),
  built `go build -o rose .` in detached worktree `~/opt-build/rose` at
  main → `/opt/rose/bin/rose`. No server.json (rose is a model server,
  not a registry MCP); no config copied (live config is `~/.rose` runtime
  state; the deployed `rose-serve` unit runs the tree binary with
  WorkingDirectory = the mirror — untouched by this install).
- Provenance of the currently deployed tree binary, for contrast:
  `go version -m` reports `vcs.revision=d734d26a…`,
  `vcs.modified=true` (built 2026-12-07 from a dirty tree). The /opt
  build, when the queue reaches it, is from a clean worktree at
  f59e824e — provenance strictly better defined.

### mesmer — ✅ INSTALLED
- Repo of record: primo `~/.GH/NTRanch/mesmer`, local main
  `e6980e1f1fe8a0946e59418aedec8ec478d71dfc`. **Contested state, recorded
  not resolved:** GitHub main `0d54c98f` is an independent line; the
  local main was built, per commission.
- Binary set: single binary `mesmer` (rmcp server; requires
  MESMER_DATA_DIR at runtime — it refuses to guess, by design).
- Installed: `/opt/mesmer/bin/mesmer`, sha256
  `0db110ad462da865afba572dd67eed5b4b2b2493781bf20c96796743582593ac`.
  No server.json in repo; no specs/config to copy.
- Smoke: modern-era tools/list handshake from the /opt path with
  MESMER_DATA_DIR set — **15 tools** (consent_profile_create, …) — PASS.
- **Refresh (2026-12-08, Owner ruling 17:55 PT):** rebuilt from the
  mirror of record at merged main `ef97f0a73e588d8c214a2f8c139ef2ea8f76fecb`
  (local main == GitHub main, merge + push read-back verified the same
  day; the "contested state" note above is superseded by that merge).
  Build ran through the primo class-lock broker (cpu/cargo, declared
  peak 12 GiB); cargo compiled `mesmer v0.2.0`. Installed binary
  superseded in place: `/opt/mesmer/bin/mesmer` sha256
  `edbe9029b2627c46cc5351af921aa35ff1b0210dd10b560f7599a54165c409d4`
  (was `0db110ad…` from `e6980e1f`). Version stamp: `Cargo.toml` at
  `e6980e1f` reads 0.1.0, at `ef97f0a` reads 0.2.0 — the merged tree is
  byte-identical to the installed tree apart from the stamp, so this
  refresh is metadata honesty: /opt mesmer is now the 0.2.0 build and
  this manifest agrees with GitHub. (The stamp itself is not visible
  over the wire: the fleet era guard answers initialize with its
  documented -32022 quirk before serverInfo is returned, on both the
  old and new builds.) Smoke of record re-run against the installed
  /opt binary: initialize at 2026-07-28 with `_meta` on every request
  (the guard requires it per-request, not just on initialize), then
  tools/list — **15 tools**, the identical set as before
  (canon_show … theme_pack_show) — PASS. The new binary was smoked
  from the build tree before the swap; the old binary was replaced
  only after that verification passed.
- **Unit repoint (2026-12-08, Owner ruling 18:43 PT):** the
  fleet-docs pass found `mesmer@.service` still ExecStarting
  `%h/.local/bin/mesmer` — the binary the harvest retired (file
  absent) — while `mesmer.socket` listened on
  `/run/user/1000/mesmer.sock`; the next activation would have
  failed to spawn. The unit
  (`~/.config/systemd/user/mesmer@.service`, backup
  `mesmer@.service.bak-20261208-opt`) now ExecStarts
  `/opt/mesmer/bin/mesmer` — the only line changed; after
  daemon-reload the socket stayed active/listening. Proof by
  real socket activation: a connection spawned a per-connection
  instance whose `/proc` exe was `/opt/mesmer/bin/mesmer`;
  initialize drew the documented -32022 era-guard answer,
  `server/discover` named 2026-07-28 (serverInfo mesmer
  0.2.0), and `tools/list` returned the 15 tools of record —
  PASS; the instance exited on disconnect, leaving the socket
  listening with no process resident. The agent card
  (`/opt/mesmer/specs/agent-card.json`, sha256 `03021a54…`;
  backup `agent-card.json.bak-20261208-prerepoint`) now names
  the /opt spawn path and was re-validated against the A2A
  schema (PASS, positive control still INVALID); the
  local-mesmer skill's defect note is struck through and
  marked cured in the same act.

### bunker — QUEUED (chain 1; first attempt FAILED, retry queued)
- Repo of record: primo `~/.GH/Qompass/bunker`, local main
  `b08bdf88dbc719d6188399fe9d405995801e6acd` (the signing tranche's
  commits are on their branch, not main — not in this build).
- Binary set: `bunkerd` + `bunkeradm` (bunker-server), `bunker`
  (bunker-client), `bunker-proxy` (bunker-proxy) → all to
  `/opt/bunker/bin/`.
- First build FAILED: cc-rs could not compile libsqlite3-sys's sqlite3.c
  through `/usr/bin/sccache cc` (exit 1, no compiler diagnostic captured
  in the tailed output). Retry queued with `RUSTC_WRAPPER=
  SCCACHE_DISABLE=1` (plain toolchain) — that is chain 1 above; its
  outcome is part of the harvest.

### ache — QUEUED (chain 2, first step)
- Repo of record: primo `~/.GH/NTRanch/ache`, local main
  `a85643212102f14c09f28f52f7240d573ce666f3` (both the `ache` and
  `ache-g5` clones carry this main; the build uses `ache`).
- Binary set: two sub-projects — `ache` (mcp/, the MCP server,
  io.github.NTRanch/ache 1.6.1) → `bin/`; `ache-gui` (gui/, the app
  binary) → `bin/`. Specs: `server.json`; config: `mcp/device-config/`
  → `/opt/ache/config/`. Builds: `cargo build --release` in
  `~/opt-build/ache/mcp` and `~/opt-build/ache/gui` (separate lockfiles).

---

## 2. Closing table

| Member | State | Binary(ies) in /opt | Source commit |
|---|---|---|---|
| mesmer | ✅ installed + smoked (refreshed 2026-12-08 to the merged build) | mesmer | ef97f0a7 |
| meister | ✅ installed + smoked | meister | 2e377da9 |
| sam3rs | ✅ migrated + smoked | seat (+ whole seat home) | seat @ 0ff21ce |
| gguf-radar | ✅ confirmed present | gguf-radar | upstream 0.1.4 (fold-in lane) |
| model-gate | ✅ confirmed present | model_gate.py | v1.3 (fold-in lane) |
| bunker | ⏳ build queued (retry) | — | b08bdf88 |
| ache | ⏳ build queued | — | a8564321 |
| fathom | ⏳ build queued | — | d2205af7 |
| lumen | ⏳ build queued | — | 3fe8613f |
| phlow | ⏳ build queued | — | fb4afcd4 |
| ardor | ⏳ build queued | — | 5a9ce799 |
| torogao | ⏳ build queued | — | b03edeb5 |
| spine-transcode (spina) | ⏳ build queued | — | hatch tree of record (md5-verified copy) |
| rose | ⏳ build queued (Go) | — | f59e824e |
| torori | ✅ installed + smoked (15th member, added by Owner ruling 2026-12-08 14:37 PT) | torori | cdafbbc2 |
| superposition | ⏳ awaiting sudo (enrolled 2026-12-29) | — | 09a2898 |

No member is "no-binary-by-design" at its main: every fleet member ships
at least one binary. Two apparent counterexamples resolved by census:
fathom-mcp-server is a library (its surface ships inside `fathom`), and
meister-console/meister-twine are side-branch-only (not on main).

No member is marked failed-with-cause as a final state: bunker's first
attempt failed (sccache/cc on sqlite3.c) and its plain-toolchain retry is
the queued chain 1; if the retry also fails, the harvest records it as
failed-with-cause with `/tmp/bunker-build.log` as evidence.

---

## 3. Smoke method + positive controls

MCP handshake method (fleet rmcp servers are modern-era only): an
`initialize` at protocolVersion `2026-07-28` **with** the `_meta` fields
`io.modelcontextprotocol/protocolVersion` and
`io.modelcontextprotocol/clientCapabilities`, then
`notifications/initialized`, then `tools/list`. (Without the `_meta`
fields the era guard answers -32602; a legacy 2025-06-18 initialize is
refused -32022. One quirk recorded verbatim: the initialize response
itself carries a -32022 "Unsupported protocol version" error whose data
shows the requested version IS the supported one — the session
nevertheless proceeds and tools/list answers. Present in both mesmer
and meister builds; a property of the fleet's rmcp era guard, not of
the /opt installs.)

Positive controls (old install vs new /opt install, same handshake):
- meister: OLD `~/.cargo/bin/meister` (Dec 1) 4 tools, sha256
  `196433403e7c03537063e3cb9bd1fff16a15d98a43110bcf5afcdb410259d22a`;
  NEW `/opt/meister/bin/meister` 4 tools, sha256
  `caee292408ecf80718d273a9bb0593bfd4ce846ecc8e53072da7e583f7e4c894`.
  Same surface, different build — the new one is the main-tip build.
- mesmer: OLD `~/.local/bin/mesmer` (Dec 7) 15 tools, sha256
  `5fbaae1e2a32e4dc4709d3c127a6d7264c0100b3a4426a00a9c246f4dafca6b7`;
  NEW `/opt/mesmer/bin/mesmer` 15 tools, sha256
  `0db110ad462da865afba572dd67eed5b4b2b2493781bf20c96796743582593ac`.

Non-MCP smokes: seat `--help` PASS; gguf-radar `--help` PASS;
model_gate.py `--help` PASS.

---

## 4. PATH state on primo (report only — NO shell config was edited)

Non-interactive SSH PATH is `/usr/local/sbin:/usr/local/bin:/usr/bin`
only; estate binaries resolve only in interactive/login shells via
`~/.cargo/bin` + `~/.local/bin`. Against that interactive PATH, at census:

| Name | Resolves to | State |
|---|---|---|
| torogao | ~/.cargo/bin/torogao (Dec 1) | STALE vs main b03edeb5 |
| lumen | ~/.cargo/bin/lumen (Dec 7) | plausibly current vs 3fe8613 |
| lumen-mcp-server | ~/.cargo/bin/lumen-mcp-server (Nov 15) | STALE + name no longer produced by main |
| ardor | ~/.cargo/bin/ardor (Dec 1) | STALE vs main 5a9ce79 |
| ache | ~/.cargo/bin/ache (Dec 2) | predates main a856432 |
| meister | ~/.cargo/bin/meister (Dec 1) | STALE vs main 2e377da9 (control in §3) |
| mesmer | ~/.local/bin/mesmer (Dec 7) | predates this install |
| phlow | ~/.local/bin/phlow (Nov 18) | STALE vs main fb4afcd |
| fathom | — | MISSING everywhere (first install is the queued chain) |
| rose | — | not on PATH; live service runs the tree binary via its unit |
| bunkerd | — | MISSING (first install is the queued chain) |
| sam3rs / seat | — | not on PATH (seat ran from its home) |

**PATH remainder (for Pax — named, not done):** wire the fourteen
`/opt/<name>/bin` dirs into primo's interactive PATH (fish config end
block + bash conf.d, per the documented primo rc discipline — config
edits on primo follow Matt's config discipline and were out of this
lane's scope), and retire or repoint the stale `~/.cargo/bin` /
`~/.local/bin` installs listed above once the /opt builds are harvested
and smoked. Until then, callers must use explicit /opt paths — the same
caveat the inventory recorded for lane shells.

---

## 5. Cleanup note

Per the task-end cleanup rule: the deliverable of this lane is this
manifest plus the installed trees. The `~/opt-build/` worktrees and
target trees on primo are **kept deliberately** — they are the harvest's
evidence and build cache (§0) — and are named here rather than silently
kept or deleted. Once the harvest is recorded, they become ordinary
cleanup candidates under the census discipline.

---

## 6. APPEND — torori, 15th member (added by Owner ruling 2026-12-08 14:37 PT)

Appended 2026-12-08 by lane L6 (extraction-readiness programme, fleet
workstream); existing sections above were not rewritten — this section
and the torori row in the §2 closing table are the only additions.

### torori — ✅ INSTALLED + SMOKED (15th member, added by Owner ruling 2026-12-08 14:37 PT)
- **/opt home:** `/opt/torori` created by the Owner's own act
  (`sudo install -d -o phaedrus -g phaedrus /opt/torori`, run
  2026-12-08 14:37 PT); verified firsthand by this lane at 14:38 PT:
  `drwxr-xr-x phaedrus phaedrus`, mode 755. Subdirs `bin/`, `config/`,
  `specs/`, `tools/` created by phaedrus without sudo.
- Repo of record: primo `~/.GH/NTRanch/torori` (org NTRanch — no
  Qompass mirror exists), local main
  `cdafbbc236c627e59486052fa2ce1ea9437db148` (2026-12-02, "build: add
  nix flake"). Verified == `origin/main` (0/0 divergence) and ==
  `git ls-remote origin refs/heads/main` at census. The mirror's
  checked-out working tree is a dirty side branch
  (`pax/torori-tui-20261116`) — not used; the build was from a clean
  detached worktree at main (`~/opt-build/torori` on primo).
- Binary set at main: **exactly one binary, `torori`** (root package
  torori 1.0.2, `src/main.rs`; no `[[bin]]`, no `src/bin/`, no
  examples). Workspace member `crates/torori-derive` is a proc-macro
  library only — no binary. Build entry points: `cargo build
  --release -p torori` (toolchain pinned by `rust-toolchain.toml`,
  nightly-2026-09-25, via the rustup shim) or the repo's Nix flake
  (`nix build`, crane) — the cargo route was used.
- Build: through the heavy broker (cpu class, cargo kind, 12 GiB
  declared; refused rc=3 twice on the held CPU lock, admitted on
  attempt 3), primo `~/opt-build/l6-logs/torori.summary`: start
  2026-12-08T14:39:57-08:00, wall 50 s, exit 0, measured MemAvailable
  delta peak ≈0.28 GiB. Build script sha256
  `f6b5c09c3956d43b9b5dad1a4766af9159cf82b6e69817d46dcfa16f5e3012b4`
  (verified identical hatch-side and primo-side before execution).
  TMPDIR seated at primo `~/opt-build/l6-tmp`.
- Installed: `/opt/torori/bin/torori`, sha256
  `95044330ae19755e6c32f98268b7c7c75b4361b4f3c07c14905457635ce5ae6e`;
  specs: `server.json` (io.github.NTRanch/torori 1.0.2) →
  `/opt/torori/specs/server.json`, plus `.well-known/agent-card.json`
  → `/opt/torori/specs/agent-card.json`; `data/` tree (catalogue,
  pairs, schemas, voices — the binary's installed `../data`
  resolution) → `/opt/torori/data/`; repo `tools/` (mcp_call.py,
  gen_*.py, qwen_driver.py, sfx-spec/) → `/opt/torori/tools/`.
  Config: none in repo (the launch config `torori.toml` is
  operator-local) — `config/` stands empty.
- Smoke: modern-era handshake from the /opt path, torori's variant
  per its `src/guard.rs` / `tools/mcp_call.py` — sessions open with
  `server/discover` (not `initialize`; any `initialize` receives the
  designed `-32022` refusal and the session continues), every frame
  carries the `_meta` protocol fields at `2026-07-28`, then
  `tools/list`. Discover answered torori 1.0.2, supportedVersions
  `["2026-07-28"]`. Default (core) profile: **5 tools**
  (torori_status, torori_catalogue_search, torori_catalogue_get,
  torori_catalogue_stats, torori_catalogue_transition). `--profile
  full`: **19 tools** (the core 5 plus library_search/fetch/manifest/
  ingest, bundle_validate/ingest/list, pair_validate/list,
  voice_list/generate/qc, sfx_render, comp_assemble) — PASS, exit 0.
  (`torori --help` is not a help CLI: it prints "ignoring unknown arg
  --help" and starts the stdio server — the handshake is the smoke.)
- PATH: `/opt/torori/bin` is the **15th** /opt bin dir in the fleet
  PATH wiring set. This lane did not wire PATH (the closing step is
  the harvest lane's/Pax's); torori must not be missed by it.

## 7. Harvest results (2026-12-08, harvest lane — append-only)

### 7.0 What happened to the two chains

- **Chain 1 (bunker) RAN AND FAILED — see §7.10.** Its flock acquired
  the legacy lock at ~13:2x PT and the build died at 484/660 (log:
  primo `/tmp/bunker-build.log`).
- **Chain 2's driver DIED after its first step.** The ache-mcp build
  completed under its flock at 13:33 (`Finished release profile in
  1m 16s`; binary present in the worktree), but no install ran, no
  ache-gui flock was ever queued, `buildRest.log` received no further
  lines after the 11:58 header, and by 13:45 no driver process
  existed on either host. The harvest therefore **re-drove the
  remaining chain-2 steps itself**, under the estate's heavy-compute
  broker (the legacy lock is retired as an admission mechanism per
  the 2026-12-08 class-lock ruling): driver scripts
  `~/opt-build/harvest-redrive.sh` (sha256 `6d87d08c…`) and
  `~/opt-build/harvest-fixup.sh` (sha256 `87513e4f…`), logs in
  `~/opt-build/logs/harvest-{redrive,fixup}.log`, per-member build
  logs at primo `/tmp/<member>-build.log`. Broker admissions were
  refused (exit 3) while MemAvailable < declared peak + 8 GiB and
  flowed once memory recovered (~14:11 PT).
- Two §1 build specs proved wrong against the actual trees and were
  corrected in the fix-up pass (causes in §7.3 and §7.6). Nothing in
  §§0–6 was altered.

### 7.1 ache — INSTALLED + VERIFIED
Builds: chain-2 ache-mcp build (rc=0) + broker ache-gui build (rc=0).
- `/opt/ache/bin/ache` sha256 `9961814d1ef78e97…` — handshake **16 tools**.
- `/opt/ache/bin/ache-gui` sha256 `62f81e957353e7cb…` — starts; fails
  on winit display init headless (expected GUI behaviour, not a load
  failure).
- specs `server.json` and `config/device-config/supplemental.json`
  in place.

### 7.2 fathom — INSTALLED + VERIFIED
Broker build rc=0 (§1's package names were correct here).
- `/opt/fathom/bin/fathom` sha256 `5aa9918ac534fed0…` — `fathom serve`
  handshake **8 tools**, correct for main `d2205af` (the gate
  fold-in's 10-tool default profile belongs to the unlanded fold-in
  branch, not to this build).
- `/opt/fathom/tools/fathom-tui` sha256 `3b1e001d8d5e073…` — errors
  on TTY open headless (expected TUI behaviour).
- specs `server.json` in place.

### 7.3 lumen — INSTALLED (provenance split) + VERIFIED AS FAR AS HOST STATE ALLOWS
- `/opt/lumen/bin/lumen` sha256 `94f55fe1ac7aaa57…` and
  `/opt/lumen/tools/lumen-factory` sha256 `c4986360db834d47…` were
  installed at 14:34 PT **by the concurrent publish-pass lane**, not
  by this harvest (the harvest's own lumen workspace build failed —
  see the correction below); specs `server.json` and
  `config/lumen-policy.toml` were installed by the harvest at 14:18
  and refreshed by that lane at 14:34.
- `/opt/lumen/tools/lumen-gl-oracle` sha256 `38643bd4a63ee344…` —
  installed by this harvest (fix-up pass).
- **Build-spec correction (recorded, not silent):** in the detached
  main worktree, `lumen-factory` and `lumen-gl-oracle` are NOT
  workspace members (cargo: ``package ID specification `lumen-factory`
  did not match any packages``), so §1's `-p lumen-mcp -p
  lumen-factory -p lumen-gl-oracle` cannot run as written. The root
  package `lumen-mcp` produces bin `lumen`. `lumen-gl-oracle` is a
  standalone crate in-tree; it built standalone (rc=0) after its path
  dependencies (`../../../ref/inox2d`, `inox2d-opengl` — vendored,
  read-only, outside the repo) were made resolvable by symlinking
  `~/opt-build/ref` to the existing seat
  `~/.work/seats/lumen-gl-oracle-20261103/ref` (read-only use; the
  seat was not modified).
- Smoke: `/opt/lumen/bin/lumen` starts and fails with
  `ProfileRootInvalid` — the atelier profile root
  `/home/phaedrus/.local/share/atelier/qompass/src` does not exist on
  this host. The pre-existing `~/.cargo/bin/lumen` produces the
  IDENTICAL error, so this is host operator state, not a build
  defect. `lumen-factory --help` prints its banner; `lumen-gl-oracle`
  runs (usage-error response to `--help`).

### 7.4 phlow — INSTALLED + VERIFIED
Broker build rc=0.
- `/opt/phlow/bin/phlow` sha256 `7a4dc105623b8007…` — handshake via
  `phlow serve` (bare `phlow` starts the REPL): **7 tools**.
- `/opt/phlow/tools/randori` `6859ce0db6f08ab2…`,
  `phlow-trainlab` `0503092281b8e233…`,
  `phlow-autoresearch` `0e47df13426de44b…` — all execute (usage
  responses).
- **Name correction (recorded):** the `phlow-gauntlet` package's
  `[[bin]]` is named `gauntlet`; installed under its produced name as
  `/opt/phlow/tools/gauntlet` sha256 `81909cf4d1e85a63…` (executes;
  usage response). §1's binary name `phlow-gauntlet` does not exist.
- specs `server.json`, `config/config.toml` in place.

### 7.5 ardor — INSTALLED + VERIFIED
Broker builds rc=0 (workspace) and rc=0 (`-p ardor-tui` fix-up;
ardor-tui is a workspace member but not a default member, so the
plain workspace build did not produce it).
- `/opt/ardor/bin/ardor` sha256 `e9725ec0544f8b23…` — handshake
  **138 tools**.
- `/opt/ardor/tools/ardor-tui` `2901afc3072e0c59…`,
  `/opt/ardor/tools/ardor-cine` `d4911ff726cf71ad…` — both execute.
- specs `server.json` in place.

### 7.6 torogao — INSTALLED + VERIFIED (one partial: actor-mcp handshake)
- **Build-spec correction (recorded):** §1's `-p torogao-cli -p
  torogao-actor-mcp -p torogao-app` names directories, not packages —
  cargo: ``package ID specification `torogao-actor-mcp` did not match
  any packages``. The workspace packages are `torogao` (bins
  `torogao`, `rig-check`) and `torogao-app`; `actor-mcp` is a
  workspace-excluded standalone crate (`crates/torogao-actor-mcp`),
  built standalone. All builds rc=0 in the fix-up pass.
- `/opt/torogao/bin/torogao` sha256 `f9045a7f839bbfa6…` — handshake
  via `torogao mcp`: **76 tools**.
- `/opt/torogao/bin/torogao-app` `d4fd12f49ac9e0c6…`,
  `/opt/torogao/tools/rig-check` `b6acb217aa7b1a49…` — both execute.
- `/opt/torogao/bin/actor-mcp` sha256 `4e551d4c1a204c08…` —
  installed, but its handshake does NOT complete: it answers
  `initialize` with the fleet era-guard `-32022` error object and
  its serve loop then aborts the session (`actor-mcp: serve:
  initialize failed`), never reaching `tools/list`. Recorded as a
  property of the `b03edeb5` build; the member's primary MCP face
  (`torogao mcp`, 76 tools) passes.
- specs `server.json` in place.

### 7.7 spine-transcode — INSTALLED + VERIFIED (superseded in place by the spina landing)
This harvest installed the 0.1.0-tree `spine-transcode` at 14:20.
The concurrent spina landing then replaced the home's contents with
the reader-completion stack build — the tree of record for this home
per the publish-pass order. Observed final state:
- `/opt/spine-transcode/bin/spina` and
  `/opt/spine-transcode/bin/spine-transcode` — identical sha256
  `bd0c47740af4c2b2…` (one stack-built binary under both names);
  `/opt/spine-transcode/tools/gate_compare.py` sha256
  `2b1bd7fe1f54abf5…`.
- Smoke from the /opt path: `spina selftest` → **SELFTEST: ALL PASS**.

### 7.7a spina — /opt HOME RENAMED spine-transcode → spina (2026-12-08 18:02 PT)
The rename queued in §2/§7.7 is COMPLETE. Two-step because of a
trailing-dot incident: the Owner's first `install -d` (17:57 PT)
created `/opt/spina.` (with a literal trailing period), not
`/opt/spina`; the first migration attempt verified this firsthand,
stopped before moving anything, and reported. The Owner's corrective
commands (18:02 PT) created `/opt/spina` (phaedrus:phaedrus) and
removed `/opt/spina.`; the re-run then proceeded.
- Contents moved entry-by-entry from `/opt/spine-transcode` to
  `/opt/spina`, each verified at destination: `bin/spina` and
  `bin/spine-transcode` (sha256 `bd0c47740af4c2b2…`, unchanged),
  `config/` (empty), `specs/README.md` (687 B),
  `tools/gate_compare.py` (2,667 B).
- `/opt/spine-transcode` remains as empty directory shells
  (`bin/`, `config/`, `specs/`, `tools/` — no files); phaedrus cannot
  rmdir entries under root-owned `/opt`, so the shells stay until an
  Owner sudo act removes them. Harmless; nothing resolves there now.
- PATH wiring updated in place (dated backups
  `config.fish.bak-20261208-spina-migration`,
  `99_path.sh.bak-20261208-spina-migration`): fish fleet block and
  bash `99_path.sh` fleet loop now list `/opt/spina/bin` / `spina`
  in place of the spine-transcode entry.
- Verification from the new home: `/opt/spina/bin/spina selftest` →
  **SELFTEST: ALL PASS**; fresh interactive fish AND bash both
  resolve `spina` → `/opt/spina/bin/spina`.

### 7.8 rose — INSTALLED + VERIFIED
Broker build rc=0 (`go build` from the clean `f59e824e` worktree).
- `/opt/rose/bin/rose` sha256 `96cc5ab1f4987cba7…` — `--help` prints
  the runner banner ("Large language model runner"). The deployed
  rose-serve unit was not touched.

### 7.9 Members landed outside this harvest (unchanged records)
sam3rs, gguf-radar, model-gate, meister, mesmer — installed and
verified in §§1–2 by the first lane and the fold-in lane. torori —
installed and smoked by its own lane in §6 (15th member, Owner
ruling 2026-12-08 14:37 PT).

### 7.10 bunker — FAILED-WITH-CAUSE (both attempts)
- Attempt 1 (sccache wrappers, from §1): cc-rs could not compile
  libsqlite3-sys's `sqlite3.c` through `/usr/bin/sccache cc`.
- Attempt 2 (chain 1, plain toolchain, `RUSTC_WRAPPER=` /
  `SCCACHE_DISABLE=1`): cargo failed at 484/660 compiling the
  `bunker` build script — ``error: environment variable
  `NIX_INCLUDE_PATH` not defined at compile time``
  (`bunker/build.rs:77` and `:80`). The crate requires the flake's
  nix dev environment at build time; a plain-toolchain build cannot
  succeed. Evidence: primo `/tmp/bunker-build.log`.
- `/opt/bunker/bin` verified EMPTY at harvest close (the §1 warning
  about lost install echoes is moot — no build ever produced
  binaries to install).
- Named cure for a follow-on lane: build inside `nix develop` (the
  route the signing tranche's gate rig used), then install the four
  binaries (`bunkerd`, `bunkeradm`, `bunker`, `bunker-proxy`). The
  `~/opt-build/bunker` worktree is KEPT as diagnostic evidence
  (see §8).
- **RESOLVED 2026-12-08 (~18:55 PT) — installed + verified.** The
  named cure was executed as the landing programme's closing step.
  The four binaries were built from the landed programme tip
  `b21a678d871f97ad5f0a66774b1185c6770df651` (branch
  `pax/bunker-candidate-signing-20261208`, pushed to
  qompassai/bunker, read-back verified) inside the ORIGINAL tree's
  `nix develop` (cargo/rustc 1.99.0, `NIX_INCLUDE_PATH` set — the
  two failure causes above do not arise in that environment),
  through the broker (cpu/cargo, declared peak 12 GiB; measured
  MemAvailable delta peak ≈2.8 GB, wall 141 s). Build shape of
  record: original-tree dev shell, cwd in a detached worktree
  pinned at the tip, `LD_LIBRARY_PATH` at the nix 2.18.5 lib dir,
  the pilot's shared warm ctarget, seat-local TMPDIR. Suite in the
  same environment: `cargo test --workspace` — **15 passed /
  0 failed, rc=0**, run WITHOUT `BUNKER_PG_TEST_URL` (the non-PG
  run; per LANE-D the PG tests then pass trivially, so this does
  not re-prove the PG arm — Lane F's 15/0 with the URL set remains
  the PG-inclusive gate of record). Installed entry-by-entry into
  `/opt/bunker/bin/` (placement layout completed: `bin/`,
  `config/`, `specs/`, `tools/`): `bunkerd` sha256
  `b703c5261070b50c…`, `bunkeradm` `96c33fa4384e8594…`, `bunker`
  `0eb81b70dca836da…`, `bunker-proxy` `fd26e29097518575…`.
  Verification from /opt in a clean environment (cwd `/tmp`, PATH =
  `/opt/bunker/bin` + system dirs only): all four answer
  `--version` (`0.1.0`, rc=0); `bunkerd --help` and `bunker --help`
  print their surfaces; `ldd` shows zero library paths into any
  lane seat (no seat dependency). ~~Bunker has no MCP surface (its
  MCP face is a separate commission), so no rmcp smoke applies.~~
  **SUPERSEDED 2026-12-08 (§16):** the MCP face was built as its
  own commission and is now installed at
  `/opt/bunker/bin/bunker-mcp`; an rmcp smoke of the installed
  binary applies and PASSes (§16).
  Wrong-tree note (investigated, reproduced, cured in-run): this
  closing step's first build attempt ran with cwd in the mirror's
  main worktree; the sibling bunker-MCP lane switched that checkout
  to `main` @ `b08bdf8` mid-flight, and the build compiled the OLD
  tree (the attempt log's `HEAD=b08bdf88…` line is the evidence).
  Those binaries were staged only inside the install seat, never
  reached /opt, and were deleted; the re-run built in a detached
  worktree pinned at `b21a678` with a hard HEAD assertion in the
  build script (log: `HEAD=b21a678d871f…`, tree clean). Seat of
  record (scripts, logs, broker summaries, staged copies): primo
  `~/.local/share/pax/opt-bunker-install-20261208/`.

## 8. PATH wiring, stale retirement, final summary (harvest lane, 2026-12-08)

### 8.1 PATH wiring (Owner ruling 2026-12-08 12:57 PT; executed by this harvest)
This supersedes §4's "no shell config edited" state. The fifteen
fleet `/opt/<name>/bin` dirs are now on PATH in both shells:

- **fish** — appended at the END of `~/.config/fish/config.fish`
  (after the PATH reset, in the same re-apply shape as the existing
  CUDA / nix-profile / .NET blocks): one guarded block prepending
  all fifteen dirs. Backup: `~/.config/fish/config.fish.bak-20261208-opt-fleet`.
- **bash** — appended to `~/.config/bash/conf.d/99_path.sh` (loads
  last in conf.d): a case-guarded prepend loop over the fifteen
  dirs. Backup: `~/.config/bash/conf.d/99_path.sh.bak-20261208-opt-fleet`.

The fifteen: ache, ardor, bunker, fathom, gguf-radar, lumen,
meister, mesmer, model-gate, phlow, rose, sam3rs, spine-transcode,
torogao, torori (torori included per §6's note).

**Verification (fresh interactive shells, both):** `command -v` for
fathom, lumen, phlow, ardor, torogao, actor-mcp, ache, meister,
mesmer, rose, spina, spine-transcode, torori, seat, gguf-radar and
model_gate.py resolves to the `/opt/...` path in fish AND bash.
PATH-resolved handshake: `fathom serve` invoked by name in an
interactive bash shell answered **8 tools**. Post-retirement
re-check (§8.2) also resolves every retired name to its /opt path.

### 8.2 Stale installs retired (each: /opt replacement verified first, per §8.1 + §§2/6/7 smokes)
Removed (sha256 of the removed file → sha256 of the /opt replacement):

| removed | removed sha256 | /opt replacement sha256 |
|---|---|---|
| `~/.cargo/bin/ache` (Dec 2) | `ad7df24ca6458eb5…` | `9961814d1ef78e97…` |
| `~/.cargo/bin/ardor` (Dec 1) | `b8329e846e3a3fd8…` | `e9725ec0544f8b23…` |
| `~/.cargo/bin/lumen` (Dec 7) | `6c09a7e7989a207c…` | `94f55fe1ac7aaa57…` |
| `~/.cargo/bin/meister` (Dec 1) | `196433403e7c0353…` | `caee292408ecf807…` |
| `~/.cargo/bin/torogao` (Dec 1) | `efd20b1e9e82e9bd…` | `f9045a7f839bbfa6…` |
| `~/.local/bin/lumen` (Dec 1) | `91acaccdcad06320…` | `94f55fe1ac7aaa57…` |
| `~/.local/bin/meister` (Dec 1) | `e9eac94b4d156a18…` | `caee292408ecf807…` |
| `~/.local/bin/mesmer` (Dec 7) | `5fbaae1e2a32e4dc…` | `0db110ad462da865…` |
| `~/.local/bin/phlow` (Nov 18) | `4a231d012944ce6f…` | `7a4dc105623b8007…` |
| `~/.local/bin/torori` (Dec 1) | `95044330ae19755e…` | `95044330ae19755e…` (identical bytes — §6 installed the same build) |

Kept-with-reason (no /opt counterpart under that name; left in place):
- `~/.cargo/bin/lumen-mcp-server` (Nov 15, sha256 `be940eed526edcab…`)
  — the name is no longer produced by lumen main; its successor is
  `/opt/lumen/bin/lumen` under a different name.
- `~/.cargo/bin/meister-twine` (Dec 1, sha256 `518683201caa07f6…`)
  — the /opt meister install carries only the `meister` binary.
- All `*.bak-*` files in both bin dirs (non-resolving backup names;
  outside this step's scope).

### 8.3 Final accounting — 15/15 members resolved
- **Installed + verified (~~13~~ 14 — corrected 2026-12-08, bunker
  installed; see the §7.10 RESOLVED addendum):** sam3rs, gguf-radar,
  model-gate, meister, mesmer (§§1–2), torori (§6), ache, fathom,
  phlow, ardor, spine-transcode/spina, rose (§7), bunker (§7.10),
  lumen (§7.3 — binaries in place;
  its serve smoke is blocked by a named host-state gap, the missing
  atelier profile root, with byte-identical behaviour from the
  pre-existing install).
- **Installed with a named partial (counted inside torogao above):**
  `actor-mcp` is installed, but its own handshake aborts after the
  era-guard error (§7.6); torogao's primary face passes at 76 tools.
- ~~**Failed-with-cause (1):** bunker (§7.10) — both build attempts
  failed; the cure route (`nix develop`) is named for a follow-on.~~
  **STRUCK 2026-12-08:** the named cure was executed as the landing
  programme's closing step; bunker is installed + verified
  (§7.10 RESOLVED addendum). Final accounting: **14 installed +
  verified of 15, 0 failed-with-cause** — the named partials
  (lumen's serve smoke, torogao's `actor-mcp` handshake) stand as
  recorded above.
- **PATH:** wired for all fifteen homes in fish + bash (§8.1);
  stale copies retired (§8.2). §4's remainder is CLOSED by this
  section.

### 8.4 Cleanup (task-end rule)
Removed from primo `~/opt-build/`: the ache, fathom, lumen, phlow,
ardor, torogao, spine-transcode, rose, meister and mesmer worktrees
and the `ref` symlink the harvest created for the gl-oracle build.
KEPT, named: `~/opt-build/bunker` (failed member's diagnostic
evidence, §7.10), `~/opt-build/logs/` and the harvest driver scripts
(`harvest-redrive.sh`, `harvest-fixup.sh` — the harvest's record).
Left untouched as other lanes' trees: `l4-*`, `l6-*`, `torori/`
(lanes L4/L6 close their own). Primo `/home` free at cleanup:
746,863,673,344 B (df moved by concurrent lanes during the harvest;
btrfs releases deleted space asynchronously, so no precise
per-deletion figure is claimed).

---

## 9. APPEND — netorare + twilight, 16th and 17th members (2026-12-08)

Commissioned by Owner ruling 2026-12-08 18:07 PT ("add netorare and
twilight MCPs to /opt"). The first attempt stopped on the missing /opt
dirs (the known blocker class); the Owner created both
(`sudo install -d -o phaedrus -g phaedrus /opt/netorare` and
`/opt/twilight`, 2026-12-08 18:09 PT — verified firsthand
phaedrus:phaedrus by this lane) and the re-run executed. Added scope
(Owner, 2026-12-08 18:12 PT): the twilight GitHub update — §9.3.
Fleet accounting with this section: **17 members**.

### 9.1 netorare — ✅ INSTALLED + SMOKED (16th member)
- /opt home: `/opt/netorare` (`bin/ config/ specs/ tools/`), Owner-created.
- **Install-source decision (re-derived in hand, per commission):**
  mirror primo `~/.GH/NTRanch/netorare`. Local main `d6ddc4f` is the
  0.2.0 dev-register stamp; branch `pax/netorare-tracks-20261203` tip
  `a234d3c` is 0.3.0 and strictly ahead of main (merge-base == main
  tip; 0 behind / 4 ahead: job engine `36e96df`, abliteration runner
  `05410ec`, 0.3.0 stamp `62541fa`, invariant fix `a234d3c`). Gates at
  the tracks tip, run by this lane: `cargo build --release` rc=0;
  `cargo test --release` **38 passed / 0 failed** → **tracks tip
  `a234d3c` chosen**; the main fallback was not needed.
- Installed: `/opt/netorare/bin/netorare`, sha256
  `1d02e3ad14e7d03db5671a65785fde32d1edf3c5b7bd79e748ca30258905a06f`
  (== the worktree build hash); `--version` → `netorare 0.3.0`.
  Specs: `server.json` + `.well-known/agent-card.json` →
  `/opt/netorare/specs/`. Config: none in repo — `config/` stands empty.
- Smoke (from the /opt path, discover-first fleet shape): `initialize`
  → designed **-32022**; `server/discover` → supportedVersions
  `["2026-07-28"]`; `tools/list` = **12 tools** (netorare_info,
  fleet_census, model_census, alignment_plan, dataset_manifest_create,
  dataset_manifest_verify, abliteration_run, finetune_run, lora_train,
  job_list, job_show, artefact_registry); `netorare_info` live — PASS.
- **Surface correction to the commission's expectation (evidence: the
  server's own `netorare_info` payload):** the NR-GATED typed-refusal
  shape was the 0.1.0/0.2.0 surface. At 0.3.0 the three run tools are
  **live gated-job runners** — `netorare_info` reports
  `"gated_tools": []`, all 12 tools in `live_tools`, and a
  `gated_state` line stating the tracks "are live: runs execute as
  gated jobs (ingest, dataset, device, adapter, gates, registry)".
  No dummy abliteration job was fired: against a live runner that is
  a real job attempt, not a smoke probe. The refusal-era expectation
  is superseded by the tracks build, not an install defect.
- Bloch: built and installed from the NTRanch mirror only; nothing
  crossed to qompassai surfaces. **No push** (per commission).

### 9.2 twilight — ✅ INSTALLED + SMOKED (17th member)
- /opt home: `/opt/twilight` (`bin/ config/ specs/ tools/`), Owner-created.
- Source: mirror primo `~/.GH/Qompass/twilight`. Installable commit
  pinned from `~/workspace/twilight-tracks-20261203/RECORD.md` plus
  branch state: **`aa4f974d49a5f2e9b0b33eb7eac86488be544060`**
  (branch `pax/twilight-tracks-20261203` tip == local main; the
  2026-12-04 landing commit). Gates re-run in hand by this lane:
  `cargo build --release` rc=0; `cargo test --release` **46 passed /
  0 failed** (44 unit + wire contract + manifest agreement), matching
  the record exactly.
- Installed: `/opt/twilight/bin/twilight`, sha256
  `a3387af28e4f4523311f20071ea37dfb97e488ab5ae0cf18ba332a82b8aa27d9`
  (== the worktree build hash); `--version` → `twilight 0.2.0`.
  Specs: `server.json` + agent card → `/opt/twilight/specs/`.
  Config: none copied — `config/` stands empty.
- Smoke (from the /opt path): twilight's session shape differs from
  netorare's in one recorded respect — a pre-discover `initialize`
  is refused **-32022 and closes the session** (netorare's session
  continues). The smoke therefore ran the refusal on a sacrificial
  session (`initialize` → -32022; its data names the requested
  2026-07-28 as supported — the fleet era-guard quirk of §3) and the
  working session discover-first: `server/discover` →
  `["2026-07-28"]`; `tools/list` = **12 tools** (twilight_info,
  engine_detect, engine_health, model_census, track_plan,
  dataset_manifest_create, finetune_run, abliteration_run, job_status,
  job_list, artefact_list, artefact_verify); `twilight_info` live
  — PASS.

### 9.3 Twilight GitHub update (added scope, Owner 2026-12-08 18:12 PT)
- Verified firsthand by `ls-remote` at 18:13 PT and again at install
  close: on `git@github.com:qompassai/twilight.git`,
  `refs/heads/main` == `refs/heads/pax/twilight-tracks-20261203` ==
  `aa4f974d49a5f2e9b0b33eb7eac86488be544060`. The branch push and the
  main fast-forward this scope asked for were already executed by
  the 2026-12-04 landing (its RECORD carries the push and read-back),
  and the remote has not moved since. **No push was made by this
  lane — none was needed**; the FF condition (remote main an ancestor
  of the tip) holds identically, remote main being the tip itself.
  Final GitHub state: branch `aa4f974…`, main `aa4f974…`.

### 9.4 PATH wiring, shadows, build + smoke mechanics
- **PATH:** fish fleet block (`~/.config/fish/config.fish`) and the
  bash `~/.config/bash/conf.d/99_path.sh` loop extended with
  `netorare` + `twilight`, comments updated fifteen → seventeen;
  dated backups `config.fish.bak-20261208-netorare-twilight` and
  `99_path.sh.bak-20261208-netorare-twilight`. Verified: fresh
  interactive fish AND bash both resolve `netorare` →
  `/opt/netorare/bin/netorare` and `twilight` → `/opt/twilight/bin/twilight`.
- **Stale shadows:** none — no `netorare` or `twilight` existed in
  `~/.cargo/bin` or `~/.local/bin` at census, so nothing was retired.
  (The 0.2.0-era twilight binary seated at
  `~/.local/share/pax/twilight-tracks-20261203/` is a lane-seat
  artefact of record, outside the shadow dirs; left untouched.)
- **Builds:** one broker admission served both members (cpu class,
  cargo kind, 12 GiB declared): admitted 2026-12-08T18:26:16-08:00
  after ~15 min of rc=3 refusals behind another lane's cpu-class
  job; wall 61 s (sccache-warm), MemAvailable delta peak ≈0.86 GiB,
  exit 0. Detached worktrees `~/opt-build/{netorare,twilight}`;
  drivers `~/opt-build/fleet-build.sh` + `fleet-build-both.sh`
  (stdin-transferred, sha256-verified on primo before execution);
  logs `~/opt-build/logs/both.{log,summary}`. Worktrees removed at
  lane close (task-end cleanup); logs and drivers kept as the record.
- **Smoke driver** `~/opt-build/fleet_smoke.py` (kept with the logs):
  two driver defects found and fixed in-lane, recorded for the next
  lane — (1) v1's buffered text `read()` blocks past its own select
  timeout (fixed: raw `os.read` on the fd); (2) `_meta` must ride
  **inside `params`** (fleet reference client: torori's
  `tools/mcp_call.py`; the guard's own tests agree) — a top-level
  `_meta` is forwarded but the handler answers empty results.

## 10. APPEND — six commissioned additions (2026-12-08 18:35 PT ruling): ALL AWAITING OWNER SUDO — RESOLVED 2026-12-08 evening, see §11

Commissioned by Owner ruling 2026-12-08 18:35 PT ("add buccaneer,
broadside, tackle, seahawk, phaedrus and lupin to /opt"). Executed
2026-12-08 by Pax subagent lane. **Outcome: zero installed — all six
/opt homes are MISSING.** Verified firsthand on primo at 18:35 PT
(and re-verified at 18:35:54 PT after the source census): none of
`/opt/buccaneer`, `/opt/broadside`, `/opt/tackle`, `/opt/seahawk`,
`/opt/phaedrus`, `/opt/lupin` exists. /opt is root-owned; phaedrus
cannot mint the entries (the placement rule's documented mechanical
blocker — the same class as netorare/twilight earlier today). No
workarounds were attempted; no builds were started (an uninstalled
build has no durable home and the broker queue is not spent on
artefacts with nowhere to land). Per-member sources of record were
pinned firsthand from the primo mirrors so the resumption is
mechanical once the dirs exist.

**Owner act that unblocks all six, one line:**
`sudo install -d -o phaedrus -g phaedrus /opt/buccaneer /opt/broadside /opt/tackle /opt/seahawk /opt/phaedrus /opt/lupin`

Fleet accounting is unchanged by this section: **17 members** (§9).
These six become members 18–23 when their installs land and smoke.

### 10.1 buccaneer — ⏳ AWAITING SUDO + ⛔ NO BINARY AT MAIN (Owner decision owed)
- Repo of record: primo `~/.GH/Qompass/buccaneer`. Local main
  `96275bd` (2026-12-02, "build(nix): add flake"). The mirror's
  checkout sits on side branch `pax/hackerone-connector-20261128`
  @ `1107e8e` — not an install source under the main-only rule.
- Identity (pinned): the estate's red-team / bug-bounty MCP —
  clean-room Rust rebuild of Strix; MCP server+client,
  deterministic scope gate, Nix sandbox, rose backend, no
  telemetry (SPEC `~/workspace/buccaneer-20261018/SPEC.md`;
  crates.io buccaneer 0.1.0; BUNKER-1 pack work of 2026-12-08
  rides this repo).
- **Blocker beyond the sudo:** main's tree is a name-reservation /
  library-only shape — root package `buccaneer` 0.1.0 whose own
  description reads "Name reservation; implementation in
  development", `src/` contains only `lib.rs`, no `[[bin]]`, no
  `crates/`, no `server.json` at main (all verified firsthand
  against `main`, not the checkout). The implementation lives on
  the hackerone-connector side branch. The resumption therefore
  needs an Owner decision: install from
  `pax/hackerone-connector-20261128` @ `1107e8e` (gates to be
  re-derived in hand at install time), or land that branch to
  main first and install from main. Not guessed here.

### 10.2 broadside — ⏳ AWAITING SUDO (source pinned, ready)
- Repo of record: primo `~/.GH/Qompass/broadside`, on main
  `05234e0` (2026-11-21, agent-card commit), checkout == main.
  One pre-existing untracked file in the mirror
  (`server.json.bak-20261117-registry`) — not this lane's; left
  untouched.
- Identity (pinned): deterministic build, verify, and deploy MCP
  for qompass.ai (signed JWKS, receipts, honeypot) —
  `server.json` ai.qompass/broadside **1.0.0**; package
  `broadside-mcp` 1.0.0, binary **`broadside-mcp`** → `bin/`.
  Specs: `server.json` → `specs/` at install.

### 10.3 tackle — ⏳ AWAITING SUDO (source pinned, ready)
- Repo of record: primo `~/.GH/Qompass/tackle`, on main
  `3898629` (2026-11-27, "release: tackle-mcp 0.4.1"), checkout
  == main.
- Identity (pinned): the live game-editor broker MCP (Unity
  first; editor bridge `ws://127.0.0.1:9770/editor`, U1 read +
  U2 write cores) — `server.json` ai.qompass/tackle **0.4.1**;
  package `tackle-mcp` 0.4.1, binary **`tackle`** → `bin/`.
  (The local-tackle skill's "main 8906267f, 0.3.2, verified
  2026-12-02" is superseded by the tree, per that skill's own
  trust-the-tree instruction.)

### 10.4 seahawk — ⏳ AWAITING SUDO (source pinned: main 1.2.0; checkout is a side branch)
- Repo of record: primo `~/.GH/Qompass/seahawk`. Install source
  is local main `66f9046` (2026-11-25, "release 1.2.0:
  generalization landing") — the line of record (259/0 at
  landing, per local-seahawk). The mirror's checkout sits on
  side branch `pax/crates-mcp-names-20261117` @ `4c776b6c` with
  a dirty `server.json` (reads 1.3.1) — NOT the install source;
  the resumption builds from a clean detached worktree at main,
  as with torori.
- Identity (pinned): the authenticated MCP broker (UE 5.8 MCP
  behind token auth + class curation, execute default-deny,
  S4 computer-use + TargetAdapter packs) — `server.json`
  ai.qompass/seahawk; binary **`seahawk`** → `bin/`. Runtime
  needs its config TOML (the deployed config of record,
  sha256 `e456abcf…` per D-514) → `config/` at install.
- Shadow on record: the D-514 deployment `~/.local/bin/seahawk`
  (binary sha256 `be7590a8…`, registered in diver's
  declared_servers.lua) — retirement/repointing at install time
  only after the /opt build smokes, and the diver registry
  entry's repoint is a named consequence for the resumption to
  surface, not silently perform.

### 10.5 phaedrus — ⏳ AWAITING SUDO (source pinned, ready)
- Repo of record: primo `~/.GH/Qompass/phaedrus`, on main
  `3fb4088` (2026-12-02, nix flake commit), checkout == main.
- Identity (pinned): the research-feed half of the lupin ×
  phaedrus revenue pipeline (finding_list, finding_get,
  research_submit, watchlist_list, capability_context,
  revenue_candidate_draft, feed_summary) — `server.json`
  ai.qompass/phaedrus **0.4.0**; package `phaedrus` 0.4.0,
  binary **`phaedrus`** (package-name bin) → `bin/`. (The
  local-lupin-phaedrus skill's "main 1ae11d3b, version 1.0.0"
  is drift against the tree; the tree governs.)

### 10.6 lupin — ⏳ AWAITING SUDO (source pinned, ready)
- Repo of record: primo `~/.GH/Qompass/lupin`, on main
  `5f05bc9` (2026-12-02, nix flake commit), checkout == main.
- Identity (pinned): the revenue-ledger half of the pipeline
  (opportunity_list, opportunity_get, opportunity_submit,
  capability_list, capability_match, pipeline_summary;
  lane-scoped) — `server.json` ai.qompass/lupin **0.1.1**;
  package `lupin-mcp` 0.1.1, binary **`lupin`** → `bin/`.

### 10.7 Resumption shape (for the lane that picks this up)
Once the Owner's `install -d` lands: per member, build from the
pinned main above in a detached worktree via the class-lock
broker (cargo class, 12 GiB declared), suite green in hand,
install to `/opt/<name>/bin` with specs/config per §§10.2–10.6,
fleet smoke from the /opt path (initialize at 2026-07-28 with
`_meta` INSIDE params — §9.4's lesson; discover-first where the
server's session shape requires it, sacrificial session for any
-32022 probe — seahawk's auth chain additionally expects its
token discipline, so its smoke follows the D-514 registered-path
shape), PATH wiring for the six new bin dirs (fish end block +
bash 99_path.sh, dated backups, fleet-count comments 17 → 23),
shadow retirement after sha-pair verification, and this section
updated with per-member sha256 + smoke results. Buccaneer
additionally waits on the §10.1 source decision. No push at any
point.

## 11. APPEND — boudoir (2026-12-08, Owner ruling 18:16 PT "then add both"): INSTALLED + SMOKED (18th member)

### 11.1 boudoir — ✅ INSTALLED + SMOKED
The NTRanch NSFW template-registry MCP (wannier's twin; Bloch:
NTRanch-side member on primo, nothing crosses to qompassai
surfaces). `/opt/boudoir` was minted by the Owner 2026-12-08
18:18 PT and verified phaedrus-owned before any work.

- **Source:** primo mirror `~/.GH/NTRanch/boudoir`, worktree
  `~/.GH/NTRanch/boudoir-flake-wt`, branch
  `pax/flake-consolidation-20261208` @ `54fe760` — main `119d3a8`
  (0.17.1 reconciliation landing) + the single-flake consolidation
  commit; the newest gated state (branch pushed 2026-12-08). The
  mirror's checked-out `pax/harness-templates-20261207` line is an
  older divergent 0.15.0 branch and was NOT used.
- **Build:** class-lock broker (cpu class, cargo kind, 12 GiB
  declared) — `cargo build --release` + `cargo test --release`,
  broker rc=0. Suite green: **115 passed / 0 failed** across all
  test targets (lib 91, gates 11, garment_crate 7, enrol_cli 3,
  bins 2 + 1). Admission waited ~35 min behind concurrent fleet
  lanes (netorare/twilight builds, then the GeoFunc corpus smoke
  sampler) — broker discipline held; no bypass.
- **Installed:**
  - `/opt/boudoir/bin/boudoir` sha256
    `8469989496d7879f3793ac86dda52700f1d15cdb5ce51c5bc80cd380af9d1664`
  - `/opt/boudoir/tools/boudoir-enrol` sha256
    `c1f68ef23fd8c8bebd33de0e3ea7b1bd9b8b81c013e9c2726f79294e49c19691`
  - `/opt/boudoir/tools/boudoir-repair-freeze` sha256
    `1bf80eea2e4cf28414d6736b79967ee1d346b42ead588eae12b6700e6db18c71`
  - `/opt/boudoir/specs/server.json` (the registry contract) and
    `/opt/boudoir/specs/catalogue/` — the catalogue of record
    (279 entries; `catalogue.json` sha256
    `1b1b0f8c1b54a22f7c361ad3b17709d20bf1748f1d01b020fcabfa1569b516e2`,
    byte-identical to source). `/opt/boudoir/config/` stands empty:
    the server has no config file; its configuration surface is
    `--home` / `$BOUDOIR_HOME` and `--catalogue` /
    `$BOUDOIR_CATALOGUE`.
- **Catalogue loading contract (of record):** the server loads its
  catalogue from disk — `--catalogue <dir>`, else
  `$BOUDOIR_CATALOGUE`, else `./catalogue` beside the CWD, else
  `<home>/catalogue` (home = `$BOUDOIR_HOME` or
  `$HOME/.local/share/boudoir`). The installed catalogue lives at
  `/opt/boudoir/specs/catalogue`; so a bare `boudoir` invocation
  finds it through the server's own default home,
  `~/.local/share/boudoir/catalogue` is a symlink to
  `/opt/boudoir/specs/catalogue` (created by this install; no
  pre-existing home catalogue existed). Enrolments therefore write
  the single /opt copy. Verified: a bare invocation from a neutral
  CWD answers `server/discover` against the installed catalogue.
- **Smoke (fleet smoke of record, from /opt): ALL PASS** —
  `server/discover` with `_meta` protocol fields →
  `supportedVersions == [2026-07-28]`; `tools/list` = the 10
  declared tools; `catalogue_list` count == 279; `catalogue_get`
  `A-01` freeze-verified OK; `template_resolve` on `A-01`
  (family `interaction`) → typed refusal
  `BDR-RESOLVE-UNSUPPORTED` as coded; legacy `initialize`
  (2025-03-26) → era-guard `-32022`.
  **Surface correction to the commissioning record:** the
  2026-12-01 record named five tools (catalogue_list,
  catalogue_get, template_validate, template_resolve,
  template_enrol); the tree at 0.17.1 declares and serves **ten**
  — those five plus cookbook_list, cookbook_get, skill_list,
  skill_get, link_catalog.
- **PATH:** `/opt/boudoir/bin` added to the fish fleet block (END
  of `~/.config/fish/config.fish`) and the bash
  `~/.config/bash/conf.d/99_path.sh` loop; fleet-count comments
  updated seventeen → eighteen in both. Dated backups:
  `config.fish.bak-20261208-boudoir`,
  `99_path.sh.bak-20261208-boudoir`. Fresh interactive fish AND
  bash both resolve `boudoir` → `/opt/boudoir/bin/boudoir`.
- **Shadows:** none — `boudoir`, `boudoir-enrol` and
  `boudoir-repair-freeze` were verified absent from
  `~/.cargo/bin` and `~/.local/bin` before install; nothing to
  retire.
- **Fleet count: 18 members** (the §10 six remain awaiting their
  Owner sudo acts and are not counted). No push was made.

---

## 12. APPEND — tessitura + bacchetta installed; sinfonia stopped on a directory-name mismatch (2026-12-08)

Commissioned by Owner ruling 2026-12-08 18:33 PT ("also add
tessitura and bacceta and synfonia to /opt"), with two spelling
resolutions of record: "bacceta" = **bacchetta** (the device
provisioning MCP, skill `local-bacchetta`), and — Owner correction
2026-12-08 18:36 PT — "synfonia" = **sinfonia** (repo
qompassai/sinfonia; the Owner gave the repo URL directly). Fleet
accounting with this section: **20 members** (§10's six still
awaiting their Owner sudo acts, not counted).

### 12.1 bacchetta — ✅ INSTALLED + SMOKED (19th member)

- /opt home: `/opt/bacchetta` (`bin/ specs/`), Owner-created
  2026-12-08 ~18:36 PT (`sudo install -d -o phaedrus -g phaedrus
  /opt/bacchetta`), verified firsthand phaedrus:phaedrus.
- Source of record: mirror primo `~/.GH/Qompass/bacchetta`, branch
  `pax/bacchetta-t2-20261203` tip
  `0f42126bb1593547759598bf0604a8b04de9bce9` ("fleet T2: Linux
  backends (apt, pacman) + rustls mTLS fleet endpoint"). Fresh clone
  in `~/opt-build/bacchetta`, HEAD hash-asserted against the mirror
  before building (the skill's pristine-clone discipline).
- Gates in hand: `cargo test --workspace` **125 passed / 0 failed**
  (counted mechanically across the workspace's suites: 94+11+7+5+5
  +1+1+1; this supersedes the 92/92 figure banked in memory, which
  predates the 0.2.0 build-out and T2). `cargo build --release -p
  bacchetta` rc=0.
- Installed: `/opt/bacchetta/bin/bacchetta`, sha256
  `2fc630ade189d249ab47c69552f573077b6d2860b4633f6cc59f30d4c7532ef7`
  (== the worktree build hash); version **0.2.0** (serverInfo in the
  discover response — the binary has no `--version` flag: it prints
  `bacchetta: ignoring unknown arg --version` and serves stdio).
  Specs: `server.json` + `.well-known/agent-card.json` →
  `/opt/bacchetta/specs/`. Config: none — the server is env-driven
  (`BACCHETTA_*`), so no `config/` was created.
- Smoke (from the /opt path, discover-first fleet shape, driver
  `~/opt-build/tbs-smoke.py`): `initialize` → designed **-32022**
  ("bacchetta speaks MCP 2026-07-28 only; open with
  server/discover"); `server/discover` → supportedVersions
  `["2026-07-28"]`, serverInfo `bacchetta 0.2.0`; `tools/list` =
  **12 tools** (bacchetta_device_list, bacchetta_device_get,
  bacchetta_device_register, bacchetta_device_diagnostics,
  bacchetta_package_list, bacchetta_package_install,
  bacchetta_package_update, bacchetta_device_reboot,
  bacchetta_mdm_enrollment_profile, bacchetta_mdm_queue,
  bacchetta_mdm_send_push, bacchetta_gate_check) — the twelve of
  record. Live read call: `bacchetta_gate_check`
  `{action: "package_install"}` → a typed decide() verdict
  `{"decision":"deny","code":"device_required","reason":
  "package_install requires a target device"}` (isError false) —
  the gate evaluating and denying per its design. (The smoke
  script's first gate_check probe called with empty arguments and
  was refused `invalid_argument` — "gate_check requires an `action`
  string" — an argument-shape artefact of the probe, corrected and
  re-run as recorded here; not a server defect.)

### 12.2 tessitura — ✅ INSTALLED + VERIFIED (20th member)

- /opt home: `/opt/tessitura` (`bin/ specs/`), Owner-created with
  the same act, verified firsthand phaedrus:phaedrus.
- Source of record: mirror primo `~/.GH/Qompass/tessitura`, branch
  `pax/harvest-rpgmaker-generator-presets-20261205` tip
  `2cad430b826f40bf6630627adfaa262e0325f2c7`. Fresh clone in
  `~/opt-build/tessitura`, HEAD hash-asserted before building.
- Gates in hand: `cargo test --workspace` **89 passed / 0 failed**;
  `cargo build --release -p tessitura` rc=0.
- Installed: `/opt/tessitura/bin/tessitura`, sha256
  `c4e19981266f989854d6d774b4f1836c61c67d300295c460901c6c2a9513552e`
  (== build hash), and `/opt/tessitura/bin/bab-measure`, sha256
  `c823d7f9d8721d320e243c941c423a4ae471063a81ca0d107780634734978fdb`
  (the package's second bin target). Specs: the repo's `schemas/`
  tree → `/opt/tessitura/specs/`. Config: none in repo.
- Verification (non-MCP member — this tree carries no rmcp face;
  the T2 MCP face of record is not in this tree, the CLI is the
  surface): `/opt/tessitura/bin/tessitura --version` →
  `tessitura 0.1.0`; `--help` → usage naming the subcommand surface
  (validate, validate-bab, validate-bab-head, bab-dump, bab-build,
  bab-spec, bab-landmarks, bab-seat, oracle-verify, version);
  `bab-measure --help` → usage (definition, measure, validate,
  check).

### 12.3 sinfonia — ⛔ STOPPED (directory-name mismatch; nothing installed)

- Identity as corrected by the Owner (18:36 PT): **sinfonia**,
  repo qompassai/sinfonia, mirror primo `~/.GH/Qompass/sinfonia`
  HEAD `ea7d473217df569b55671101a07ad804f3b2378d` ("build(nix):
  add flake — pinned devShell + shell check", 2026-12-02).
- The mismatch: the sudo one-liner the Owner was given used the
  misspelled name, so `/opt/synfonia` exists (empty,
  phaedrus:phaedrus) and **`/opt/sinfonia` does not**. Per the
  Owner's correction this member is recorded as **awaiting the
  corrected directory** — `sudo install -d -o phaedrus -g phaedrus
  /opt/sinfonia` — and nothing was installed into the misspelled
  `/opt/synfonia` (it stands empty; removing it is likewise an
  Owner sudo act, /opt being root-owned).
- Finding for the resumption, established firsthand: sinfonia's
  tree is a **library contract crate** — `src/lib.rs` + modules
  (admission, codec, device, error, session), no `[[bin]]`, no
  `src/main.rs`, no `server.json` — "the contract core, and the
  whole of the 0.1.0 release" per its README. As the tree stands
  there is no binary to place in `/opt/sinfonia/bin/`; the install
  shape for this member (specs/tools-only home, or no /opt home
  until a binary face exists) needs an Owner ruling when the
  corrected directory lands.

### 12.4 PATH wiring, shadows, build mechanics (this section)

- **PATH:** fish fleet block and the bash `99_path.sh` loop extended
  with `bacchetta` + `tessitura` (comment counts 18 → 20; the
  boudoir lane's §11 wiring landed first and this lane's asserted
  anchors were re-based on its result). Dated backups
  `config.fish.bak-20261208-tbs`, `99_path.sh.bak-20261208-tbs`.
  Verified: fresh interactive fish AND bash resolve `bacchetta` →
  `/opt/bacchetta/bin/bacchetta`, `tessitura` →
  `/opt/tessitura/bin/tessitura`, `bab-measure` →
  `/opt/tessitura/bin/bab-measure`.
- **Stale shadows:** none — no `bacchetta`, `tessitura`, or
  `bab-measure` existed in `~/.cargo/bin` or `~/.local/bin` at
  census (and no `bosun` either), so nothing was retired.
- **Builds:** one broker admission served both members (cpu class,
  cargo kind, 12 GiB declared): admitted 2026-12-08T18:48:00-08:00
  on attempt 16 after ~12 min of rc=3 refusals behind other lanes'
  cpu-class jobs; wall 137 s, MemAvailable delta peak ≈1.60 GiB,
  exit 0. Drivers `~/opt-build/tbs-drive.sh` + `tbs-build.sh`
  (stdin-transferred, sha256-verified on primo before execution);
  logs `~/opt-build/logs/tbs-*` and `tbs.summary` kept; the two
  build worktrees were removed at lane close (task-end cleanup).
  **No push was made.**

## 11. APPEND — the six §10 additions INSTALLED + SMOKED (resumption, 2026-12-08 evening)

Executed 2026-12-08 by Pax subagent lane (resumption commission).
The Owner's `install -d` for the six homes had landed (verified
firsthand: all six `/opt/<name>` exist, phaedrus:phaedrus 755).
Buccaneer's source was settled by Owner ruling 2026-12-08 18:37 PT:
install **from the branch** `pax/hackerone-connector-20261128`,
gates re-derived in hand. Fleet accounting with this section:
**23 members**. No push at any point.

Build mechanics: detached worktrees at the pinned refs in
`~/opt-build/<member>`; one broker admission (cpu class, cargo
kind, 12 GiB declared) served the first five + buccaneer's root lib
after ~9 rc=3 refusals behind other lanes' cpu-class jobs; a second
admission (attempt 5) served buccaneer's corrected member build.
Drivers `~/opt-build/fleet-build-six.sh` (sha256 `669d3cfb…`),
`fleet-build-buccaneer.sh` (`28fb64a1…`), retry wrappers alongside;
logs `~/opt-build/logs/six.log` + `buccaneer.log`, broker summaries
`six.summary` / `buccaneer.summary`. Smoke drivers
`fleet_smoke3.py` (generic: sacrificial initialize + discover
probes, working session in whichever shape answered, `_meta`
inside params throughout) and `fleet_smoke_seahawk.py`
(registered-path variant). All six servers are discover-first:
`initialize` draws the designed **-32022**, `server/discover`
names `2026-07-28`, `tools/list` answers in the same session.

### 11.1 broadside — ✅ INSTALLED + SMOKED (18th member)
- Source: mirror `~/.GH/Qompass/broadside`, main
  `05234e013fda11575c8a9d84311bfee58cf3d9c6` (== §10.2 pin).
  Suite in hand: **74 passed / 0 failed**.
- Installed: `/opt/broadside/bin/broadside-mcp`, sha256
  `703276034075796b21ae299803a1411aec734dd955011252a8431efc9ce4a500`
  (== build hash). Specs: `server.json` (ai.qompass/broadside
  1.0.0) + `.well-known/agent-card.json` → `specs/`.
- Smoke from /opt: **5 tools** (broadside_status,
  broadside_live_check, broadside_build, broadside_verify,
  broadside_deploy) — PASS.
- Shadow retired: `~/.cargo/bin/broadside-mcp` sha256
  `ad1913d34ee7dfd5…` → /opt replacement `70327603…` (pair
  recorded; removal after the /opt smoke passed).

### 11.2 tackle — ✅ INSTALLED + SMOKED (19th member)
- Source: mirror `~/.GH/Qompass/tackle`, main
  `389862933d9857fcebaeac2d2fadc3a963a274c5` (== §10.3 pin).
  Suite in hand: **74 passed / 0 failed**.
- Installed: `/opt/tackle/bin/tackle`, sha256
  `2909bcd6a1bbb7330033c14a34a736ee0e064248221661839cef4dcfce06303a`.
  Specs: `server.json` (ai.qompass/tackle 0.4.1) + agent card.
- Smoke from /opt: **18 tools** (tackle_batch_execute …
  tackle_undo; the U1 read + U2 write cores) — PASS.
- No stale shadow existed for this name.

### 11.3 seahawk — ✅ INSTALLED + SMOKED (20th member)
- Source: mirror `~/.GH/Qompass/seahawk`, **main**
  `66f9046862cd3fe074698d05c0a8e1c2b308c494` (release 1.2.0, ==
  §10.4 pin) built from a clean detached worktree — the mirror's
  dirty side-branch checkout (1.3.1 server.json) was not touched.
  Suite in hand: **259 passed / 0 failed** (== the 1.2.0 landing
  record).
- Installed: `/opt/seahawk/bin/seahawk`, sha256
  `acec88c7744af2e8b6509ccce87c6fa501aa95615dcf463bf6ddb755d850f623`.
  Specs: `server.json` (ai.qompass/seahawk 1.2.0) + agent card.
  Config: the deployed config of record copied to
  `/opt/seahawk/config/seahawk.toml` (mode 600, secret-bearing),
  sha256 `e5f6794c873b3d9e971500753dcb81cade1c46129862228295b40ef0c28b6375`.
  **Discrepancy named:** §10.4 recorded the config's sha as
  `e456abcf…` (per D-514); the file on disk hashes `e5f6794c…` —
  the deployed config has moved since the D-514 record. The
  current file is what was installed.
- Smoke from /opt, registered-path shape (binary + the /opt
  config copy + `--profile full`, agent token presented per call
  in `_meta["seahawk/agent_token"]`, read from the config at
  runtime, never printed): **41 tools** (seahawk_status …
  godot.run_script) — PASS. Host-state note: seahawk refuses to
  start when the config's oplog parent dir is missing; both this
  build and the deployed binary fail identically on that state.
  The lane created the operator state dirs
  `~/.local/share/seahawk/` and `~/.local/share/seahawk-quarantine/`
  (the deployed config's own paths) — after which the smoke ran.
- **Shadow pair + two named consequences (NOT silently acted
  on):** the deployed build exists twice, byte-identical:
  `~/.local/bin/seahawk` and `~/.cargo/bin/seahawk`, both sha256
  `323df9f8375fbda71b615a4b8d61c27ccebe31bc9a597e51bdcbc1ee33a88879`.
  **Second discrepancy named:** §10.4 recorded the shadow's sha
  as `be7590a8…`; the files on disk hash `323df9f8…`. Pair vs
  the /opt build: `323df9f8…` → `acec88c7…`. The shadows were
  **left in place**, for the reason §10.4 itself gives:
  consequence (1) diver's registry
  (`~/.GH/Qompass/Diver/lua/ai/mcp/declared_servers.lua` line
  151–161) launches seahawk by the **absolute path**
  `/home/phaedrus/.local/bin/seahawk` with args
  `~/.config/seahawk/seahawk.toml --profile full` — deleting the
  shadow before that entry is repointed to
  `/opt/seahawk/bin/seahawk` + `/opt/seahawk/config/seahawk.toml`
  would break the registered launch; the repoint is a diver-side
  change, recorded here as a **named follow-on**, not performed.
  Consequence (2) in interactive shells the name already
  resolves to /opt (fleet PATH prepends win — verified), so the
  retained copies are reachable only by absolute path.

### 11.4 phaedrus — ✅ INSTALLED + SMOKED (21st member)
- Source: mirror `~/.GH/Qompass/phaedrus`, main
  `3fb4088cba8dfb7087c9a51e11458978c7e6fd53` (== §10.5 pin).
  Suite in hand: **40 passed / 0 failed**.
- Installed: `/opt/phaedrus/bin/phaedrus`, sha256
  `1aa45088d9582fe1b9ea7776df19a79e9898b2a4d64fbf69dc5c665ec448aca3`.
  Specs: `server.json` (ai.qompass/phaedrus 0.4.0) + agent card.
- Smoke from /opt: **8 tools** (finding_list, finding_get,
  research_submit, query_status, watchlist_list,
  capability_context, revenue_candidate_draft, feed_summary)
  — PASS. (One more than §10.5's seven named: `query_status`
  is on the live surface.)
- Shadow retired: `~/.cargo/bin/phaedrus` sha256
  `d232ee427c0b4f34…` → /opt replacement `1aa45088…`.

### 11.5 lupin — ✅ INSTALLED + SMOKED (22nd member)
- Source: mirror `~/.GH/Qompass/lupin`, main
  `5f05bc9548d4b5ea5152b1acacdda680be28774e` (== §10.6 pin).
  Suite in hand: **28 passed / 0 failed**.
- Installed: `/opt/lupin/bin/lupin`, sha256
  `9ef078d4f3ae61c7db48a9b9e7fa447085a2c8f92acd813004e6f8c6fc9e35de`.
  Specs: `server.json` (ai.qompass/lupin 0.1.1) + agent card.
- Smoke from /opt: **6 tools** (opportunity_list,
  opportunity_get, opportunity_submit, capability_list,
  capability_match, pipeline_summary) — PASS, exactly §10.6's set.
- Shadow retired: `~/.local/bin/lupin` sha256
  `8ef9e26d98010bdc…` → /opt replacement `9ef078d4…`.

### 11.6 buccaneer — ✅ INSTALLED + SMOKED (23rd member, from the branch per Owner ruling)
- Source: mirror `~/.GH/Qompass/buccaneer`, branch
  `pax/hackerone-connector-20261128` @
  `1107e8e8ba7ccc409cedd9ab6f09f4739188a78a` (main `96275bd` is
  the name-reservation library tree — not installed from, per
  §10.1 + the 18:37 PT ruling).
- **Gate catch, recorded:** the first six-member build's plain
  `cargo build --release` at the workspace root compiled only
  the root `buccaneer` lib (the branch's binary is a workspace
  member) — a vacuous rc=0 with 0 tests for the member that
  matters. The lane re-derived the gates properly:
  `cargo build --release -p hackerone-mcp` rc=0 +
  `cargo test --release --workspace` **44 passed / 0 failed**.
- Installed: `/opt/buccaneer/bin/hackerone-mcp` (the branch's
  produced binary name, kept per the fleet's produced-name
  practice), sha256
  `b4419c1051b92b9b1b3dd7c7b6e2749dea435c8d731fcfc751f121e9fe8bc415`
  (== build hash). The branch tree carries **no server.json and
  no agent card** — `specs/` stands empty, named here rather
  than papered over; both ride the branch's own landing work.
- Smoke from /opt: **4 tools** (search_disclosed_reports,
  get_program, get_program_scope, get_report); discover names
  serverInfo `hackerone` — PASS.
- No stale shadow existed for either name (`buccaneer`,
  `hackerone-mcp`).

### 11.7 PATH wiring + final accounting
- PATH extended for the six new homes (fish end block + bash
  `99_path.sh` loop), in two steps as the members landed (five,
  then buccaneer); fleet-count comments now read twenty-three in
  both files. Dated backups:
  `config.fish.bak-20261208-six`, `99_path.sh.bak-20261208-six`,
  `config.fish.bak-20261208-six-buc`,
  `99_path.sh.bak-20261208-six-buc`. Verified in fresh
  interactive fish AND bash: `broadside-mcp`, `tackle`,
  `seahawk`, `phaedrus`, `lupin`, `hackerone-mcp` all resolve to
  their `/opt/<name>/bin` paths (post-retirement re-check
  included for the three retired names).
- **Fleet accounting: 23 members** — the original 15 (§8.3,
  bunker still failed-with-cause per §7.10, its cure still the
  named follow-on), torori counted inside the 15, netorare +
  twilight (§9), and broadside, tackle, seahawk, phaedrus,
  lupin, buccaneer (§11) installed + smoked.
- Cleanup (task-end rule): the six detached build worktrees in
  `~/opt-build/` were removed at lane close (rebuildable from
  the mirrors at the pinned refs); drivers, smoke scripts and
  logs in `~/opt-build/` + `~/opt-build/logs/` are kept as this
  section's evidence.

## 13. APPEND — theodolite, moonwalk, lua-scip, ghost (2026-12-08 evening)

Commissioned by Owner ruling 2026-12-08 18:31 PT ("add theodolite,
moonwalk, lua-scip, meister and ghost to /opt"; meister was already a
member and out of scope). The Owner minted the four /opt homes by sudo
(`sudo install -d -o phaedrus -g phaedrus /opt/theodolite
/opt/moonwalk /opt/lua-scip /opt/ghost`, verified firsthand 18:32 PT).
One build lane per member; PATH wiring, shadow retirement and this
section were done centrally by the coordinator lane. No pushes.

### 13.1 moonwalk — ✅ INSTALLED + VERIFIED

- /opt home: `/opt/moonwalk` (`bin/ config/ specs/ tools/`), Owner-created.
- Source: mirror primo `~/.GH/Qompass/moonwalk`, main @
  `adf56829f91dfae1496c997443dfb0aa42933e0d`, built from a clean
  detached worktree at `~/opt-build/moonwalk` (mirror dirt — an
  `.ai/memory` inbox file + `__pycache__` — not carried in).
- Build route (the repo's own, README §Build + make.lua, via broker
  cpu class, peak 12 GiB): `luamake lua compile/download_deps.lua`
  (fetches the frida-gum 16.0.10 devkit; mandatory — without it the
  build fails on `frida-gum.h`), then `luamake -mode release`,
  producing the `publish/` tree. Broker admission was refused 16×
  (class lock held by other lanes) before attempt 17 — never bypassed.
  Logs: primo `~/opt-build/logs/moonwalk-{build,test}.log`.
- Tests: the repo's DAP conformance harness, CI gate suite
  (`python3 test/dap/run.py --suite p0`) → 3 PASS, 6 FAIL, 0 BLOCKED,
  1 ERROR. The binary-exercising cases pass (MW-RUNTIME-001,
  MW-STDIO-003, MW-CI-002). All 6 FAILs + the ERROR are MW-CI-* cases
  asserting `.github/workflows/{build,release}.yml` exist; `git
  ls-tree` proves commit adf5682 contains no `.github/` at repo root
  at all — pre-existing repo-state failures at this commit, not build
  defects.
- Installed: `/opt/moonwalk/bin/moonwalk` (0755, 4,031,992 B), sha256
  `b1199048b1975bf366e7cde76bf6d2b384eff7d390ac3e0fc125d9f0af0a3268`
  (byte-identical to the built `publish/bin/moonwalk`). The runtime
  files the binary requires ride in the repo's publish layout (its
  bootstrap derives the root as the parent of `bin/`): `bin/main.lua`,
  `bin/launcher.so`, `/opt/moonwalk/script/**`,
  `/opt/moonwalk/runtime/**`; `package.json`, `package.nls.json`,
  `README.md`, `LICENSE` in `config/`; `specs/` and `tools/` stand
  empty. Total install 28M. One install-time cure, per the repo's own
  build intent: the built `publish/script/common/json.lua` was still
  the source-tree shim (loads `../../../3rd/json.lua/json.lua`,
  unresolvable outside a checkout); the build's own `copy_json` target
  (`compile/common/make.lua`) is supposed to overwrite it in publish
  with the vendored file, so exactly that target's output was applied
  at install — `/opt/moonwalk/script/common/json.lua` = the vendored
  `3rd/json.lua/json.lua` from adf5682 (grep-verified: no other
  publish/script file references `../..` paths).
- Verification (from the /opt path): `--help`/`--version` are not
  supported surfaces. A minimal DAP `initialize` request over stdio
  answered RC 0, empty stderr, `Content-Length: 2423`,
  `"success":true` with the full capabilities body — PASS.

### 13.2 lua-scip — ✅ INSTALLED + VERIFIED

- /opt home: `/opt/lua-scip` (`bin/ config/ specs/ tools/`), Owner-created.
- Source: the scip-lua indexer tree lives on hatch at
  `~/workspace/scip-lua`, git main @ `bcc92a9` ("luacheck defs: quote
  Lua reserved words as keys"), no remote by design (the MAX_FILES
  cap raise 817f6a1 is in this tree's history; the tree of record was
  transferred to primo `~/opt-build/lua-scip` and the commit
  re-verified there). The Rust port (`rust/`, package `scip-lua-rs`)
  is the installed artefact, under the tool's name of record.
- Build: `cargo build --release` in `rust/` via broker (cpu class,
  peak 12 GiB), clean. Suite: `cargo test --release` → **172 passed /
  0 failed / 0 ignored** across 4 test binaries (scip-lua-rs 30,
  scip-luacheck-defs 38, scip-propose 49, scip-propose-eval 55).
- Installed: `/opt/lua-scip/bin/scip-lua` (0755, 1,642,648 B), sha256
  `add8ea57ef835154171848498c4a93d31fe2436f26344a6ac5bf4e7de2bc287d`.
- Verification (from the /opt path): bare invocation prints the usage
  surface (`usage: scip-lua-rs --corpus <dir> --out-dir <dir>
  [--no-luarc]`). Indexing smoke over a throwaway corpus in /tmp:
  exit 0, `{"files":1,"stub_files":0,"classes":0,"definitions":2,
  "occurrences":4,"unresolved_total":0}`, and a valid `index.scip`
  (176 B, SCIP protobuf naming `lua/main.lua`) plus sidecars with
  matching counts — PASS. Smoke dir removed afterward.

### 13.3 ghost — ✅ INSTALLED + VERIFIED (own surface; fleet smoke n/a)

- /opt home: `/opt/ghost` (`bin/ config/ specs/ tools/`), Owner-created.
- Identity: the estate's mail control-plane daemon ("ghost-rust") —
  rmcp + A2A faces, dovecot tool set, approval flow, autonomy switch.
  Source: mirror primo `~/.GH/Qompass/ghost`, branch
  `pax/ghost-rust-20261203` @ `6ff3d25e950f4efe29fc44760d3266088e2e7eeb`,
  built from a clean worktree at `~/opt-build/ghost` (the mirror
  checkout is dirty/staged and was left untouched). Rust workspace in
  `rust/` (ghost-api, ghost-audit, ghost-guard, ghostd).
- Build: `cargo build --release` via broker (cpu class, peak 12 GiB),
  clean. Suite: `cargo test --release` → **63 passed / 0 failed /
  0 ignored** across 13 test binaries.
- Installed: `/opt/ghost/bin/ghostd` (0755), sha256
  `087b371f9760656de76e7ae06603bf719816587a234f43cc02e118ba1a129565`,
  and `/opt/ghost/bin/ghostctl` (0755), sha256
  `34280d7ae7f1801c0dfce2e4e9dc7267ffafd8973884610d18c56da8b4d74acd`
  — ghostctl is plainly the member's CLI face (the Owner's host-local
  tool; the only writer of approval artefacts and the autonomy
  switch), so it was installed alongside the daemon.
- Verification: the fleet smoke (`~/opt-build/fleet_smoke.py`) cannot
  complete against ghostd as written — it launches the binary with no
  arguments (no-arg ghostd prints a plain-text startup line; MCP
  stdio requires `--serve`), and via a `--serve` wrapper its
  initialize probe passes (the designed -32022 modern-era refusal)
  but the server then closes stdout on the smoke's follow-up
  `server/discover` on the same connection (ghost's own suite drives
  the rmcp Discover lifecycle, which is how its `daemon_mcp` tests
  pass). Verification therefore rests on ghostd's own surface from
  the /opt path, which answered fully: `--help` (usage incl.
  `[--describe] [--agent-card] [--self-test] [--serve] [--a2a] …`,
  exit 0); `--agent-card` → name `ghostd`, version `0.1.0`, skills
  mail-operations / filter-operations / host-operations; `--describe`
  → **21 tools** (ghost_audit_read … ghost_status), matching the
  "exactly 21 tools" assertion in the daemon's own MCP tests;
  `--self-test` → **SELF-TEST: PASS**, all 6 controls TRIPPED
  (approval/autonomy guard battery); `ghostctl --help` → full
  pending/approve/deny/autonomy usage, exit 0. (`--version` is not a
  ghostd surface: "unknown argument", exit 2; the version is reported
  via `--agent-card`/`--describe`.)

### 13.4 theodolite — ⛔ STOPPED (execution-risk flag; nothing installed)

- /opt home: `/opt/theodolite` exists (Owner-created, empty) — the
  member stands NOT installed.
- Source of record (verified before the flag): mirror primo
  `~/.GH/Qompass/theodolite`, branch
  `pax/theodolite-godot-resource-20261204` @
  `a44afd91f1870cc59725d3579d915b5a01ac068f` (descends from main
  13b97de); bins declared: `theodolite`, `theodolite-fake-lsp`;
  `server.json` present in repo root. The build worktree was created
  at primo `~/opt-build/theodolite` (detached at a44afd9) and stands
  as the resumption's starting state.
- The flag: the exec result carrying the worktree-add output failed
  an execution-risk check — call_id
  `call_01a258a732827037aac40b9df1865012`. The lane stopped cold per
  discipline: no build, no tests, no install, no smoke. Resumption
  requires a fresh per-instance Owner clearance naming that call_id.
  Resumption note (observed pre-flag): `~/opt-build/fleet_smoke.py`
  v2 has only `netorare`/`twilight` modes, so the theodolite smoke
  will need an adapted probe, not the stock script.
- The stale `~/.cargo/bin/theodolite` (Nov 27) was NOT retired — its
  /opt replacement does not exist yet.

### 13.5 PATH wiring, shadow retirement, accounting (this section)

- PATH: `/opt/ghost/bin`, `/opt/lua-scip/bin`, `/opt/moonwalk/bin`
  added to the fish fleet block (end of `~/.config/fish/config.fish`)
  and the bash fleet loop (`~/.config/bash/conf.d/99_path.sh`), in
  each file's established append shape. Backups:
  `config.fish.bak-20261208-fleet4`,
  `99_path.sh.bak-20261208-fleet4`. The wired list grows 26 → 29
  homes; the header counts in both files were set to twenty-nine to
  match the list as written. Fresh interactive fish AND bash both
  resolve `moonwalk`, `scip-lua`, `ghostd`, `ghostctl` to their /opt
  paths (verified firsthand after the edit).
- Stale shadow retired (only after the /opt replacement verified, per
  §8.2's rule): `~/.local/bin/scip-lua` (Oct 11 build) sha256
  `3ae76f1cf6c8f2e14c2c8e88c81462f674e6a0fe2f590a6761ae9be3f2010522`
  → /opt replacement `add8ea57…` (§13.2); post-removal resolution
  still lands on /opt and the binary answers. No moonwalk or ghost
  shadows existed in `~/.cargo/bin` or `~/.local/bin`. Theodolite's
  shadow kept (§13.4).
- Accounting for this commission: 3 of 4 members installed +
  verified (moonwalk, lua-scip, ghost); 1 stopped at a flag with its
  /opt home minted and empty (theodolite). Build worktrees and logs
  remain at primo `~/opt-build/{moonwalk,lua-scip,ghost,theodolite}`
  and `~/opt-build/logs/` as this section's evidence and the
  theodolite resumption's starting state.

## 14. APPEND — ~/.cargo/bin stale-MCP census + removal pass (2026-12-08 19:05 PT)

Commissioned by Owner ruling 2026-12-08 19:04 PT ("remove any stale
bins of any mcps in ~/.cargo"). Scope: primo `~/.cargo/bin` ONLY
(`~/.local/bin` untouched). Method: full firsthand census (243
entries), classify, remove only class (a) — exact-path deletions,
one by one, sha pair recorded per file. This supersedes §8.2's
"outside this step's scope" note for `*.bak-*` files: the Owner's
ruling names any stale MCP bins, and the backup-named copies below
are stale binaries of fleet members whose /opt installs are
installed + verified.

### 14.1 Removed (class a — stale MCP bins, /opt replacement verified)

| removed | removed sha256 | /opt replacement sha256 |
|---|---|---|
| `~/.cargo/bin/ache.bak-20261202-presync` | `e1cd1a24014f731f…` | `/opt/ache/bin/ache` `9961814d1ef78e97…` |
| `~/.cargo/bin/ache.bak-20261202-pulse` | `4694e9f3d5757492…` | `/opt/ache/bin/ache` `9961814d1ef78e97…` |
| `~/.cargo/bin/ardor.bak-20261118-pre-stage4` | `b7d8aad467f5bd82…` | `/opt/ardor/bin/ardor` `e9725ec0544f8b23…` |
| `~/.cargo/bin/ardor.bak-20261118-premerge` | `285eb99d19899e3b…` | `/opt/ardor/bin/ardor` `e9725ec0544f8b23…` |
| `~/.cargo/bin/ardor.bak-20261201-cure-chain3` | `ce7427e874cd2cfc…` | `/opt/ardor/bin/ardor` `e9725ec0544f8b23…` |
| `~/.cargo/bin/phaedrus.bak` | `4656aedea47867c5…` | `/opt/phaedrus/bin/phaedrus` `1aa45088d9582fe1…` |
| `~/.cargo/bin/torogao.bak-20261125-preschema-cure` | `0fbd27d1f88a3485…` | `/opt/torogao/bin/torogao` `f9045a7f839bbfa6…` |

7 files removed; `~/.cargo/bin` census 243 → 236 entries.

### 14.2 Kept and named (class b — MCP binaries with no verified /opt replacement, or a recorded retention)

- `~/.cargo/bin/bloch` (sha256 `7b886d05d189a7ac…`) and its five
  backups `bloch.bak-20261118-pre103`, `bloch.bak-20261118-prediet`,
  `bloch.bak-20261119-preembed`, `bloch.bak-20261119-premerge`,
  `bloch.bak-20261125-pre105` — ~~**no /opt/bloch exists** (install
  blocked on the missing Owner-minted directory); these are the
  only bloch binaries on the host~~ **CORRECTED 2026-12-11:**
  `/opt/bloch` was Owner-minted 2026-12-09 15:17 PT and bloch
  0.5.0 was installed there 2026-12-10 (card cured the same
  evening); the `~/.cargo/bin` copies remain on the host but are
  no longer the only bloch binaries, nor the install of record.
  See the bloch member section (§17 below). Kept whole.
- `~/.cargo/bin/seahawk` (sha256 `323df9f8375fbda7…`) — /opt
  replacement verified (§11.3), but §11.3's recorded decision left
  BOTH byte-identical shadow copies in place as a pair pending the
  diver `declared_servers.lua` repoint follow-on (diver launches
  the `~/.local/bin` copy by absolute path). Kept per that record;
  removal rides the repoint, not this pass.
- `~/.cargo/bin/lumen-mcp-server` (sha256 `be940eed526edcab…`) and
  `~/.cargo/bin/meister-twine` (sha256 `518683201caa07f6…`) —
  kept-with-reason per §8.2 (no /opt counterpart under those
  names). Kept.
- `theodolite` — **not present** in `~/.cargo/bin` at census time,
  despite §13.4 recording the Nov-27 stale copy as not retired.
  Nothing to remove in this pass; the in-flight theodolite
  resumption lane (spawned 19:03 PT) owns that member's state and
  its own record.
- `rust-analyzer-mcp`, `tcl-mcp-server` — MCP servers, but NOT
  fleet members and with no /opt fleet replacement. Kept, named
  here so the census is explicit that they were seen and judged
  out of scope.

### 14.3 Verified out of scope (class c — kept)

The remaining 227 entries are the Rust toolchain and dev tooling:
the rustup shims and toolchain (`cargo`, `rustc`, `rustdoc`,
`rustfmt`, `clippy-driver`, `rustup`, `rls`, the `rust-*` binutils),
~45 `cargo-*` subcommands/plugins (incl. `cargo-fleet`,
`sccache`-class build tooling), language servers (asm-lsp,
emmylua_*, the `*-ls`/`*-lsp` set, rust-analyzer, taplo, nil,
tinymist, …), and general CLI tools (bat, just, zoxide, cross,
maturin, statix, deadnix, …). Entries of unclear identity
(`fleet`, `lx`, `rig-check`, `vongola`, `buckle`, `median-text`)
were KEPT under the estate rule that an unclear role is always
kept, and are named here.

### 14.4 Post-removal verification + space

- Fresh interactive fish AND bash: `ache`, `ardor`, `phaedrus`,
  `torogao` all resolve to their `/opt/<name>/bin` paths (the
  removed names were non-resolving `*.bak-*` copies; the member
  names were already /opt-resolved per §§8.1/11.7 and re-verified
  here). `cargo --version` / `rustc --version` answer normally
  (1.100.1, system rust). All §14.2 kept files confirmed present.
- Space (btrfs, df on /home): available 721,959,641,088 B before →
  719,849,672,704 B after — a NET decrease of ~2.11 GB across the
  pass window, driven by concurrent lane activity on the host;
  the 7 removed files total ~68 MB apparent for the five sized in
  the census listing (plus phaedrus.bak + torogao.bak), far below
  the noise floor, so no freed-space figure is claimed from df.

## 15. APPEND — sinfonia grown an MCP face and INSTALLED + SMOKED (2026-12-08 evening)

Commissioned by Owner ruling 2026-12-08 18:55 PT ("Grow sinfonia a
full MCP face like spina, then install"), discharging §12.3's open
install-shape question: sinfonia's tree was a library contract crate
with no binary; the Owner ruled it grows the face. Build record:
`~/workspace/sinfonia-mcp-20261208/RECORD.md`.

### 15.1 The build (branch `pax/sinfonia-mcp-20261208`, local only, NO PUSH)

- Base: mirror `~/.GH/Qompass/sinfonia` main `ea7d473` (0.1.0).
  Lane worktree `~/.local/share/pax/sinfonia-mcp-20261208/wt`.
- `3d0f342` — sinfonia 0.2.0: a new `[[bin]]` face
  (`src/bin/sinfonia/{main,guard,server}.rs`) over the UNTOUCHED
  library (no `src/*.rs` contract file changed). rmcp pinned
  `=3.8.0` per the fleet pin (D-113), modern era only
  (2026-07-28): sessions open with `server/discover`; the era
  guard refuses a legacy `initialize` with the typed `-32022`
  error (bacchetta's guard pattern, mirrored).
- Seven tools, each one contract surface at its natural grain —
  the contract is types plus pure functions, so the face is
  introspection + validation + the decision itself, and invents
  no operations: `sinfonia_info`, `sinfonia_device_classes`,
  `sinfonia_device_validate` (Device::new),
  `sinfonia_codec_ladder`, `sinfonia_codec_negotiate`
  (codec::select), `sinfonia_session_validate`
  (SessionRequest::new), `sinfonia_admission_decide`
  (admission::admit). Validation failures return the contract's
  own typed `ContractError` in a `contract_error` shape; bad
  arguments return typed `invalid_argument`; an unknown tool
  returns `unknown tool` as an isError result (fleet Rule 6).
- Gates (broker cpu/cargo, 12 GiB declared; admission waited
  ~14 min behind concurrent lanes): full suite **50 passed /
  0 failed** — lib unit 18 (unchanged), bin unit 18 (guard 3 +
  face 15: 8 validation / 7 adversarial), integration
  `tests/admission.rs` 14 (unchanged). Release build rc=0;
  binary sha256 `e565be8751d3456818ce9986dc58528de76690139eee88add2c588c1496e7849`
  (4,225,448 B). Fleet smoke of the build tree: PASS
  (initialize → designed -32022; discover → 2026-07-28;
  tools/list = the 7 tools).
- `8de8dfb` — `server.json` + `.well-known/agent-card.json`
  committed as DERIVED artefacts (repo standard §4): generated
  from the built binary's live `tools/list` by the lane's
  `generate_cards.py`, stamped `generatedFrom` sourceCommit
  `3d0f342aad99ae4f4458c891ccf87d30a72f00ea`, date 2026-12-08.
  Card validated against the official A2A schema + fleet
  structural checks + server.json join invariants: PASS
  (schema=0 structural=0 join=0).

### 15.2 The install

- `/opt/sinfonia` stood minted by the Owner (phaedrus:phaedrus)
  by install time; the misspelled `/opt/synfonia` was never
  touched. Layout: `/opt/sinfonia/bin/sinfonia` (0755, sha256
  `e565be87…` == build hash), `specs/{server.json,agent-card.json}`
  (the derived pair from `8de8dfb`), `config/` and `tools/` empty
  (the server is stateless and env-free by design).
- Smoke from /opt (`fleet_smoke3.py`): **PASS** — same three
  steps as the build tree. Live calls over the wire against the
  installed binary: `sinfonia_admission_decide` admitted a
  1080p60 CUDA interactive request on an NVIDIA host with codec
  `hevc`; `sinfonia_session_validate` refused frameRate 0 with
  the typed `frame_rate_out_of_range` contract error.
- PATH: `/opt/sinfonia/bin` added to the fish fleet block and the
  bash `99_path.sh` loop (home counts 29 → 30 in both comments;
  dated backups `config.fish.bak-20261208-sinfonia`,
  `99_path.sh.bak-20261208-sinfonia`). Fresh interactive fish AND
  bash resolve `sinfonia` → `/opt/sinfonia/bin/sinfonia`. No stale
  shadow existed (sinfonia never had a binary before this face) —
  nothing retired.
- **Fleet accounting:** sinfonia installed + verified. On the
  section headings' own count it is the 30th member (…§12's 20th,
  the six of §11-resumption, §13's moonwalk/lua-scip/ghost);
  §11.7's stated 23 omits boudoir/bacchetta/tessitura (members
  18–20 by their section headings) from its composition — the
  discrepancy is named here, and a single recount belongs to the
  closing reconciliation rather than to this entry. /opt homes
  wired on PATH now number thirty. Theodolite's resumption
  (§13/§14) owns that member's accounting when it lands.

## 16. APPEND — bunker-mcp INSTALLED + SMOKED (2026-12-08 evening)

Commissioned as the install step named by the bunker MCP surface
build (the face itself was commissioned by Owner ruling
2026-12-08 18:00 PT; build record:
`~/workspace/bunker-mcp-20261208/RECORD.md`). Source: branch
`pax/bunker-mcp-20261208` @
`bb83388c6d7f35d7b7ed327d67c4c3a3c1355b91` in the primo mirror
(one commit on the landed tip `b21a678`). No push; origin
untouched.

### 16.1 The build

- Shape: this lane's OWN detached worktree pinned at `bb83388`
  with a hard HEAD assertion in the build script (per §7.10's
  v2 wrong-tree lesson), built inside the ORIGINAL tree's
  `nix develop` (cargo/rustc 1.99.0 — the worktree's own shell
  yields cargo 1.80.1, which cannot build the edition-2024
  tree), through the broker (cpu/cargo, declared peak 12 GiB;
  admitted on attempt 3 after two lock refusals; wall 66 s;
  MemAvailable delta peak ≈1.6 GB).
- `cargo build --release --offline -p bunker-client` — the
  package carries `bunker-mcp` as a bin target beside the CLI
  (the same reason the flake's `buildRustPackage` over
  `-p bunker-client` puts it in `$out/bin` with no packaging
  change, per the build record).
- Staged binary sha256 == installed sha256:
  `7593906589a449d742923139e84e3f4bc21d2c26e95904b6739b2b92ca5c11a2`
  (41,774,344 B, mode 0755).

### 16.2 The install + smoke

- Installed into `/opt/bunker/bin/bunker-mcp` alongside the
  four §7.10 binaries, whose shas were re-verified unchanged
  in the same pass (`bunkerd` `b703c5261070b50c…`, `bunkeradm`
  `96c33fa4384e8594…`, `bunker` `0eb81b70dca836da…`,
  `bunker-proxy` `fd26e29097518575…`). `ldd` on the installed
  binary: system libraries only, zero paths into any lane seat.
- Fleet smoke from /opt in a clean environment (cwd `/tmp`,
  PATH = `/opt/bunker/bin` + system dirs only), §3 method:
  **PASS** — initialize at 2026-07-28 with `_meta` inside
  params → the designed `-32022` quirk (requested ==
  supported); `server/discover` → `bunker-mcp` 0.1.0,
  supportedVersions [2026-07-28]; `tools/list` → exactly the
  7 tools of record, in order: cache_info, artifact_push,
  artifact_list, artifact_index, artifact_verify, artifact_pin,
  path_push. Evidence: seat `logs/fleet-smoke-opt.json`.
- Ping observation (informational, not an install defect): the
  era guard forwards `ping`, but this rmcp build's handler
  answers it `-32601`. Ping is outside the §3 smoke method and
  outside the build lane's proven live smoke (which never
  sends it); the gated round trip — both PQ arms verified
  through MCP — stands on the build record. Recorded so a
  later reader does not mistake the answer for an install
  fault.

### 16.3 PATH + accounting

- No shell config edited: `/opt/bunker/bin` was already wired
  as a directory in fish and bash (§8.1), so no new name or
  home was added and no dated backups were needed. Verified
  firsthand after install: fresh interactive fish AND bash
  resolve `bunker-mcp` → `/opt/bunker/bin/bunker-mcp`. The
  readiness row-21 name census gains `bunker-mcp` under the
  existing bunker home.
- Fleet accounting: **no new member and no new wired home** —
  bunker (already counted) gains its fifth binary and its
  MCP face. §7.10's "no MCP surface" sentence is struck
  through and superseded in place above (rule 13), pointing
  here.
- Seat of record (scripts, logs, broker summary, smoke
  evidence, staged binary, build worktree — kept as
  evidence): primo
  `~/.local/share/pax/opt-bunker-mcp-install-20261208/`.

---

## 17. APPEND — bloch enrolled in the fleet census (2026-12-11)

### bloch — ✅ INSTALLED + SMOKED

- Repo of record: primo `~/.GH/Qompass/bloch`, local main
  `11e9147` (merge of `pax/bloch-apps-20261209`: MCP Apps rollup
  board, SEP-1865). Binary set: `bloch` (the MCP server) →
  `bin/`.
- /opt home: `/opt/bloch` (`bin/ config/ specs/ tools/`),
  Owner-minted 2026-12-09 15:17 PT — after §14.2's census
  recorded no /opt/bloch (corrected in place in §14.2, rule 13).
- Installed: `/opt/bloch/bin/bloch`, sha256
  `d39fd03942fa3057…`; version 0.5.0 (installed 2026-12-10
  08:31 PT; the superseded binary is kept beside it as
  `bloch.bak-20261210-pre-fix`). Specs: `server.json`
  (ai.qompass/bloch 0.5.0) + `agent-card.json` →
  `/opt/bloch/specs/`.
- Enrollment (2026-12-11, gunsmith census re-run under 0.6.0):
  this section puts bloch on the manifest roll — it previously
  surfaced in the census only as an opt-card discovery. Its
  card named the pre-/opt binary (`~/.cargo/bin/bloch`) as its
  invocation: unspawnable as written (exec has no shell to
  expand the tilde) and stale besides. Gunsmith's invocation
  resolution (gunsmith `5d2a0de`) reached the /opt binary of
  record; the stale path surfaced as the invocation.command
  diff in card_verify, and `card_regenerate bloch` then
  rewrote the card from the live surface.
- Final state: `card_verify bloch` **AGREE** — 19/19 tools,
  every checked field matching; the regenerated card (gunsmith
  0.6.0, sourceCommit `4da4213`) names `/opt/bloch/bin/bloch`
  as its invocation, and the previous card is kept as
  `agent-card.json.bak-20261211-gunsmith`. The regenerated
  repo card + restamped server.json are staged uncommitted in
  bloch's mirror for bloch's own next landing. Census note:
  bloch's serve refuses a home-directory root (its
  private-memory guard), so gunsmith's live probes of bloch
  run from a neutral repo cwd.

## 18. APPEND — superposition enrolled in the fleet census (2026-12-29)

### superposition — ⏳ AWAITING SUDO

- Repo of record: primo `~/.GH/Qompass/superposition`, main
  `09a2898` (founding `63724e5` + the item-10 commentary leg).
- /opt home: none. `/opt/superposition` does not exist; the
  Owner act is outstanding (`sudo mkdir -p
  /opt/superposition/bin && sudo chown phaedrus
  /opt/superposition/bin`).
- Enrolment (2026-12-29; Owner ruling 2026-12-29 08:18 PT,
  go-ahead 09:51 PT): superposition had NO roster entry in
  this manifest, so `gunsmith verify superposition` failed
  with GUN-NO-SUCH-MEMBER before any card check — the mirror
  alone could not surface it (diagnosis of record: hatch
  `~/workspace/gunsmith-registry-cure-20261229/RECORD.md`).
  The artefact-registry bound named in the founding record
  does not sit on the enrolment path and was not the blocker.
- Card state: `missing`, by design. The mirror carries no
  `.well-known/agent-card.json` and no `server.json`; the
  card pair follows installation, per gunsmith's designed
  flow. The founding binary stood under bulk2 `pax-targets/`
  (removed 2026-12-28); its survival is unverified and no
  binary is claimed.
- State at enrolment: install_state `no-dir`, card `missing`
  — a designed state (the 2026-12-21 census carried 7 such
  members).
- Source commit of record: `09a2898`. The deployed
  manifest of record (`/opt/gunsmith/specs/fleet-manifest.md`,
  the copy the deployed binary reads) carries the same
  enrolment as its §28 append plus a §2 closing-table row,
  written in the same act; this copy carries the row too.
