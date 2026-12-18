#!/usr/bin/env python3
"""Compare the flake.lock files of many repositories and order a shared input bump.

Reads lock files and .git/config as data. Never runs Nix, git or the network.
Exit status: 0 nothing to do, 1 drift or work found, 2 the input is unusable.
"""

import argparse
import collections
import json
import pathlib
import re
import sys

MAX_LOCKS = 5000
MAX_LOCK_BYTES = 4 << 20
SKIP = {"node_modules", "target", ".git", "result", ".direnv"}


class Unusable(Exception):
    """The files do not support an answer, so none is given."""


def find_locks(roots):
    """Every flake.lock under the roots, without following links."""
    found = set()
    for root in roots:
        root = pathlib.Path(root)
        if not root.is_dir():
            raise Unusable(f"not a folder: {root}")
        for folder, names, files in root.walk(follow_symlinks=False):
            names[:] = [n for n in names if n not in SKIP]
            path = folder / "flake.lock"
            if "flake.lock" in files and not path.is_symlink():
                found.add(path)
            if len(found) > MAX_LOCKS:
                raise Unusable(f"more than {MAX_LOCKS} lock files; name a smaller folder")
    if not found:
        raise Unusable("no flake.lock found")
    return sorted(found)


def source_of(locked):
    """'owner/repo' for a locked input, or None when it is not a hosted repository."""
    if locked.get("owner") and locked.get("repo"):
        return f"{locked['owner']}/{locked['repo']}".lower()
    match = re.search(r"(?:/|:)(?P<owner>[^/:]+)/(?P<repo>[^/:]+?)(?:\.git)?/?$", locked.get("url", ""))
    return f"{match['owner']}/{match['repo']}".lower() if match else None


def read_lock(path):
    """{source: {"revs": set, "direct": [input names]}} for one lock file."""
    if path.stat().st_size > MAX_LOCK_BYTES:
        raise Unusable(f"{path}: larger than {MAX_LOCK_BYTES} bytes")
    try:
        lock = json.loads(path.read_text(encoding="utf-8"))
        if lock["version"] != 7:
            raise Unusable(f"{path}: lock version {lock['version']}, this reads version 7")
        nodes, root = lock["nodes"], lock["nodes"][lock["root"]]
        inputs = {}
        for key, node in nodes.items():
            locked = node.get("locked") or {}
            source = source_of(locked)
            if source and locked.get("rev"):
                entry = inputs.setdefault(source, {"revs": set(), "direct": []})
                entry["revs"].add(locked["rev"])
                entry["direct"] += [n for n, t in (root.get("inputs") or {}).items() if t == key]
    except (ValueError, KeyError, TypeError, AttributeError) as error:
        raise Unusable(f"{path}: not a readable lock file ({error!r})") from error
    return inputs


def own_name(path):
    """'owner/repo' of the repository holding this lock, from its origin, or None."""
    for folder in path.parents:
        config = folder / ".git" / "config"
        if config.is_file():
            origin = False
            for line in config.read_text(errors="replace").splitlines():
                if line.startswith("["):
                    origin = line.strip() == '[remote "origin"]'
                elif origin and line.split("=")[0].strip() == "url":
                    return source_of({"url": line.partition("=")[2].strip()})
            return None
    return None


def report_pins(locks, source, pin):
    """Print who locks which revision of one source. True when every lock agrees."""
    by_rev = collections.defaultdict(list)
    for path, inputs in locks.items():
        for rev in inputs.get(source, {"revs": ()})["revs"]:
            by_rev[rev].append(path)
    if not by_rev:
        raise Unusable(f"no lock names {source}")
    for rev, paths in sorted(by_rev.items(), key=lambda kv: (-len(kv[1]), kv[0])):
        print(f"{rev[:12]}  {len(paths):4} locks{'  <- the pin' if rev == pin else ''}")
        if rev != pin and (pin or len(by_rev) > 1):
            for path in paths[:10]:
                print(f"    {path.parent}")
            if len(paths) > 10:
                print(f"    and {len(paths) - 10} more")
    return set(by_rev) == {pin} if pin else len(by_rev) == 1


def plan(locks, source, rev):
    """Waves of folders to bump so that each wave only needs earlier ones."""
    owner = {}
    for path in locks:
        name = own_name(path)
        if name:
            owner.setdefault(name, set()).add(path)
    stale = {p for p, inputs in locks.items() if inputs.get(source, {"revs": {rev}})["revs"] - {rev}}
    # A lock that takes the source through another repository waits for that repository.
    waits = {}
    for path in stale:
        ups = {up for name, entry in locks[path].items() if entry["direct"] for up in owner.get(name, ())}
        waits[path] = (ups & stale) - {path}
    waves, left = [], set(stale)
    while left:
        ready = {p for p in left if not waits[p] & left}
        if not ready:
            raise Unusable("these repositories lock each other in a circle: " + ", ".join(sorted(str(p.parent) for p in left)))
        waves.append(sorted(ready))
        left -= ready
    return waves


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest="command", required=True)
    for name, text in (("pins", "who locks which revision"), ("plan", "the order for a bump")):
        cmd = sub.add_parser(name, help=text)
        cmd.add_argument("--source", default="nixos/nixpkgs", help="owner/repo (default: %(default)s)")
        cmd.add_argument("--rev", required=name == "plan", help="the full 40-character revision wanted")
        cmd.add_argument("roots", nargs="+")
    args = parser.parse_args(argv)
    try:
        if args.rev and not re.fullmatch(r"[0-9a-f]{40}", args.rev):
            raise Unusable("--rev must be the full 40-character revision, never a branch")
        source = args.source.lower()
        locks = {path: read_lock(path) for path in find_locks(args.roots)}
        if args.command == "pins":
            return 0 if report_pins(locks, source, args.rev) else 1
        if not any(source in inputs for inputs in locks.values()):
            raise Unusable(f"no lock names {source}")
        waves = plan(locks, source, args.rev)
        for number, wave in enumerate(waves, 1):
            print(f"wave {number}")
            for path in wave:
                direct = locks[path][source]["direct"]
                through = sorted(n for n, e in locks[path].items() if e["direct"] and n != source)
                how = f"nix flake update {' '.join(sorted(direct))}" if direct else f"comes through {', '.join(through) or 'another input'}"
                print(f"    {path.parent}: {how}")
        print(f"{sum(map(len, waves))} to bump, {len(locks)} locks read")
        return 1 if waves else 0
    except Unusable as error:
        print(f"unusable: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
