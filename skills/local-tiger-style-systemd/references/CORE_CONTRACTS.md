# Core Contracts Detail

Detail for `TIGER_STYLE_SYSTEMD.md` §§2, 5–8, 12, 18, and 20 (original numbering). Open when
declaring a target, sizing bounds or restart budgets, choosing dependency verbs or `Type=`, setting
exit/kill policy, auditing defaults, splitting units, handling secrets/network surface, or writing
`Exec*` lines and prefixes.

## 2. Runtime Assumptions

Declare, per host and before anything else: the manager scope (system
manager or a per-user manager), the systemd version (`systemctl
--version`), the distribution and its update cadence, and the cgroup
version (`stat -fc %T /sys/fs/cgroup/` prints `cgroup2fs` on v2).
Current upstream is systemd 262 (September 2026); the deployed spread is
wide — Debian 13 ships 257, Ubuntu 26.04 LTS ships 259, Arch rolls at
the current release — and directive availability follows the *target's*
version, never this guide's header. [S6]

Directive availability is a per-version, per-scope fact. The authority
is the man page set installed on the target: `man systemd.exec`,
`man systemd.service`, `man systemd.resource-control`,
`man systemd.timer`, `man systemd.unit`. Where a version matters, the
man pages themselves record it ("Added in version NNN"), and this guide
names versions only where they were read off the current pages:
the sandboxing family begins with `ProtectSystem=`/`ProtectHome=` in
214, the directory directives in 211, `systemd-analyze security
--offline=` and `--threshold=` in 250, per-directory storage quotas in
258. Everything else: check on target before relying on it. A directive
the target does not know does not fail the unit — it is logged as an
unknown lvalue and silently does nothing, which is the worst failure
mode a security control can have. `systemd-analyze verify` surfaces
those warnings; §28 makes them gate failures.

Current systemd requires cgroup v2 (v1 support was removed in the 258
release line); resource control semantics in this guide assume v2.
Several sandboxing features degrade gracefully — they are silently
inactive where the kernel or container runtime lacks the underlying
mechanism (namespaces, seccomp), and most filesystem-namespacing
settings are unavailable to the per-user manager on their own, taking
effect there only in combination with `PrivateUsers=`. A sandbox that
verified on the system manager is an unverified claim about a user
unit. [S1]

Do not assume PID 1's environment resembles a login shell: the
manager's `PATH`, locale, and working directory defaults are its own,
and units inherit almost nothing from the environment of whoever ran
`systemctl`.

---

## 5. Bound Everything

A service manager is a machine for running things forever; every
forever needs its budget stated in the unit. Bound each axis
separately — a memory ceiling does not bound a restart loop, and a
restart budget does not bound a single run.

| Resource | Directive(s) | Exhaustion behavior |
| --- | --- | --- |
| Memory (hard) | `MemoryMax=` | Cgroup OOM kill inside the unit. |
| Memory (soft) | `MemoryHigh=` | Throttling/reclaim pressure before the hard limit. |
| CPU time | `CPUQuota=` (e.g. `150%` = 1.5 cores) | Throttled to the quota each period. |
| Processes/threads | `TasksMax=` | Further forks fail in the unit. |
| Open files | `LimitNOFILE=` | `EMFILE` at the ceiling — set deliberately, not to max. |
| Restart rate | `StartLimitBurst=` per `StartLimitIntervalSec=` (in `[Unit]`) | Unit enters failed state; restarts stop. |
| Restart delay | `RestartSec=` (and `RestartSteps=`/`RestartMaxDelaySec=` backoff) | Spaces attempts; backoff optional and explicit. |
| Single-run duration | `RuntimeMaxSec=`, `RuntimeRandomizedExtraSec=` | Manager terminates the run at the bound. |
| Watchdog | `WatchdogSec=` + `sd_notify(WATCHDOG=1)` | No ping inside the window: manager kills and (per `Restart=`) restarts. |
| Start/stop patience | `TimeoutStartSec=`, `TimeoutStopSec=` | Start declared failed; stop escalates to `SIGKILL`. |
| Log floods | journald rate limits (`RateLimitIntervalSec=`/`RateLimitBurst=` in `journald.conf`) | Excess lines dropped *and the drop is logged*. |
| Directory growth | `StateDirectoryQuota=` and peers (v258+) | Project-quota ceiling on the state/cache/log dirs. |

These values are examples of axes, not defaults. Derive each ceiling
from the workload's measured appetite plus headroom, and record the
derivation in a comment when it is non-obvious. A long-lived service
has an open-ended lifetime; each activation, run, and restart cycle
inside it remains bounded.

Restart budgets deserve emphasis because they are the difference
between an incident and an outage: with `Restart=on-failure` and no
start limit, a unit whose config is broken retries at `RestartSec=`
forever, burning CPU and journal space and — worse — looking "active"
in casual inspection. The budget converts an infinite loop into a
failed unit and a page. systemd's own defaults (5 starts per 10 s)
exist, but a reviewed unit states its budget rather than inheriting
one sized for someone else's daemon.

---

## 6. Control Flow

A unit's control flow is its dependency graph, and it has two
independent axes that novices conflate:

- **Ordering** — `After=`, `Before=`. Pure sequencing: if both units
  are started, this one goes second. Ordering alone pulls nothing in.
- **Requirement** — `Wants=`, `Requires=`, `Requisite=`, `BindsTo=`,
  `PartOf=`. Pulls units into the transaction and (for the stronger
  verbs) couples their fates. Requirement alone orders nothing.

State both axes when both are meant; `Requires=` without `After=` is
the classic race that "usually works" because parallel startup is
usually slow enough to hide it.

Requirement verbs, weakest to strongest: `Wants=` (start it; my fate
is independent — the default choice), `Requires=` (start it; if it
fails to start, I fail too — but I am *not* stopped when it later
stops), `Requisite=` (like `Requires=` but refuse to start me if it is
not already running), `BindsTo=` (`Requires=` plus: when it stops or
vanishes, I am stopped), `PartOf=` (one-way: restart/stop of the
named unit propagates to me). Anything stronger than `Wants=` needs a
comment naming the coupling it buys.

`Type=` is the activation contract with the program:

- `simple` — the manager considers the unit started when the process
  forks off; the process MUST stay in the foreground. Readiness is
  not signaled; dependents ordered `After=` may race a not-yet-ready
  service (socket activation or `notify` closes that gap).
- `exec` — like `simple`, but startup waits for the exec itself to
  succeed, so a missing binary fails the start transaction instead of
  surfacing later.
- `notify` — the program (or its wrapper) speaks `sd_notify`:
  `READY=1` gates dependents, `WATCHDOG=1` feeds §5's watchdog,
  `STATUS=` feeds `systemctl status`. Only claim `notify` for a
  program that actually sends it; a `notify` unit that never readies
  hangs its transaction until `TimeoutStartSec=`.
- `notify-reload` — like `notify`, with the reload contract built
  in: when the service is asked to reload, the manager itself sends
  the reload signal (`SIGHUP` by default; `ReloadSignal=` chooses
  another) and waits for the service to answer `RELOADING=1` (with
  `MONOTONIC_USEC=`) and then `READY=1` via `sd_notify`. The manager
  verifies a handler for the reload signal is installed — a missing
  handler at the first `READY=1` aborts the start — so the type
  fails loudly where a fire-and-forget signal would not. For a
  program that speaks `sd_notify` and reloads on a signal, prefer
  `notify-reload` over an `ExecReload=` signal command (§20); keep
  `ExecReload=` for programs without notify support. [S4]
- `oneshot` — runs to completion; pairs with `RemainAfterExit=` when
  the completed state itself is a fact other units order against.
  Multiple `ExecStart=` lines are permitted here (and for `exec`/
  `simple` they are not — one `ExecStart=`, reset with an empty
  assignment before redefining).
- `forking` — for legacy daemons that daemonize themselves. It fights
  the manager's process tracking (hence `PIDFile=` archaeology) and
  is a migration target, not a choice: prefer the program's foreground
  flag under `simple`/`notify`.

`DefaultDependencies=` (default yes) quietly orders services after
`basic.target` and adds shutdown conflicts; units that genuinely run
outside that frame (early-boot, `sysinit` companions) say so
explicitly rather than discovering it.

---

## 7. Error Handling

A unit's error handling is what the manager does with exit statuses,
signals, and timeouts — declare all three:

- **Exit status policy.** The program's exit codes are its API to the
  manager. `SuccessExitStatus=` extends the success set (a program
  whose `1` means "nothing to do" says so); `RestartForceExitStatus=`
  and `RestartPreventExitStatus=` refine which failures restart.
  Prefer fixing the program's codes to making the unit interpret a
  messy set.
- **Failure propagation.** `OnFailure=` names the unit(s) started
  when this one fails — an alerting unit, a fallback, a cleanup.
  A failure nothing observes is a log line; wire the important ones.
  `OnSuccess=` exists for completion hooks of `oneshot` units.
- **Stop behavior.** On stop the manager sends `SIGTERM` to the main
  process (or per `KillMode=`/`KillSignal=`), waits
  `TimeoutStopSec=`, then sends `SIGKILL` to the cgroup
  (`SendSIGKILL=`, default yes) and waits again. Size
  `TimeoutStopSec=` for the program's real drain work (finish the
  request, flush, close) — too short corrupts, too long makes every
  deploy a coffee break; both are review findings.
- **Kill scope.** `KillMode=control-group` (default) is the only
  setting whose stop guarantee covers children the program forked.
  `mixed` (TERM to the main process, KILL to the cgroup) suits
  programs with their own child management. `process` and `none`
  abandon the guarantee — `none` is deprecated upstream and both need
  a written reason in the unit.
- **Start failure.** A failed `ExecStartPre=`, a readiness timeout,
  or a start-limit trip (§5) each leave the unit in `failed`, where
  `systemctl status` and the journal tell the story. Do not paper
  over start failures with `ExecStartPost=` tricks or `-` prefixes
  on commands whose failure is the signal (§20 covers the `-`
  prefix's legitimate use).

---

## 8. Absence, False, and Defaults

systemd's defaults are chosen for compatibility with a decade of
vendor units, not for your service. The ones that bite when left
unexamined:

| Directive | Silent default | Why it matters |
| --- | --- | --- |
| `User=` | root | An unexamined unit runs with full privilege. |
| `Restart=` | `no` | A crashed daemon stays down until a human notices. |
| `KillMode=` | `control-group` | Good default — know it before changing it. |
| `PrivateTmp=` | off | The service shares `/tmp` with everything. |
| `ProtectSystem=` | off | The whole filesystem is writable as the user allows. |
| `WorkingDirectory=` | `/` (system) / `$HOME` (user) | Relative paths in the program resolve somewhere surprising. |
| `TimeoutStopSec=` | the manager default (`DefaultTimeoutStopSec=`, commonly 90 s) | Shutdown patience you did not choose. |
| Timer `AccuracySec=` | 1 minute | Timer elapses are coalesced within the window (§17). |
| Timer `Persistent=` | off | A missed elapse during downtime is simply gone. |

Directive-level absence semantics:

- Most settings are single-valued: a later assignment replaces.
- List-valued settings (paths, arguments, dependencies,
  `Environment=`) *accumulate* across assignments and drop-ins; an
  assignment with an **empty value resets the list** — the documented
  way for a drop-in to replace a vendor's list rather than extend it.
  A reviewer who does not know this misreads every drop-in.
- Boolean directives accept `yes/no`, `true/false`, `on/off`, `1/0`;
  pick `yes/no` in this estate for consistency and never mix spellings
  inside one unit.
- "Not set" and "set to the default" read identically at runtime but
  not in review: for safety-relevant directives, state the value
  explicitly so the audit sees a decision.

---

## 12. Unit Design

One unit, one job, one failure domain:

- A unit maps to one program (or one task, for `oneshot`) with one
  reason to restart and one owner of its state. Two programs in one
  unit share a restart fate and a sandbox compromise neither would
  have chosen alone.
- Split by mechanism, not by taste: a **timer + service** pair for
  scheduled work (never a loop with `sleep` inside a service), a
  **socket unit** when activation should be demand-driven or the
  listener must exist before the program does, a **path unit** when
  a file event is the trigger, a **target** when a set of units is
  genuinely one milestone other units order against.
- The interface of a unit is: its name, its `[Install]` target, the
  ports/paths it owns, its `Documentation=`, and its failure
  behavior. Changing any of those is an interface change for
  everything that orders against it.
- `Description=` is one sentence naming the thing and its job —
  "Vongola edge proxy" teaches; "My Service" and a copy of the unit
  name do not. It is what `systemctl status`, boot logs, and failure
  mail will show a tired human.
- Keep the unit small enough to review whole. Shared sandbox or
  resource blocks across sibling units belong in a drop-in template
  the units share by convention (and a comment), not in a generator
  nobody can `cat`.

---

## 18. Security

The policy half of the estate's security posture lives here; the
mechanism half is §26 (the sandboxing checklist) and §19 (filesystem).

- **Run as the least user that works.** A dedicated system user, or
  `DynamicUser=` (§26) when the service needs no stable identity —
  never root "because permissions". Root plus a network socket is
  the estate's canonical incident shape.
- **Secrets discipline.** Secrets MUST NOT appear in `Environment=`
  (unit files are world-readable; `systemctl show` prints the
  environment to any local user; the process environment is visible
  under `/proc/<pid>/environ` to the owner and root). The sanctioned
  paths are `LoadCredential=`/`LoadCredentialEncrypted=` (secret lands
  in `$CREDENTIALS_DIRECTORY`, tmpfs, mode-locked) and, second,
  `EnvironmentFile=` pointing at a root-owned (or service-owned) file
  with mode `0600` whose contents are still treated as visible to the
  service's own user. A secret in a drop-in is a secret published to
  everyone who can read `/etc`.
- **The journal is a security boundary too.** Programs MUST NOT log
  secrets, tokens, or credential file contents; `LogLevelMax=` can
  cap a noisy unit, and §28 includes a leak test. Journal access is
  group-gated (`systemd-journal`); a service user that can read the
  whole journal can read every other service's mistakes.
- **Network surface is declared.** A service that needs no network
  says so (`PrivateNetwork=`); one that needs only the internet says
  which families (`RestrictAddressFamilies=`); socket activation
  means the manager, not the program, holds the listening socket —
  the program can then run with no network-namespace privilege at
  all and still serve.
- **Updates are part of the posture.** A sandboxed unit running a
  stale binary is a known-vulnerable unit with good posture; the
  estate's timers (update and backup automation) are themselves
  units under this guide, with the same bounds and failure wiring.

---

## 20. Processes and Shells

`ExecStart=` and its siblings are executed **directly by the manager,
without a shell**. Everything else in this section follows from that
one fact:

- No globbing, no pipes, no redirection, no `&&`, no command
  substitution. The command line is split on whitespace with
  shell-*like* quoting rules, `$VAR`/`${VAR}` expand from the unit's
  environment (with `$$` for a literal `$`), and file descriptors the
  manager passes (socket activation, credentials) arrive by number.
  A command that needs shell features is a program asking for a
  script file — give it one (reviewed, owned, absolute-pathed) rather
  than an inline `-c` string.
- The first word is the program. Use an **absolute path**: the
  manager's `PATH` is not your login shell's, and any search behavior
  has varied across versions. An absolute path is also the reviewable
  fact — `/usr/bin/foo` names one binary; `foo` names a search.
- A shell wrapper (`/bin/sh -c "…"`) costs three things every time:
  an extra process the manager does not track as the main PID
  (signals and exit status now route through the shell), a parser
  between the unit and the program (every `%i` and `$VAR` becomes an
  injection question), and a lie in `Type=` (the unit says the shell
  is the service). When a shell is genuinely the requirement —
  the program has no non-shell entry point — the comment says so and
  the wrapper uses `exec` so the shell replaces itself with the
  program.
- **Prefixes** modify an `Exec` line: `-` (failure of this command
  does not fail the unit — for genuinely optional steps only, never
  for the main command), `+` (run with full privileges, bypassing
  the unit's user/sandbox settings — an alarm bell in review),
  `!` (like `+` but keeps the sandbox's user; `!!` also keeps more
  of the sandbox), `@` (set argv[0]), `:` (no environment expansion).
  Each prefix present is a claim the reviewer must be able to check
  in one line.
- `ExecStartPre=`/`ExecStartPost=`/`ExecStop=`/`ExecStopPost=` run
  under the *same* sandbox, user, and bounds as the main command
  (unless prefixed otherwise) — state assumptions accordingly
  (§4: pre-start commands are checks, not setup).
- `ExecReload=` is the program's reload contract (often
  `/bin/kill -HUP $MAINPID` — one of the few sanctioned shell-free
  signal idioms; `$MAINPID` is a manager variable). Where the program
  speaks `sd_notify` and reloads on a signal, `Type=notify-reload`
  (§6) is the preferred form of this contract — the manager sends the
  signal itself and waits for `RELOADING=1`/`READY=1` — and this
  `ExecReload=` form remains for programs without notify support. A
  unit whose program cannot reload says nothing here; inventing a
  reload that restarts in disguise is worse than none.
