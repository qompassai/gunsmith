# Sandbox and Filesystem Detail

Detail for `TIGER_STYLE_SYSTEMD.md` §§19 and 26. Open when applying or weakening the sandbox
checklist, choosing filesystem directives, or judging a `systemd-analyze security` result.

## 19. Filesystem Safety

The unit-level filesystem contract, mechanism by mechanism (versions
and full semantics in `man systemd.exec`; checklist form in §26):

- `ProtectSystem=` — `true` mounts `/usr` and the boot loader
  directories read-only; `full` adds `/etc`; `strict` mounts the
  *entire hierarchy* read-only except the API filesystems (`/dev`,
  `/proc`, `/sys`, handled by their own directives). Directory
  directives (§14) punch their own holes automatically; everything
  else writable needs a named `ReadWritePaths=`. `strict` is the
  estate default for long-running services (v214+). [S1]
- `ProtectHome=` — `true` makes `/home`, `/root`, `/run/user`
  inaccessible and empty; `read-only` and `tmpfs` are the weaker
  variants. Default for anything that is not a user-data service
  (v214+; system services, or user services with `PrivateUsers=`). [S1]
- `ReadWritePaths=`, `ReadOnlyPaths=`, `InaccessiblePaths=` — the
  scalpel set inside the mount namespace systemd builds for the unit.
  Paths are resolved on the host before the namespace is built;
  a `-` prefix tolerates a missing path. Lists are decisions: every
  writable path is a place the service may damage, and the review
  reads them that way.
- `PrivateTmp=` gives the unit its own `/tmp` and `/var/tmp`,
  invisible to other units and the host — with `ProtectSystem=strict`
  they remain writable. The failure mode is cooperative: two units
  that exchange files through `/tmp` stop seeing each other's files
  the day one of them enables it. Name such couplings before enabling.
- `TemporaryFileSystem=` mounts a fresh tmpfs over a path (optionally
  `:ro` or with `ReadOnlyPaths=` re-exposing pieces) — the tool for
  "the program insists on writing somewhere it should not own".
- `UMask=` (default `0022`) sets the creation mode for everything the
  service writes; state that is not world-readable starts with
  `UMask=0077` and a directory mode to match.
- `RootDirectory=`/`RootImage=` run the unit inside a different root
  filesystem entirely — the strong end of this section, with the
  directory directives bind-mounted in from the host. Powerful, and
  a deployment commitment; reach for it deliberately, not as
  checklist garnish.
- Path normalization is not authorization, here as everywhere:
  symlinks inside `ReadWritePaths=` targets are resolved by the
  kernel at access time, so a writable directory that untrusted input
  can plant symlinks in is a writable path to wherever they point.
  Prefer manager-created directories (§14) over shared drop targets.


---

## 26. Language-Specific Engineering

This is the section the estate's security posture lives in: the
sandboxing checklist, treated as engineering — each directive with
its mechanism, what it costs, and what breaks. The workflow is fixed:
start from the full block, remove only what the workload provably
cannot run with, and record each removal in the unit (§24).
`systemd-analyze security <unit>` scores the result; it is the gate,
not the goal — its exposure figure is a weighted checklist heuristic
(0.0 is the floor of the scale it reports, "OK" territory is commonly
taken as the low single digits), useful precisely because it is
*measured and comparable across units*, not because a number proves
a sandbox sound. The offline form audits files without a running
manager — `systemd-analyze security --offline=yes --threshold=<n>
<file>` exits non-zero above the threshold, which is what CI and this
guide's recipes use (v250+). [S3]

### The checklist

| Directive | Mechanism | Watch for |
| --- | --- | --- |
| `User=` / `DynamicUser=` | Dedicated user, or a transient UID/GID allocated per activation with a matching group; dynamic users imply `RemoveIPC=`, `ProtectSystem=strict`-ish defaults and private state dirs. | Dynamic UIDs are recycled; anything keyed to a stable UID (file ownership outside the managed dirs, sudo rules) breaks. No login shell, no home. |
| `NoNewPrivileges=yes` | Sets the kernel `no_new_privs` bit: the process and children can never gain privileges via setuid/file caps. | Breaks programs that legitimately re-exec setuid helpers (some `su`/`sudo` wrappers, certain mail and auth flows). |
| `CapabilityBoundingSet=` | Drops capabilities from the bounding set (start from empty; add back one by one, e.g. `CAP_NET_BIND_SERVICE` for a low port — though socket activation usually removes even that need). | A bounding set is a ceiling: `AmbientCapabilities=` is the deliberate exception mechanism, not a shortcut. Root with an empty bounding set is not root as the program expects it. |
| `PrivateDevices=yes` | Private `/dev` with only pseudo-devices (null, zero, random, …); real device nodes vanish. | Hardware-touching daemons (GPU, serial, tuners) need `DeviceAllow=` exceptions — each one is a named decision. |
| `PrivateNetwork=yes` | New network namespace, loopback only. | Also severs abstract `AF_UNIX` IPC; combine with socket activation or `JoinsNamespaceOf=` deliberately. |
| `ProtectSystem=strict` | Whole hierarchy read-only except API filesystems (§19). | Writes anywhere outside the directory directives fail — pidfiles, caches, and lockfiles included. The usual fix is the right directory directive, not a looser value. |
| `ProtectHome=yes` | `/home`, `/root`, `/run/user` inaccessible (§19). | Programs that read user dotfiles for config belong on `ConfigurationDirectory=` instead. |
| `PrivateTmp=yes` | Unit-private `/tmp` + `/var/tmp` (§19). | Cross-unit `/tmp` file exchange silently stops working. |
| `ProtectKernelTunables=yes` | `/proc/sys`, `/sys` read-only; many tunables unreachable. | Programs that self-tune sysctls must be retuned from outside. |
| `ProtectKernelModules=yes` | Module loading syscalls blocked. | Nothing legitimate in a service loads modules at runtime in this estate. |
| `ProtectKernelLogs=yes` | No access to the kernel log ring buffer (`dmesg`). | Only log-shipping daemons ever noticed, and they read the journal instead. |
| `ProtectControlGroups=yes` | `/sys/fs/cgroup` read-only: the unit cannot move or resize cgroups. | Container runtimes and supervisors-that-manage-children are the rare legitimate exception — and they get their own threat model, not a casual exception. |
| `ProtectClock=yes` | Cannot set system clock or change time zone state. | Time-sync daemons are the exception, by job. |
| `ProtectHostname=yes` | Cannot change hostname (UTS namespace pinned). | Rarely breaks anything; containers that self-name are the exception. |
| `ProtectProc=invisible` + `ProcSubset=pid` | Hides other users' processes and most of `/proc` beyond PID data. | Programs that introspect the whole process table (monitoring agents) are scoped exceptions. |
| `LockPersonality=yes` | `personality(2)` locked: no ABI personality changes. | Breaks a few legacy/emulation workloads; nothing modern. |
| `MemoryDenyWriteExecute=yes` | W^X enforced via seccomp/mmap protections: no writable+executable pages, no executable stacks. | **Blocks JIT runtimes** (JVMs, Node with some native paths, .NET, LuaJIT-style engines) and `libffi` trampolines in some builds. The highest-breakage row in the table: pilot per service, never blanket-enable blind. |
| `RestrictRealtime=yes` | Real-time scheduling syscalls denied. | Audio/low-latency daemons are the scoped exception. |
| `RestrictSUIDSGID=yes` | Programs in the unit cannot create setuid/setgid files. | Installers and package managers only; services never. |
| `RemoveIPC=yes` | SysV/POSIX IPC objects of the unit's user destroyed at stop (implied by `DynamicUser=`). | Shared-memory arrangements between *different* units of the same user die at either unit's stop — name the coupling. |
| `SystemCallFilter=` | Seccomp allowlist (e.g. `@system-service`) plus `SystemCallErrorNumber=EPERM` so denied calls fail cleanly instead of killing the process. | The wrong set is a runtime landmine under an unusual code path; test the service's real operations (§28), and remember `@system-service` still assumes a conventional daemon. |
| `RestrictAddressFamilies=` | Seccomp on socket families: the exact list the service needs (`AF_INET AF_INET6 AF_UNIX`, plus `AF_NETLINK` if it resolves names or queries routes). | Omitting `AF_NETLINK` breaks name resolution on some stacks; omitting `AF_UNIX` breaks local IPC and journal logging paths. |
| `RestrictNamespaces=` | Denies creating namespace types the unit does not need (e.g. `~user net` — all but those). | Container/userns-based sandboxes inside the service need their types back, individually. |
| `UMask=0077` | Files created mode-restricted by default (§19). | Programs that deliberately publish files set their own modes. |

### Interactions and judgement calls

- Directives **compose**: `ProtectSystem=strict` + the directory
  directives is the standard shape precisely because the manager
  exempts the managed directories from the read-only mount — state
  gets exactly one writable home, owned and lifetime-managed (§14).
- `PrivateUsers=` (user-namespace remapping) strengthens several rows
  and is what makes filesystem sandboxing available to *user* units at
  all (§2); it can break setuid helpers and some NSS setups inside
  the unit. On system units it is a strong default with a test, not
  an untested reflex.
- Root is not exempt: a root service with an empty
  `CapabilityBoundingSet=`, `NoNewPrivileges=`, and `strict` is a
  meaningfully confined program; an unprivileged service with none of
  the checklist is a meaningfully exposed one. Identity and sandbox
  are separate axes — set both.
- `systemd-analyze security` weights what it can see. It cannot see a
  writable path into a trusted directory (§19's symlink caution), a
  secret in `Environment=`'s blast radius (§18), or a program that is
  itself a shell for untrusted input. The checklist is necessary;
  the review is what makes it sufficient.
