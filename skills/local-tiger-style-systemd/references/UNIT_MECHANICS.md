# Unit Mechanics Detail

Detail for `TIGER_STYLE_SYSTEMD.md` §§4, 9–11, 13–17, and 21–25 (original numbering). Open when a
unit turns on assertions, numeric syntax, lists/specifiers/instances, enable/mask/reload state,
scope and drop-in precedence, directory lifetimes, memory/OOM control, performance levers, timer
determinism, concurrency, naming, formatting, comments, or dependency floors.

## 4. Assertions, Preconditions, and Postconditions

systemd offers two precondition mechanisms with different failure
semantics, and confusing them is a real bug class:

- `Condition…=` directives (`ConditionPathExists=`,
  `ConditionFileNotEmpty=`, `ConditionVirtualization=`, …): if the
  condition fails, the unit is *skipped* — quietly, successfully, and
  (for a service) without starting. Conditions express "this unit does
  not apply here."
- `Assert…=` directives (same families): if the assertion fails, the
  unit is marked *failed*. Assertions express "this unit must apply
  here, and its absence is an error someone should see."

Use `Assert` for preconditions the deployment guarantees (a credential
file exists, a mount is present), `Condition` for genuine optionality
(this host has the hardware, this VM is that hypervisor).
`systemd-analyze condition` evaluates both against the live system
before anything is started.

`ExecStartPre=` commands are the runtime half of the contract: cheap,
fast, read-only checks that fail the start early and loudly — the
binary's own `--check-config` mode, a test that a required path is the
right type, a probe that a fixed port is free. They are checks, not
setup: creating directories, migrating state, or installing files in
`ExecStartPre=` hides mutation in a step reviewers read as validation.
Setup belongs in the program's own startup (under its sandbox) or in
an explicitly named companion unit.

Postconditions are stated in `Description=` or the unit's
documentation and verified by §28's tests: after a successful start,
the socket answers; after a stop, no process of the cgroup survives;
after a timer elapse, the paired service ran or its skip is explained
by a condition.

---

## 9. Numbers, Counts, and Units

systemd parses several numeric grammars; write values so a reviewer
can check them without a manual open:

- **Time spans** accept concatenated unit-suffixed values: `2h 30min`,
  `500ms`, `1w 2d`. Bare numbers are seconds for most directives —
  which is why this guide requires a suffix on every time value except
  an intentional `0`. Recognized suffixes run from `usec`/`ms` through
  `s`, `min`, `h`, `d`, `w`, `M` (month) and `y` (year), per
  `systemd.time`. Beware directives that read the same string
  differently (some accept only seconds/minutes granularity for the
  underlying kernel timer).
- **Sizes** in resource directives accept `K`, `M`, `G`, `T` suffixes
  and are 1024-based: `MemoryMax=512M` is 512 MiB. A bare number is
  bytes — never write one; `MemoryMax=536870912` is a typo that
  survived review.
- **Percentages** are relative to the host, not the unit: `CPUQuota=`
  is a percentage of one CPU (`200%` = two full cores), memory
  percentages are of total RAM. Comment any percentage whose base is
  not obvious on the host class it will run on.
- **Counts** (`TasksMax=`, `LimitNOFILE=`, `StartLimitBurst=`) are
  plain integers; `infinity` is accepted by several and is a review
  finding wherever it appears — infinity is not a bound.
- Names and comments carry units the syntax cannot: a comment like
  `# 2 GiB: measured RSS 1.2 GiB at peak load + headroom` is the
  derivation record §5 asks for.


---

## 10. Collections and Data Shapes

A unit's data shapes are its lists, its specifiers, and its instances:

- **List directives** accumulate (§8) and are whitespace-separated in
  one assignment. Keep one item per assignment line when a drop-in
  might extend the list — `ReadWritePaths=/a` then `ReadWritePaths=/b`
  diffs and overrides more honestly than one long line.
- **Specifiers** are the manager's string templates: `%n` (full unit
  name), `%N` (name without suffix), `%i`/`%I` (instance string,
  unescaped/escaped), `%H` (hostname), `%u`/`%h` (user name/home of
  the unit's user), `%%` (a literal `%`). Use them instead of
  hard-coding the unit's own name into its commands — a renamed unit
  that still works is a reviewed unit. Specifier availability varies
  by directive and version; `man systemd.unit` carries the table.
- **Template instances** are parameterized units: `backup@daily.service`
  runs `backup@.service` with `%i` = `daily`. The instance string is
  untrusted-ish input arriving from filenames and `systemctl` calls:
  a program receiving it as an argument validates it like any external
  value, and a unit MUST NOT interpolate `%i` into a shell string
  (§20) — under direct exec it is one argument; under a shell it is an
  injection.
- **Environment as a shape:** `Environment=` takes `NAME=value`
  pairs, supports specifier and `$VAR` expansion *from the manager's
  own context* (not from sibling assignments in the order a shell
  user expects), and is a list (accumulates; empty resets). Anything
  structured belongs in the program's config file under
  `ConfigurationDirectory=`, not encoded into environment strings.

---

## 11. State and Mutation

The manager's world is declarative; the mutations happen at a few
named seams, each of which is a reviewable act:

- **`systemctl daemon-reload`** rebuilds the manager's view of unit
  files. Until it runs, edits do not exist. Scripts and installers
  that write units MUST end with a reload, and a change report that
  omits the reload did not finish the change.
- **`enable` ≠ `start`.** `enable` writes the `[Install]` symlinks
  (a boot-time fact); `start` activates now. `enable --now` does
  both and is the honest spelling when both are meant. `disable
  --now` reverses both. `mask` is stronger than `disable`: a masked
  unit cannot be started at all, even as a dependency — reserve it
  for units that must never run on this host, and say why in the
  runbook, because the next operator will read `masked` as a puzzle.
- **State the service owns** lives under the directory directives
  (§14, §19): `/var/lib/<name>` via `StateDirectory=`, and so on.
  The unit never creates its own state paths by hand; the manager
  creates them with the right owner and mode before `ExecStartPre=`
  runs, and exposes them as `$STATE_DIRECTORY` and peers.
- **Presets** (`systemctl preset`, vendor `.preset` files) decide
  enablement defaults at package install time. On a host whose units
  are reviewed individually, know that installing a package can
  enable its units by preset — the package's choice, not yours,
  until you record one.

---

## 13. Scope

Scope in systemd is three nested questions:

- **Which manager?** System manager units run as root's children with
  the full directive set; per-user manager units run inside one
  user's session, start at login (or linger beyond it when lingering
  is enabled for that user — a deliberate, recorded choice for
  services that must survive logout), and face the sandbox limits of
  §2/§26. A unit file is not portable between scopes just because it
  parses in both.
- **Which file wins?** For a unit of the same name, `/etc` beats
  `/run` beats `/usr/lib` (for user units: `~/.config` beats
  `/etc/systemd/user` beats `/usr/lib/systemd/user`). Drop-ins merge
  across *all* locations, applied in lexical order of drop-in filename
  within the precedence of their directories. The merged result is a
  fact you can read: `systemctl cat <unit>` prints exactly what the
  manager loaded, with provenance. Review the cat output, not your
  memory of the pieces.
- **Which slice?** Units live in slices (`system.slice`, `user.slice`,
  custom slices) that carry their own resource ceilings and
  accounting (§15). Slice membership (`Slice=`) is how a *class* of
  work gets a collective budget — the per-unit ceilings of §5 live
  inside it, and both layers are real.

---

## 14. Resource Lifetime

Every resource a unit touches has a lifetime owner; the manager is
explicit about most of them:

- **Directories.** `RuntimeDirectory=` is created at start and its
  innermost directories are *removed at stop* (unless
  `RuntimeDirectoryPreserve=` says otherwise); `StateDirectory=`,
  `CacheDirectory=`, `LogsDirectory=`, `ConfigurationDirectory=` are
  created at start and *persist* across stops, owned by the unit's
  user with the `…DirectoryMode=` (default `0755`).
  `systemctl clean` is the deliberate removal path for the persistent
  ones. With `DynamicUser=`, the persistent directories are created
  under the `private/` parents (`/var/lib/private/…`) and linked into
  place, so recycled dynamic UIDs cannot reach a previous tenant's
  state. Choose the directive by the lifetime the data actually has:
  sockets and pidfiles are runtime; databases are state; rebuildable
  downloads are cache; logs belong to the journal unless the program's
  format genuinely cannot (§18/§24). [S1]
- **The cgroup.** A unit's processes live and die as a cgroup.
  Processes that escape it — double-forking daemons under
  `Type=forking`, setsid'd helpers — escape the manager's accounting,
  sandbox bookkeeping, and stop guarantee together. Foreground
  programs (§6) are the lifetime discipline.
- **Credentials.** `LoadCredential=` copies the named secret into the
  unit's credential directory at start (mode-locked, on tmpfs,
  exposed as `$CREDENTIALS_DIRECTORY/<name>`); it is removed with the
  unit's runtime. The source file keeps its own lifetime and
  permissions; the credential mechanism is the boundary, not a
  lifetime extension.
- **Enabling** is a durable fact (symlinks); **activation** is an
  event. Cleanup reviews ask after both: a stopped unit that is still
  enabled will run at boot; a removed unit file whose symlinks remain
  is a dangling enablement `systemctl` will report.

---

## 15. Memory and Allocation

Memory control on cgroup v2 is accounting first, limits second:

- `MemoryAccounting=` defaults to on under v2: every unit's usage is
  measured (`systemctl status` and `systemd-cgtop` read it). Measure
  before limiting — a `MemoryMax=` invented without the measured RSS
  is a random kill scheduled for the worst moment.
- `MemoryHigh=` (reclaim pressure: the kernel works hard to keep the
  unit under it) and `MemoryMax=` (the hard wall: crossing it OOM-kills
  *inside the unit's cgroup*, sparing the host) are different tools;
  set both, `High` below `Max`, when the workload's growth is the risk.
  `MemorySwapMax=` bounds the swap the unit may consume on hosts where
  swap is a shared, finite resource.
- `OOMScoreAdjust=` biases the *host* OOM killer between units; it is
  a relative statement about which unit dies first when the host is
  out of memory despite the ceilings — small values for the units the
  host exists to run, documented when non-zero.
- `OOMPolicy=` (per-unit handling when the cgroup OOM killer fires:
  continue, kill the whole unit, or stop it) is available on newer
  systemd (v243+ per the resource-control pages; verify on target) —
  `stop` is usually the Tiger choice: a unit that OOM'd is in an
  unknown state, and §7's failure machinery should see it.
- Directory quotas (`StateDirectoryQuota=` and peers, v258+, on
  filesystems with project quotas enabled) bound *disk* allocation
  the way `MemoryMax=` bounds RAM; journal growth is bounded by
  journald's own `SystemMaxUse=` family, which is host configuration,
  reviewed once per host, not per unit.

---

## 16. Performance

The manager's performance levers are few and mostly about not being
surprised:

- **Startup is parallel.** Boot time is the critical path, and
  `systemd-analyze critical-chain` / `blame` measure it from the
  manager's own records. Order only what must be ordered (§6);
  gratuitous `After=` chains serialize the boot for no contract.
- **`sd_notify` readiness** (`Type=notify`) removes the other classic
  cost: dependents polling or sleeping for readiness. A wrapper that
  waits for a port and then signals readiness is an honest bridge for
  programs without native notify support.
- **Weights before quotas.** `CPUWeight=`/`IOWeight=` arbitrate
  contention proportionally and idle gracefully; `CPUQuota=` is a
  hard ceiling that wastes idle capacity. Use weights for fairness
  among cooperating units, quotas for containment of untrusted ones.
- **The watchdog is a performance contract too**: `WatchdogSec=` too
  tight manufactures restarts under load spikes; derive it from the
  program's worst legitimate stall, measured.
- Nothing in a unit is free: every sandboxing layer has a setup cost
  per activation (namespaces, mounts, seccomp compilation). For
  `oneshot` units activated thousands of times a day, that cost is
  measured (`systemd-analyze`) before the checklist grows — §26's
  discipline is maximal for long-running and network-facing units,
  proportionate for short-lived local ones, and the difference is a
  recorded decision, not an accident.

---

## 17. Determinism

- **Order you did not declare does not exist.** Two units that both
  "usually" start in an order will, eventually, not. If a sequence
  matters, an `After=`/`Before=` pair (with the requirement axis set
  as needed, §6) is the only durable statement of it.
- **Timers are scheduled, not precise.** A timer's elapse may be
  delayed and coalesced by `AccuracySec=` (default **1 minute**):
  the manager explicitly trades precision for power and CPU savings.
  Set `AccuracySec=1s` (or `1ms` where the version supports) only for
  the rare unit whose contract is precision, and pay for it knowingly.
- **Calendar semantics are civil-time semantics.** `OnCalendar=`
  expressions (`daily`, `Mon..Fri 02:00`, `*-*-* 04:30:00`) evaluate
  in the host's local timezone unless suffixed `UTC`; DST transitions
  follow the documented rules (a time inside the spring-forward gap
  fires at the gap's end; a repeated fall-back time fires once).
  Units whose schedule is a contract name the timezone in a comment
  (`# 02:30 America/Los_Angeles`) and in the expression where the
  syntax allows. `systemd-analyze calendar` normalizes and test-fires
  an expression without enabling anything — run it.
- **`Persistent=` decides the downtime semantics**: with it, a timer
  whose elapse passed while the host (or user manager) was off fires
  immediately at next start, and the last-trigger timestamp is kept
  on disk under the unit's state paths; without it, the elapse is
  simply gone. For catch-up work (backups, updates), `Persistent=yes`
  is the contract; for work that must never bunch up (metrics
  sampling), `no` plus `RandomizedDelaySec=` is.
- **`RandomizedDelaySec=`** spreads a fleet's identical schedules over
  the window — determinism of *load*, deliberately bought with
  nondeterminism of *instant*. Default is 0 (off); on hosts running
  many same-schedule timers it is a sized decision, not a garnish.
  (New in 262: `RestartRandomizedDelaySec=` applies the same idea to
  restart storms after a shared failure. [S6])

---

## 21. Concurrency and Parallel Activation

- The manager activates units **in parallel** wherever the declared
  graph allows; boot and transaction time are spent on the critical
  path only (§16). Any concurrency the *workload* needs beyond that
  is the program's own threading — the unit's job is to bound it
  (`TasksMax=`, §5).
- **One unit, one activation.** Starting an already-active unit is a
  coalesced no-op: a timer that elapses while its service is still
  running does not queue a second copy. For `oneshot` jobs that must
  never overlap *themselves*, that is the guarantee; for jobs that
  must never overlap a *sibling* (two backup units sharing a target),
  the guarantee does not exist — the program takes a lock
  (`flock` on a runtime path, or its own lockfile discipline) and the
  unit names that fact, because the next maintainer will assume the
  manager handled it.
- **Slices bound classes of work** (§13): a slice's ceiling is the
  concurrency budget for everything inside it. systemd 262 adds
  `ActivatingConcurrencyMax=` on slices — a cap on how many units in
  the slice may be *activating* at once, queueing the rest — for the
  thundering-herd shape this estate's timer fleets can produce. [S6]
- **Restart storms are a concurrency event**: N units sharing a
  failed dependency restart together; `RestartSec=` jitter
  (`RestartRandomizedDelaySec=`, 262) and staggered timer delays
  (§17) are the deliberate desynchronization tools.
- Socket activation is the concurrency-friendly shape for services:
  the manager listens from boot, queues connections in the socket
  backlog, and starts the program on demand — no readiness race, no
  idle process, and `Accept=` per-connection instances only when the
  program is genuinely per-connection stateless.

---

## 22. Naming

- **Unit names** are lowercase kebab-case matching the program or job:
  `vongola.service`, `light-show-volume-watcher.service`,
  `aur-batch.timer`. The name is the handle in every journal line,
  alert, and runbook; a name that needs the `Description=` to decode
  has failed.
- Timers, sockets, and path units share the stem of the unit they
  activate (`aur-batch.timer` → `aur-batch.service`); a differing
  stem requires the explicit `Unit=` directive and a reason.
- **Instance stems** end in `@` (`backup@.service`); instance strings
  are short, lowercase, and meaningful (`daily`, `home`, `edge`).
- **Drop-in files** are named for ordering and purpose:
  `10-hardening.conf`, `20-resources.conf`, `50-local.conf` — the
  lexical order is the application order (§13), so the number is a
  claim about precedence, and the name says what the file is for
  before it is opened.
- `Description=` is a sentence fragment naming service + job
  ("Vongola — TLS edge proxy for qompass.ai"), not the unit name
  restated and not marketing copy.
- Host-specific units carry the host role, not the hostname, in the
  name where the same unit ships to several hosts — the role survives
  a rename; the hostname does not.

---

## 23. Formatting

There is **no canonical systemd unit formatter** — no equivalent of
`gofmt` or `ruff format` ships with systemd or has estate-wide
standing, and this guide does not invent one. The same honesty
applies to debugging: no DAP adapter exists for unit files, and this
guide does not invent one either — diagnosis runs through
`systemd-analyze` and the journal (§27). What exists is
verification (`systemd-analyze verify`, §28) plus house conventions,
applied consistently:

- One directive per line; no trailing whitespace; file ends with a
  newline.
- Section order `[Unit]`, type section, `[Install]` (§3); blank line
  between sections; none within.
- Directives alphabetized within a section except where order is
  semantics (dependency sequences as authored, `Exec*` in run order).
- Continuation lines (trailing `\`) indented and rare.
- Values unquoted unless the value contains spaces or `#`/`;`
  characters that the parser would treat as comments; comments are
  full-line `#` (or `;`) — trailing comments after a value are a
  parsing hazard in reviewers' mental models even where the grammar
  allows them.
- Time and size values always suffixed (§9); booleans spelled
  `yes`/`no` consistently (§8).
- In the editor (diver's `systemd_ls`), diagnostics and directive
  completion assist, but formatting stays a reviewed diff discipline:
  a change that rewraps lines it did not mean to touch is rejected
  like any other unrequested churn.

---

## 24. Comments and Documentation

- `Documentation=` carries the pointers a 3 a.m. reader needs:
  `man:systemd.service(5)`-style URIs and the project's own page.
  It is displayed by `systemctl status` and help tooling — write it
  for that moment.
- Comments explain **why**, and in unit files the canonical why is a
  *weakening*: every sandbox directive left off or loosened (§26),
  every capability granted, every writable path, every `+`-prefixed
  command, every non-default kill or timeout carries a comment naming
  the workload fact that forces it. A reviewer should be able to
  audit the unit's risk from its comments alone.
- Drop-ins open with an ownership header: what this file changes,
  who owns it, when, and the ticket/runbook it answers to. Vendor
  units carry no such header — that absence is how you know you are
  reading the vendor's contract, not yours.
- `ExecStartPre=` checks and unusual `Type=` choices get one line
  each: the contract they enforce (§4, §6).
- Comments are kept true by the same reload discipline as code
  (§11): a comment describing behavior the unit no longer has is a
  defect of the same class as a wrong directive.

---

## 25. Dependencies

Two dependency systems meet in a unit file, and both are declared
deliberately:

- **Unit dependencies** (§6): `Wants=` by default; `Requires=`,
  `Requisite=`, `BindsTo=`, `PartOf=` for couplings that must share
  fate, each with its reason. Ordering is declared alongside
  (`After=`/`Before=`), remembering `After=network.target` means "the
  network management stack started," not "the network works" — the
  honest dependency for the latter is `network-online.target` (with
  its own enabler, e.g. `systemd-networkd-wait-online` or the
  NetworkManager equivalent, actually enabled on the host) or, for a
  listener, no dependency at all: bind the socket and let the kernel
  queue.
- **External dependencies**: the binary, its config, its data. The
  unit assumes the package/host facts it needs (a systemd version
  floor for a directive, a kernel feature for a sandbox layer, a
  filesystem with project quotas for §15) and records them where a
  deployer will see them: in the unit's comments and the project's
  packaging/runbook. systemd has no version-constraint directive for
  its own features — the recorded floor plus `systemd-analyze
  verify` on the target *is* the check.
- Runtime library/tool dependencies of the *program* are the
  program's packaging problem; a unit never papers over a missing
  dependency with an `ExecStartPre=` that installs things.
