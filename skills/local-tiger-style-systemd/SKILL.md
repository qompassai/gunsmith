---
name: local-tiger-style-systemd
description: >
  Write or review systemd units in the Owner's Tiger Style: safety-first standard for service, timer, and companion unit files with explicit contracts, bounded work, and disciplined ownership. Applies whenever units are written, regenerated, refactored, reviewed, or debugged - from user services and timers on the workstation to system services on servers. Toolchain pairing: systemd-analyze (verify + security) as the gate toolchain, systemd_ls for LSP (diagnostics, completions) in Neovim; no canonical formatter and no DAP adapter exist for unit files, and this guide says so rather than inventing one. Covers unit anatomy and dependency contracts, ExecStart honesty, restart budgets, the sandboxing checklist as measured by systemd-analyze security, resource bounds, journal logging discipline, timer correctness, and half-adversarial test splits. Trigger keywords: unit file, drop-in, daemon-reload, sandboxing, ProtectSystem, DynamicUser, OnCalendar. See references/TIGER_STYLE_SYSTEMD.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires a systemd-managed Linux host. The target's own version and man pages are the authority for directive availability: upstream current is 262, deployed versions vary widely by distribution, so verify with systemctl --version and man systemd.exec on the target before relying on a directive. Gates use systemd-analyze (verify + security). Built for Neovim with the Owner's diver config (lsp/systemd_ls); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: systemd
    lsp: systemd_ls
    formatter: none
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style systemd

## Purpose

Apply the Owner's Tiger Style standard to systemd unit files: `.service`,
`.timer`, and the companion units they pull in. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_SYSTEMD.md](references/TIGER_STYLE_SYSTEMD.md);
this file is the operational core. When the two disagree, the full guide
wins.

A unit file is a contract the service manager enforces at 3 a.m. without
you. Write it so the contract is explicit: what runs, as whom, with what
authority, inside what bounds, and what happens when it fails.

## Workflow

1. Declare the target first: system manager or user manager, the systemd
   version on that host (`systemctl --version`), and the cgroup version.
   Check every non-trivial directive against the target's own man pages
   (`man systemd.exec`, `man systemd.service`, `man systemd.timer`);
   directive availability varies by version and by manager scope.
2. Lay the unit out in section order — `[Unit]`, then the unit-type
   section (`[Service]`, `[Timer]`, …), then `[Install]` — one directive
   per line, directives alphabetized within a section where semantics
   allow, dependencies and sandbox decisions stated, not implied.
3. State the dependency contract explicitly: ordering (`After=`/`Before=`)
   and requirement (`Wants=`/`Requires=`) are separate axes; never let
   one stand in for the other. Prefer `Wants=` unless a hard failure
   dependency is the deliberate, documented choice.
4. Write `ExecStart=` honestly: an absolute path, no shell unless the
   shell is itself the documented requirement, contract checks in
   `ExecStartPre=`, and a `Type=` that matches how the program actually
   behaves (foreground for `simple`, `sd_notify` for `notify`).
5. Bound everything and sandbox by default: restart budget
   (`StartLimitBurst=`/`StartLimitIntervalSec=`), resource ceilings
   (`MemoryMax=`, `CPUQuota=`, `TasksMax=`), and the sandboxing block
   (`ProtectSystem=strict`, `ProtectHome=`, `PrivateTmp=`,
   `NoNewPrivileges=`, `CapabilityBoundingSet=`, state via
   `StateDirectory=` and friends). Every deliberate weakening carries a
   comment naming the reason.
6. Gate before shipping: `systemd-analyze verify` clean (with
   `--recursive-errors=` so warnings bite), `systemd-analyze security`
   exposure at or below the unit's agreed threshold, `systemctl
   daemon-reload` after any change, and the testing split from the guide
   (half validation, half adversarial) actually run.

## Operating Rules

- **Contracts first.** Every unit answers: what runs, as which user, with
  what capabilities, reachable network/filesystem surface, maximum work
  per activation, restart and failure behavior, who owns its state, and
  what a stop actually guarantees.
- **Dependencies:** `After=` orders, `Requires=` requires — a unit with
  only `After=` may start alone; a unit with only `Requires=` may start
  unordered. State both when both are meant. `Wants=` is the default
  requirement verb; reserve `Requires=`/`BindsTo=` for couplings that
  must fail or stop together, and say why in a comment.
- **ExecStart honesty.** No shell wrapping (`/bin/sh -c`, pipelines,
  redirection, `&&`) unless the shell behavior is the point and a
  comment says so. A shell costs parsing, an extra process, and broken
  signal delivery. Absolute paths always: the manager's `PATH` is not
  your login shell's. Use `ExecStartPre=` for cheap contract checks
  (binary present, config parses, port free) that should fail the start
  fast and loudly.
- **Restart is a decision, not a default.** `Restart=no` unless recovery
  by restart is designed. When restart is on: `RestartSec=` set,
  start-limit budget set, and the failure mode that restart cannot fix
  (bad config, missing credential) named — those must fail and stay
  failed, with `OnFailure=` wired to something a human will see.
- **Bound everything.** Memory, CPU, task count, file descriptors,
  runtime (`RuntimeMaxSec=` where a run must end), log rate, and restart
  rate all get explicit ceilings sized from the workload, not copied
  from another unit.
- **Sandbox by default, weaken on paper.** Start from the guide's
  checklist in §26 and remove only what the workload provably needs.
  Each removal is a comment in the unit naming the need; a bare
  `ProtectSystem=full` where `strict` plus `StateDirectory=` fits is a
  review finding, not a compromise.
- **Secrets never travel in `Environment=`.** Unit files are
  world-readable and `systemctl show` exposes the environment; anything
  in `Environment=` is published. Use `LoadCredential=` (or an
  `EnvironmentFile=` with mode `0600` and a documented owner) and treat
  the credential directory as the secret's boundary.
- **State belongs to the directory directives.** `StateDirectory=`,
  `CacheDirectory=`, `LogsDirectory=`, `RuntimeDirectory=`,
  `ConfigurationDirectory=` create, own, and lifetime-manage the paths
  a service needs — never hand-rolled `mkdir` in `ExecStartPre=` and
  never writes outside them under `ProtectSystem=strict`.
- **Logging goes to the journal.** `StandardOutput=`/`StandardError=`
  stay at the journal default (or an explicit, justified destination).
  No orphan log files that nothing rotates; rate limits understood
  (`LogRateLimit*` in `journald.conf`, per-unit where supported).
- **Timers are contracts too.** State the schedule in unambiguous
  `OnCalendar=` (name the timezone when it matters), decide
  `Persistent=` deliberately, set `RandomizedDelaySec=` when a fleet
  would stampede, and remember `AccuracySec=` defaults to a minute —
  a timer is not a real-time mechanism. Timers enable into
  `timers.target`; their services are ordinary services.
- **User vs system manager is a real boundary.** The user manager runs
  unprivileged; several filesystem-sandboxing directives are unavailable
  to it alone and only take effect combined with `PrivateUsers=`.
  `DynamicUser=` is a system-manager feature. Never assume a directive
  that verified on one manager means anything on the other — re-verify.
- **Drop-ins over vendor edits.** Never edit a packaged unit in
  `/usr/lib/systemd/system` (or `/lib`): override with
  `/etc/systemd/system/<unit>.d/*.conf` (or `~/.config/systemd/user/`
  for user units). Local full units live in `/etc/systemd/system`.
  Every drop-in opens with a comment: owner, date, reason.
- **Reload discipline.** Edit → `systemd-analyze verify` →
  `systemctl daemon-reload` → restart → read the journal for that unit.
  A change that was never reloaded was never made; a restart without
  reading the journal is an unverified claim.
- **Kill guarantees are cgroup guarantees.** Leave `KillMode=` at
  `control-group` (default) so a stop reaps the whole cgroup;
  `KillMode=none` and `process` leak daemonized children by design and
  need a written reason. `TimeoutStopSec=` and the final `SIGKILL`
  (`SendSIGKILL=`, default on) are part of the stop contract — size
  them for the program's real shutdown work.
- **Determinism where it counts.** Boot order is parallel unless
  `After=` says otherwise — never rely on observed start order.
  Instance units (`foo@.service`) take their parameter from `%i` and
  must validate it like any external input.

## Output Contract

A unit you produce for the Owner must: pass `systemd-analyze verify` with no
warnings under `--recursive-errors=`; state its dependency contract on
both axes; run an absolute-path `ExecStart=` with no undocumented shell;
carry an explicit restart decision with a start-limit budget; set
resource ceilings; apply the §26 sandboxing checklist with every
weakening commented; keep secrets out of `Environment=`; take its state
paths from the directory directives; log to the journal; and score at or
below its agreed `systemd-analyze security` exposure threshold — with
the testing split (validation + adversarial) run and reported.

## Review Checklist

- [ ] Target declared: manager scope, systemd version checked against
      the target's man pages, cgroup version known.
- [ ] Dependency contract explicit on both axes (`After=` for order,
      `Wants=`/`Requires=` for requirement); hard couplings justified.
- [ ] `ExecStart=` absolute, shell-free unless documented; `Type=`
      matches the program's real behavior; `ExecStartPre=` checks are
      contract checks, not setup scripts.
- [ ] Restart decision deliberate; `RestartSec=` and start-limit budget
      set whenever restart is enabled; `OnFailure=` goes somewhere seen.
- [ ] `MemoryMax=`, `CPUQuota=`, `TasksMax=` (and peers) sized from the
      workload, not copied.
- [ ] Sandboxing checklist applied; every weakening has a comment naming
      the need; `systemd-analyze security` at/under threshold.
- [ ] No secrets in `Environment=`; credentials via `LoadCredential=` or
      a `0600` `EnvironmentFile=`.
- [ ] State/cache/log/runtime paths from the directory directives;
      nothing hand-created in `ExecStartPre=`.
- [ ] Timers: timezone named where it matters, `Persistent=` decided,
      `AccuracySec=` understood, enabled into `timers.target`.
- [ ] Changes installed as drop-ins or `/etc` units, never vendor-file
      edits; daemon-reload and journal check done after the change.
