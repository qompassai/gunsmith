<!-- TIGER_STYLE_SYSTEMD.md — Independent language adaptation; no active scripts. -->
# Tiger Style for systemd

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0 · **Primary target:** systemd 262 (upstream, September
2026); deployed versions vary per host (§2) · **Line width:** 100 columns ·
**Review threshold:** a unit a reviewer cannot hold in one reading is two
units asking to be split · **Platforms:** Arch workstation (primo) and
Ubuntu edge box; portable core, versions verified on target.

A unit configures a supervisor that starts, restarts, sandboxes, and
kills real processes unwatched. Inputs, failure outcomes, maximum work,
authority, and resource owners must be visible on the page. Detail not
needed every turn is under Detail Files; section numbers match theirs.
Plain Markdown; rich formats optional, no required remote assets or
scripts. Final rule: a reviewer identifies limits, invariants,
dependencies, owners, failure behavior, and capabilities without
hidden conventions.

## 1. Contract

Independent adaptation of TigerBeetle's Tiger Style and **Tiger Style for
Python, version 1.0**; not an official TigerBeetle standard. Order:
(1) correctness, invariants, bounds, authority; (2) predictable resource
use, measured costs; (3) readability, review, test, maintenance.
Verification is evidence, not a runtime trust boundary. **MUST** = safety
requirement; **SHOULD** = default changeable with a documented reason.
systemd facts and project policy are separate; thresholds are aids —
never damage a clear unit to satisfy a metric. Record per unit:
**declaration → verification → activation → bounded run → observed
failure behavior → cleanup**, stating whether a failed start leaves
state unchanged, partially created, or needing manual recovery.

## 2. Runtime Assumptions

Declare per host: manager scope (system/per-user), version
(`systemctl --version`), distribution/cadence, cgroup version
(`stat -fc %T /sys/fs/cgroup/` → `cgroup2fs` on v2). Upstream 262
(September 2026); Debian 13: 257, Ubuntu 26.04 LTS: 259, Arch rolling.
Availability follows the *target's* version/scope, never this header.
[S6] Authority: target man pages (`systemd.exec/.service/
.resource-control/.timer/.unit`), recording "Added in version NNN" —
here: `ProtectSystem=/ProtectHome=` 214, directory directives 211,
`security --offline=/--threshold=` 250, directory quotas 258. Unknown
directives are logged and silently do nothing — the worst failure mode
for a security control; §28 makes verify warnings gate failures. cgroup
v2 required (v1 removed in 258). Sandboxing degrades silently without
kernel/container support; user-manager filesystem namespacing needs
`PrivateUsers=` — system-verified ≠ user-verified. [S1] PID 1's
`PATH`/locale/cwd are its own. Detail: CORE_CONTRACTS.

## 3. Layout

`[Unit]` contracts with the system (`Description=`, documentation,
dependencies §6/§25, conditions/assertions §4, start-limit budget §5);
the type section (`[Service]`, `[Timer]`, `[Socket]`, …) with the
workload (what runs, as whom, in what bounds/sandbox); `[Install]` with
the administrator (`WantedBy=`/`RequiredBy=`, `Alias=`; timers →
`timers.target`, services usually `multi-user.target`, user units
`default.target`). One directive per line; continuations (trailing `\`)
only for genuinely long command lines. Alphabetize within a section
where semantics allow — dependency and `Exec*` order is meaning, so keep
`ExecStartPre=`/`ExecStart=`/`ExecStartPost=` in run order. Placement:
packaged `/usr/lib/systemd/system`, local `/etc/systemd/system`,
overrides as drop-ins `<unit>.d/*.conf` (§13), user units
`~/.config/systemd/user`. Never edit a packaged unit in place. One unit,
one job (§12); template instance strings (`%i`) are validated input (§10).

## 4. Assertions and Preconditions

`Condition…=` failure = unit *skipped* quietly and successfully ("does
not apply here", genuine optionality); `Assert…=` failure = unit
*failed* ("must apply here", deployment-guaranteed credential/mount).
`systemd-analyze condition` evaluates both live. `ExecStartPre=` is
cheap, fast, read-only checks failing the start early and loudly
(`--check-config`, path type, port free) — never setup: creating
directories, migrating, or installing there hides mutation in validation.
Setup belongs in the program's startup under its sandbox, or a named
companion unit. Postconditions (`Description=`/docs, verified §28):
socket answers after start, no cgroup process survives stop, timer's
service ran or its skip is condition-explained. Detail: UNIT_MECHANICS.

## 5. Bound Everything

Each axis separately — memory does not bound a restart loop, a restart
budget does not bound one run. Memory `MemoryMax=` (cgroup OOM) /
`MemoryHigh=` (reclaim first); CPU `CPUQuota=` (`150%`=1.5 cores);
`TasksMax=`; `LimitNOFILE=` (deliberate, not max); restart rate
`StartLimitBurst=` per `StartLimitIntervalSec=` in `[Unit]`; delay
`RestartSec=` (+steps/max-delay backoff); run length `RuntimeMaxSec=`
(+randomized extra); `WatchdogSec=`+`sd_notify(WATCHDOG=1)`;
`TimeoutStartSec=/TimeoutStopSec=`; journald rate limits (drops logged);
directory quotas `StateDirectoryQuota=` peers (v258+). Derive from
measured appetite + headroom, comment derivations; long-lived is fine,
every cycle bounded. Unbounded `Restart=on-failure` retries a broken
config forever looking "active"; the budget makes it failed and paged.
State yours, not the 5-per-10 s default. Detail: CORE_CONTRACTS.

## 6. Control Flow

Ordering (`After=/Before=`: sequence only) and requirement
(`Wants=/Requires=/Requisite=/BindsTo=/PartOf=`: pull in, couple fates,
order nothing) are independent — state both; `Requires=` without
`After=` is the classic race. Weakest to strongest: `Wants=` (default,
fate independent), `Requires=` (start failure fails me, later stop does
not), `Requisite=` (refuse if not running), `BindsTo=` (stopped when it
stops), `PartOf=` (restart/stop propagates). Stronger than `Wants=`
needs a coupling comment. `Type=`: `simple` foreground, readiness
unsignaled; `exec` waits for exec success; `notify` only if `READY=1`
really comes (else hang to timeout; `WATCHDOG=1`/`STATUS=` likewise);
`notify-reload` manager-sent reload signal (`SIGHUP`/`ReloadSignal=`),
`RELOADING=1`+`MONOTONIC_USEC=` then `READY=1`, handler verified —
prefer over `ExecReload=` [S4]; `oneshot` to completion
(`RemainAfterExit=`; multiple `ExecStart=` here only, empty assignment
resets elsewhere); `forking` legacy migration target.
`DefaultDependencies=` orders after `basic.target`; opt out explicitly.
Detail: CORE_CONTRACTS.

## 7. Error Handling

Exit codes are the program's manager API (`SuccessExitStatus=`,
`RestartForce/PreventExitStatus=`); fix codes before interpreting them.
`OnFailure=` wires alert/fallback/cleanup — unobserved failure is a log
line; `OnSuccess=` hooks `oneshot`s. Stop: `SIGTERM`, `TimeoutStopSec=`
sized to real drain, `SIGKILL` to the cgroup (`SendSIGKILL=` default
yes). `KillMode=control-group` alone covers forked children; `mixed`
for self-managing programs; `process`/`none` (deprecated) need a written
reason. Start failures land in `failed` for status/journal — no
`ExecStartPost=`/`-` papering (§20). Detail: CORE_CONTRACTS.

## 8. Absence and Defaults

Unexamined defaults: `User=` root, `Restart=no`, `KillMode=control-group`
(good; know it), `PrivateTmp=`/`ProtectSystem=` off, `WorkingDirectory=`
`/` or `$HOME`, `TimeoutStopSec=` manager default (commonly 90 s), timer
`AccuracySec=` 1 minute, `Persistent=` off. Single-valued settings
replace; list-valued (paths, arguments, dependencies, `Environment=`)
*accumulate*, and an **empty value resets** — how a drop-in replaces a
vendor list. Booleans: estate spells `yes/no`, never mixed in one unit.
State safety-relevant values explicitly; the audit must see a decision,
not an absence.

## 9–17. Mechanics (detail file)

Full text in UNIT_MECHANICS. Binding rules: suffix time values (bare =
seconds, intentional `0` excepted); sizes `K/M/G/T` 1024-based, bare =
bytes, never; percentages host-relative, comment unclear bases;
`infinity` is a finding; comments carry derivations (§9). One list item
per line where drop-ins extend; specifiers `%n %N %i/%I %H %u/%h %%` over
hard-coded names; `%i` untrusted — validate, never shell-interpolate;
structured config in files, not `Environment=` (§10). No
`daemon-reload`, no change; `enable`≠`start`, `mask` forbids dependency
starts with runbook reason; manager directory paths, never hand-made;
presets can enable on install (§11). One program, one restart reason,
one state owner; split timer+service/socket/path/target by mechanism;
`Description=` teaches; shared drop-in templates, not generators (§12).
Scope: precedence `/etc`>`/run`>`/usr/lib` (user `~/.config` first),
drop-ins merge lexically, review `systemctl cat`; `Slice=` budgets a
class (§13). Runtime dirs die at stop, State/Cache/Logs/Configuration
persist, `DynamicUser=` state under `private/`; cgroup escape loses
accounting/sandbox/stop; credentials tmpfs and runtime-lived (§14).
Measure memory before limiting; High pressure + Max wall, swap/OOM
policy documented; ceilings compose host-wide (§15). Parallel boot,
`critical-chain` measured, order only what's needed; notify/socket over
polling; weights fairness, quotas containment; watchdog from measured
worst stall; sandbox cost proportionate to activation rate (§16).
Undeclared order does not exist; `AccuracySec=` defaults 1 minute;
`OnCalendar=` host-local unless `UTC`, name timezone, preview with
`analyze calendar`; `Persistent=` catch-up vs never-bunch +
`RandomizedDelaySec=` fleet spread; 262 restart jitter (§17). [S6]

## 18. Security

Least user that works (dedicated/`DynamicUser=`), never root "because
permissions" — root + network is the canonical incident. Secrets never
in `Environment=` (world-readable units, `systemctl show`,
`/proc/<pid>/environ`): `LoadCredential[Encrypted]=`, second `0600`
`EnvironmentFile=`; drop-in secrets are published. Never log secrets;
journal is `systemd-journal`-gated. Declare network: `PrivateNetwork=`,
`RestrictAddressFamilies=`, or socket activation. Stale sandboxed
binaries stay vulnerable; update/backup timers obey this guide.
Detail: CORE_CONTRACTS.

## 19. Filesystem Safety

`ProtectSystem=strict` (whole hierarchy read-only except API filesystems;
`true`/`full` weaker) is the long-running-service default (v214+);
directory directives punch their holes, other writes need named
`ReadWritePaths=`. `ProtectHome=yes` by default, unless a user-data service.
`ReadWritePaths=`/`ReadOnlyPaths=`/`InaccessiblePaths=` are the scalpel
set (`-` tolerates missing); each writable path is a damage surface.
`PrivateTmp=` silently breaks cross-unit `/tmp` exchange — name couplings
first. `TemporaryFileSystem=`, `UMask=` (`0022`; `0077` for private
state), `RootDirectory=`/`RootImage=` (deliberate commitment, not
garnish), and symlink caution (writable dir + planted symlinks = writable
target; prefer manager dirs): full text in SANDBOX_AND_FILESYSTEM. [S1]

## 20. Processes and Shells

`Exec*` is direct, **no shell**: no glob/pipe/redirect/`&&`/substitution;
`$VAR` from unit environment, manager FDs by number. Shell features =
reviewed absolute-pathed script, not inline `-c`. Absolute paths always
(`foo` is a search in a foreign `PATH`). Wrappers cost untracked process,
injection parser, `Type=` lie; if required, comment and `exec`.
Prefixes: `-` optional only, `+` full-privilege alarm, `!`/`!!` partial
sandbox, `@` argv[0], `:` no expansion. Pre/post/stop share the sandbox.
`ExecReload=` only for real contracts (`kill -HUP $MAINPID`);
`notify-reload` preferred. Detail: CORE_CONTRACTS.

## 21–25. Concurrency, Naming, Formatting, Comments, Dependencies

Detail: UNIT_MECHANICS. One unit, one activation (no queued copy);
sibling overlap needs the program's named lock. Slices bound classes;
262 `ActivatingConcurrencyMax=` caps activations [S6]; socket backlog +
on-demand start, `Accept=` only if stateless. Kebab names matching the
job; shared stems or `Unit=`+reason; drop-ins `NN-purpose.conf`;
host role not hostname. No formatter/DAP exists — invent neither; blank
line between sections only, full-line comments, diver `systemd_ls`
assists, no rewrap churn. Comments explain why, canonically weakenings;
drop-in ownership headers; stale comments are defects; `Documentation=`
for the 3 a.m. status reader. `network.target` ≠ online
(`network-online.target` + enabled enabler, or bind and queue); external
version/kernel/quota floors recorded, `verify` on target is the check;
never install from `ExecStartPre=`.

## 26. The Sandbox Checklist

Full block first; remove only the provably impossible, record each
removal (§24). `systemd-analyze security` is gate not goal — weighted
heuristic, comparable, not proof; `--offline=yes --threshold=<n>` exits
non-zero above threshold (v250+) [S3]. The table (identity,
`NoNewPrivileges=`, capabilities, private devices/network, protect
system/home/tmp/kernel/clock/hostname/cgroups/proc, `LockPersonality=`,
`MemoryDenyWriteExecute=` — highest breakage, blocks JITs, pilot per
service — realtime/SUID/IPC, syscall filter + `EPERM`, address families
(`AF_NETLINK` resolution, `AF_UNIX` IPC/journal), namespaces,
`UMask=0077`) is in SANDBOX_AND_FILESYSTEM. `strict` + directory
directives = one owned writable state home; `PrivateUsers=` enables
user-unit sandboxing but can break setuid/NSS; identity and sandbox are
separate axes; the score misses writable trusted paths, secret radius,
and shell programs. Checklist necessary, review sufficient.

## 27. Arch Linux

Arch (261–262) tries new directives on primo; Ubuntu edge (259, older
before) is the shared floor — write to the oldest target, verify on each.
[S6] alpm hooks handle packaged units; hand-installed units need their
own reload (§11). Edited packaged units become `.pacnew`; drop-ins are
pacman-untouched. Gate recipe: TESTING_AND_REFERENCE_UNITS.

## 28. Testing

Half validation, half adversarial. Static gates before reload:
`systemd-analyze verify --recursive-errors=` (default verify succeeds
despite warnings — a gate that cannot fail is decoration [S3]),
`security --offline=yes --threshold=<agreed>`, `calendar` preview read by
a human. Validation: cold start postconditions, total stop, `SIGKILL`
restart, timer `NEXT`/`Persistent=` catch-up, `systemctl cat` truth.
Adversarial: crash loop stops at budget with `OnFailure=` and bounded
journal; sandbox escapes fail outside the declared surface; canary
secret only in `$CREDENTIALS_DIRECTORY`; `SIGTERM`-ignoring double-fork
dies whole; dependency betrayal couples exactly as declared; restart
without reload runs the old definition. Full cases in
TESTING_AND_REFERENCE_UNITS. Per host class (§2); report pass/fail, never
"works".

## 29. Review Checklist

- [ ] Target declared; version recorded; directives checked on target.
- [ ] Both dependency axes explicit; stronger-than-`Wants=` justified.
- [ ] `ExecStart=` absolute, shell-free or documented; `Type=` truthful;
      pre-start checks, not setup.
- [ ] Restart deliberate, `RestartSec=` + start-limit stated,
      `OnFailure=` reaches a human.
- [ ] Ceilings every axis (§5), measured, derivations commented.
- [ ] §26 applied, weakenings commented, security score at/under
      threshold via offline gate.
- [ ] No secrets in `Environment=`/drop-ins; credential or `0600` file.
- [ ] Directory-directive paths; minimal writable set; journal logging,
      no orphan files, no logged secrets.
- [ ] Timers normalized, timezone named, `Persistent=`/delay decided,
      `AccuracySec=` understood.
- [ ] `KillMode=` default or justified; `TimeoutStopSec=` sized to drain.
- [ ] Local unit/drop-in, never vendor edit; verify → reload → restart →
      journal, in order.
- [ ] §28 split run, results reported.

## 30. Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| `ExecStart=/bin/sh -c "…"` default | Direct absolute program; reviewed script if shell is real (§20) |
| `Restart=always`, no budget | Policy + `StartLimitBurst=`/`IntervalSec=` (§5) |
| Secrets in `Environment=` | `LoadCredential=`; then `0600` `EnvironmentFile=` (§18) |
| Editing `/usr/lib/systemd/system/*` | Drop-in in `/etc/systemd/system/<unit>.d/` (§13) |
| `ProtectSystem=full` "to be safe" | `strict` + directory directives (§26) |
| `User=root` for a denied path | Dedicated/dynamic user + named path |
| `Type=forking` despite foreground flag | `simple`/`exec`/`notify` (§6) |
| `After=network.target` = online | `network-online.target` + enabler, or socket (§25) |
| `mkdir` state in `ExecStartPre=` | `StateDirectory=` peers (§14) |
| `StandardOutput=file:/var/log/…` | Journal; native log only with rotation (§18) |
| Timer into `multi-user.target` | `WantedBy=timers.target` (§3) |
| `KillMode=none` for grace | `control-group` + sized timeout (§7) |
| `while true; sleep 60` service | Timer + `oneshot` (§12) |
| `%i` in a shell string | Direct argument, validated (§10) |

## 31. Reference Units, Models, Layout, Formats

Hardened `notify` service and `oneshot`+timer shapes, resource models
(start rate ≤ burst/interval; `MemoryMax=` composing within RAM + swap −
reserve; timer fire within accuracy + randomized delay — budgets, not
real-time guarantees), and project layout (units versioned, installed
never edited into place; secrets/scratch unversioned) are in
TESTING_AND_REFERENCE_UNITS. Re-derive every number; keep structure.
Documentation formats: DOCUMENTATION_FORMATS; none required.

## 32. Sources

**TIGER_STYLE_PYTHON.md** v1.0 supplies structure/priorities (sibling Lua
guide the original); facts adapted, not renamed. Conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).
Reviewed 2026-10-14 against upstream pages; target man pages win.

- **[S1]** [systemd.exec(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html) sandbox/directory directives, versions.
- **[S2]** systemd.unit(5) verbs, specifiers, precedence, conditions.
- **[S3]** [systemd-analyze(1)](https://man.Archlinux.org/man/systemd-analyze.1.en) verify/security gates (v250).
- **[S4]** [systemd.service(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html) `Type=`, restart/watchdog, exit policy.
- **[S5]** systemd.timer(5)/time(7) calendar, accuracy, persistence, spans.
- **[S6]** [systemd 262 release](https://github.com/systemd/systemd/releases/tag/v262) (22 Sep 2026); Debian 13: 257, Ubuntu 26.04: 259.
- **[S7]** systemd.resource-control(5) cgroup v2 limits, `OOMPolicy=`.

Limits, names, thresholds, and examples are this guide's policy, not
systemd mandates.

## Detail Files

- `references/CORE_CONTRACTS.md` — full §§2, 5–8, 12, 18, 20: target
  declaration, bounds table, dependency/`Type=` semantics, error/kill
  policy, defaults, unit design, secrets, `Exec*` prefixes. Open when
  sizing, wiring, or auditing those. `muse.read`
- `references/UNIT_MECHANICS.md` — full §§4, 9–11, 13–17, 21–25:
  assertions, numbers, shapes, state, scope, lifetimes, memory,
  performance, determinism, concurrency, naming, formatting, comments,
  dependency floors. Open when a unit turns on any of those. `muse.read`
- `references/SANDBOX_AND_FILESYSTEM.md` — full §19 and the complete §26
  checklist table (mechanism + breakage) with interactions. Open when
  applying/weakening the sandbox or judging a security score. `muse.read`
- `references/TESTING_AND_REFERENCE_UNITS.md` — §27 gate recipe, full
  §28 cases, both §31 reference units, resource-model equations, project
  layout. Open when gating/testing a change or adapting a unit.
  `muse.read`
- `references/DOCUMENTATION_FORMATS.md` — original §§32–37, 39: images,
  HTML, CSS, SVG, video, JavaScript, renderer compatibility. Open only
  for publishing documentation. `muse.read`
