# Testing, Reference Units, and Resource Models

Detail for `TIGER_STYLE_SYSTEMD.md` §§27–28, 31, 38, and 40. Open when running the gate sequence or
test split, adapting a reference unit, checking a resource budget, or laying out a project's units.

## 27. Arch Linux Development

Arch is this estate's workstation and primo's OS; the edge box runs
Ubuntu. The differences that matter for units:

- **Currency.** Arch's systemd tracks upstream closely (261–262 in
  the current cycle), so primo is where new directives are *tried*;
  the edge box's Ubuntu systemd is older (259 on 26.04 LTS, older
  still on earlier LTS releases) and is the floor any shared unit
  must verify against. A unit is written to the *oldest* target it
  ships to and verified on each (`systemd-analyze verify` per host,
  or `--root=`/`--offline=` forms from one host). [S6]
- **Packaged units self-maintain.** Arch's packaging runs the
  manager's housekeeping through alpm hooks (daemon-reload after unit
  changes, `systemd-tmpfiles --create`, sysusers) — do not duplicate
  those steps for packaged units, and do not expect them for units
  you install by hand: yours end in an explicit reload (§11).
- **No `.pacnew` surprises for units you care about**: a locally
  edited packaged unit is exactly the file pacman will later offer to
  replace. Drop-ins (§13) keep local intent in files the package
  manager never touches.
- **Recipes are validation, not installation.** Run project/unit work
  only after reviewing it; the commands below are the estate's gate
  sequence for a unit change on any host.

```sh
systemctl --version                 # record the target's version (§2)
systemd-analyze verify ./example.service
systemd-analyze security --offline=yes --threshold=4.0 ./example.service
systemd-analyze calendar 'Mon..Fri 02:30'   # timers: normalize + preview
sudo install -m 0644 example.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now example.service
journalctl -u example.service -n 100 --no-pager
```

For user units, drop the `sudo`, install under
`~/.config/systemd/user/`, and use `systemctl --user` throughout —
then re-verify the sandbox rows per §26, because the user manager's
available set differs.


---

## 28. Testing

Test units the way the estate tests code: half validation, half
adversarial. A unit that has only ever been started on a happy host is
an untested unit.

**Static gates (every change, before reload):**

- `systemd-analyze verify <unit>` — and in automation, verify with
  `--recursive-errors=` set so warnings (unknown directives, missing
  binaries, bad references) fail the run. By default `verify` returns
  success even with warnings; a gate that cannot fail is decoration.
  [S3]
- `systemd-analyze security --offline=yes --threshold=<agreed> <unit>`
  exits non-zero above the unit's threshold (§26).
- `systemd-analyze calendar '<expr>'` for every `OnCalendar=` change:
  the normalized form and the next elapses are read by a human.

**Validation cases (the unit does its job):**

- Cold start from a disabled state: enable → start → the §4
  postconditions hold (socket answers, state dir exists with the
  right owner/mode, journal shows a clean startup).
- Stop is total: after `systemctl stop`, no process of the cgroup
  remains (`systemd-cgls` / `ps` against the cgroup), runtime dir is
  gone, state dir persists.
- Restart recovers: kill the main process with `SIGKILL`; the unit
  restarts per policy and serves again; `systemctl show` counters
  agree with the journal.
- Timer truth: with the host clock context in mind, the timer's
  `NEXT` elapse matches the intended civil time and timezone (§17),
  and `Persistent=` catch-up fires after a simulated downtime
  (stop the manager's timer, let the elapse pass, start it).
- Drop-in truth: `systemctl cat` shows the merged unit the manager
  will actually run; the sandbox rows present are the rows reviewed.

**Adversarial cases (the unit survives its enemies):**

- **Crash loop.** Break the unit's config so the program exits
  immediately. Expected: restarts stop at the `StartLimit` budget,
  the unit lands in `failed`, `OnFailure=` fires, and the journal
  volume for the episode is bounded. A unit that loops forever, or
  that a casual `systemctl status` shows as "activating" an hour
  later, fails.
- **Sandbox escape.** From inside the running unit (a test
  `ExecStartPost=` probe or `systemd-run` with the unit's own
  sandbox block), attempt: write to `/etc` and to the state dir of a
  *sibling* unit, read another user's home, open a raw socket family
  the unit never declared. Expected: every attempt outside the
  declared surface fails with `EPERM`/read-only; the one declared
  writable path works. An escape that succeeds is a checklist defect
  (§26), filed against the unit.
- **Secret leak.** Put a canary secret through the unit's real
  secret path and grep for it: in `systemctl show` output, in the
  journal across a restart, in `/proc/<pid>/environ` from an
  unprivileged shell, in the unit file and its drop-ins. Expected:
  the canary appears only inside `$CREDENTIALS_DIRECTORY` (mode
  `0400`, tmpfs) and the program's own memory. Any appearance via
  `Environment=` is the finding §18 exists to prevent — demonstrate
  it once in the test, then remove it from the unit.
- **The kill that doesn't take.** Run a test program that ignores
  `SIGTERM` and double-forks a child that also ignores it. Expected:
  `systemctl stop` still completes the cgroup within
  `TimeoutStopSec=` plus the `SIGKILL` phase, and no descendant
  survives. A unit with `KillMode=process`/`none` fails this test by
  construction — which is why those values need a written reason
  (§7).
- **Dependency betrayal.** Stop the unit's `Requires=` partner
  mid-flight and fail its `Wants=` partner at start. Expected: the
  fate coupling is exactly the one §6 declared — no more (a `Wants=`
  failure must not take the unit down), no less (a `BindsTo=`
  partner's death must).
- **Reload honesty.** Edit the unit, restart *without*
  `daemon-reload`, and observe the manager run the old definition
  (it warns that the unit changed on disk). The test exists to make
  the §11 discipline visceral: the file is not the unit until the
  reload.

Tests are run per host class (the sandbox availability differs, §2),
and the results — gates and cases, pass/fail — are reported with the
change, not summarized as "works".

---

## 31. Reference Units

Two reference shapes, annotated. Adapt the values — every number in
them is a §5/§15 decision that must be re-derived per workload — and
keep the structure: contract in `[Unit]`, bounds and sandbox stated,
weakenings commented.

**A hardened long-running service.** Socket activation would be the
next refinement if the program cannot hold its own listener; this
form assumes it can, and says so via `Type=notify`.

```ini
[Unit]
Description=Example — small network daemon
Documentation=man:systemd.service(5) man:systemd.exec(5)
After=network.target
Wants=network.target
# Restart budget (§5): a broken config fails loudly, not forever.
StartLimitBurst=5
StartLimitIntervalSec=10min

[Service]
Type=notify
NotifyAccess=main
ExecStartPre=/usr/bin/exampled --check-config /etc/example/config.toml
ExecStart=/usr/bin/exampled --config /etc/example/config.toml
Restart=on-failure
RestartSec=2s
TimeoutStopSec=20s
WatchdogSec=30s
DynamicUser=yes
# Manager-created state (§14); also exempt from ProtectSystem=strict.
StateDirectory=example
CacheDirectory=example
LogsDirectory=example
RuntimeDirectory=example
ConfigurationDirectory=example
LoadCredential=api-token:/etc/example/api-token
# Ceilings sized from measured appetite: RSS 300 MiB peak, ~1 core.
MemoryHigh=384M
MemoryMax=512M
CPUQuota=150%
TasksMax=128
LimitNOFILE=4096
# Sandbox (§26). ProtectSystem/ProtectHome are implied by
# DynamicUser= and are stated anyway: the audit reads decisions (§8).
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
PrivateDevices=yes
PrivateNetwork=no
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectKernelLogs=yes
ProtectControlGroups=yes
ProtectClock=yes
ProtectHostname=yes
ProtectProc=invisible
ProcSubset=pid
NoNewPrivileges=yes
CapabilityBoundingSet=
LockPersonality=yes
MemoryDenyWriteExecute=yes
RestrictRealtime=yes
RestrictSUIDSGID=yes
RemoveIPC=yes
SystemCallFilter=@system-service
SystemCallErrorNumber=EPERM
RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX AF_NETLINK
UMask=0077

[Install]
WantedBy=multi-user.target
```

**A scheduled job: `oneshot` service + timer.** The service is an
ordinary unit that can also be started by hand for a test run; the
timer owns the schedule and nothing else.

```ini
# example-snapshot.service
[Unit]
Description=Example — nightly state snapshot
Documentation=man:systemd.timer(5)
After=network-online.target
Wants=network-online.target
OnFailure=example-alert.service

[Service]
Type=oneshot
ExecStart=/usr/bin/example-snapshot --source /var/lib/example --dest /srv/snapshots/example
User=example-snapshot
StateDirectory=example-snapshot
ProtectSystem=strict
# The destination is the one writable path this job exists for (§19).
ReadWritePaths=/srv/snapshots/example
ProtectHome=yes
PrivateTmp=yes
NoNewPrivileges=yes
CapabilityBoundingSet=
MemoryMax=1G
CPUQuota=100%
TimeoutStartSec=30min
```

```ini
# example-snapshot.timer
[Unit]
Description=Example — nightly state snapshot, schedule

[Timer]
# 03:15 America/Los_Angeles — the host timezone is the contract (§17).
OnCalendar=*-*-* 03:15:00
Persistent=yes
RandomizedDelaySec=10min
AccuracySec=1min

[Install]
WantedBy=timers.target
```

---

## 38. Mathematics and Resource Models

Use mathematics to state a checkable contract, with a prose fallback.

**Crash-loop budget.** With start limit $B$ per interval $I$, the
manager admits at most $B$ starts in any window of length $I$, so the
sustained worst-case start rate of a failing unit is bounded:

$$
\text{starts/sec} \;\le\; \frac{B}{I}
$$

and its worst-case resource burn is that rate times the per-attempt
cost (work done before the crash plus `RestartSec=` idle). A unit
with $B = 5$, $I = 600\,\text{s}$ can waste at most one start per two
minutes forever — the difference between a failed unit and a fork
bomb is this inequality holding.

**Host memory feasibility.** Per-unit hard ceilings must compose:
for the set $U$ of units expected to be concurrently active,

$$
\sum_{u \in U} \text{MemoryMax}_u \;\le\; \text{RAM} + \text{swap budget} - \text{host reserve}.
$$

A set of individually reasonable ceilings that violates this sum is a
host OOM scheduled in advance; slice ceilings (§13) are the
enforcement form of the same inequality.

**Timer precision.** A timer's actual fire time $t_f$ satisfies

$$
t_{scheduled} \;\le\; t_f \;\le\; t_{scheduled} + \text{AccuracySec} + \text{RandomizedDelaySec},
$$

which is the whole contract: work that needs tighter placement than
the right-hand side needs a different mechanism than a timer.

No equation here is a hard-real-time guarantee; they are budget
checks a reviewer can run with the unit file and `free` open.

---

## 40. Suggested Repository Layout

Units that belong to a project live with the project, under version
control, and are installed — never edited into place:

```text
project/
  units/
    example.service
    example-snapshot.service
    example-snapshot.timer
    example.service.d/
      50-local.conf.example
  scripts/
    install-units.sh        # install + daemon-reload + verify (§27)
  tests/
    units.md                # the §28 split, recorded per host class
```

Adapt the layout to the project's own conventions before adopting it.

Keep generated drop-ins, host-specific overrides with secrets, and
test scratch state out of version control. Record tool versions
(`systemctl --version` per host class) in the test record, with
environment values redacted.
