#!/usr/bin/env python3
"""Check a Cargo workspace against the estate's manifest standard. Reads files only; runs nothing."""
import argparse
import json
import pathlib
import re
import sys
import tomllib

FILE_CAP = 8 * 1024 * 1024
MEMBER_CAP = 512
EXACT = re.compile(r"=\s?\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?")
FULL = re.compile(r"\^?\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?")
REV = re.compile(r"[0-9a-f]{40}")
CHANNEL = re.compile(r"\d+\.\d+\.\d+|nightly-\d{4}-\d{2}-\d{2}")
PROFILE_KEYS = ("opt-level", "debug", "strip", "overflow-checks", "panic", "lto", "codegen-units", "incremental")
TABLES = ("dependencies", "dev-dependencies", "build-dependencies")


def load(path):
    if path.stat().st_size > FILE_CAP:
        raise ValueError(f"{path}: over {FILE_CAP} bytes")
    return tomllib.loads(path.read_text(encoding="utf-8"))


def inherited(package, shared, key):
    value = package.get(key)
    return shared.get(key) if isinstance(value, dict) and value.get("workspace") is True else value


def dependency_tables(manifest):
    for table in TABLES:
        yield table, manifest.get(table, {})
    for target, body in manifest.get("target", {}).items():
        for table in TABLES:
            yield f"target.{target}.{table}", body.get(table, {})


def level(value):
    return value.get("level") if isinstance(value, dict) else value


def check_dependency(where, name, spec, published, report):
    spec = {"version": spec} if isinstance(spec, str) else spec
    if spec.get("workspace") is True:
        return
    if "git" in spec:
        if not REV.fullmatch(str(spec.get("rev", ""))):
            report("DEP-GIT", where, f"{name}: a Git source needs a full 40-character rev")
        return
    version = spec.get("version")
    if version is None:
        if "path" not in spec:
            report("DEP-VERSION", where, f"{name}: no version")
    elif "path" in spec or EXACT.fullmatch(version):
        return
    elif not (published and FULL.fullmatch(version)):
        wanted = "a full version such as 1.2.3 or =1.2.3" if published else "an exact version such as =1.2.3"
        report("DEP-VERSION", where, f"{name}: {version!r} is not {wanted}")


def check_lints(where, lints, report):
    rust, cargo = lints.get("rust", {}), lints.get("cargo", {})
    if level(rust.get("warnings")) not in ("deny", "forbid"):
        report("LINT-WARNINGS", where, "rust.warnings is not denied")
    if level(rust.get("unsafe_code")) != "forbid":
        if level(rust.get("unsafe_code")) != "deny" or level(rust.get("unsafe_op_in_unsafe_fn")) != "deny" \
                or level(lints.get("clippy", {}).get("undocumented_unsafe_blocks")) != "deny":
            report("LINT-UNSAFE", where, "forbid unsafe_code, or deny it together with unsafe_op_in_unsafe_fn "
                   "and clippy undocumented_unsafe_blocks")
    if level(cargo.get("unused_dependencies")) != "deny":
        report("LINT-UNUSED", where, "cargo.unused_dependencies is not denied")


def check_lock(root, report):
    path = root / "Cargo.lock"
    if not path.is_file():
        report("LOCK-MISSING", "Cargo.lock", "no lockfile")
        return
    for package in load(path).get("package", []):
        source, label = package.get("source"), f"{package['name']} {package['version']}"
        if source is None:
            continue
        if source.startswith("git+"):
            if not REV.search(source.rpartition("#")[2]):
                report("LOCK-GIT", "Cargo.lock", f"{label}: Git source without a commit")
        elif not package.get("checksum"):
            report("LOCK-CHECKSUM", "Cargo.lock", f"{label}: no checksum")


def member_paths(root, workspace):
    found, excluded = set(), {(root / e).resolve() for e in workspace.get("exclude", [])}
    for pattern in workspace.get("members", []):
        hits = [p for p in root.glob(pattern) if (p / "Cargo.toml").is_file()] if pattern != "." else [root]
        if not hits and "*" not in pattern:
            raise ValueError(f"member {pattern} has no Cargo.toml")
        found.update(p.resolve() for p in hits)
    found -= excluded
    if len(found) > MEMBER_CAP:
        raise ValueError(f"more than {MEMBER_CAP} members")
    if any(not p.is_relative_to(root) for p in found):
        raise ValueError("a member lies outside the workspace")
    return sorted(found)


def check(root):
    problems = []

    def report(code, where, text):
        problems.append({"code": code, "where": where, "text": text})

    top = load(root / "Cargo.toml")
    workspace = top.get("workspace")
    shared = (workspace or {}).get("package", {})
    members = [m for m in member_paths(root, workspace or {}) if m != root]
    manifests = [("Cargo.toml", root, top)] if "package" in top else []
    manifests += [(str(m.relative_to(root) / "Cargo.toml"), m, load(m / "Cargo.toml")) for m in members]
    if not manifests:
        raise ValueError("no package to check")
    if "package" not in top and (workspace or {}).get("resolver") != "3":
        report("RESOLVER", "Cargo.toml", 'a workspace without a root package must set resolver = "3"')

    published_any = False
    for where, folder, manifest in manifests:
        package = manifest["package"]
        publish = inherited(package, shared, "publish")
        published = publish is not False and publish != []
        published_any |= published
        if publish is None or publish is True:
            report("PUBLISH", where, "publish is not stated: use false or a list of registries")
        if inherited(package, shared, "edition") != "2024":
            report("EDITION", where, 'edition is not "2024"')
        if not FULL.fullmatch(str(inherited(package, shared, "rust-version") or "")):
            report("RUST-VERSION", where, "rust-version is not a full release such as 1.100.1")
        build = package.get("build")
        if build is None:
            report("BUILD-SCRIPT", where, "build is not stated: use false or the path of a reviewed script")
        elif build is not False and not (folder / str(build)).is_file():
            report("BUILD-SCRIPT", where, f"build script {build} does not exist")
        lints = manifest.get("lints", {})
        if lints.get("workspace") is True:
            lints = (workspace or {}).get("lints", {})
        check_lints(where, lints, report)
        for table, deps in dependency_tables(manifest):
            for name, spec in deps.items():
                check_dependency(f"{where} [{table}]", name, spec, published, report)
        if folder != root and "profile" in manifest:
            report("PROFILE", where, "Cargo ignores a profile in a member: move it to the root")
    for name, spec in (workspace or {}).get("dependencies", {}).items():
        check_dependency("Cargo.toml [workspace.dependencies]", name, spec, published_any, report)
    for source, deps in top.get("patch", {}).items():
        for name, spec in deps.items():
            check_dependency(f"Cargo.toml [patch.{source}]", name, spec, False, report)

    release = top.get("profile", {}).get("release", {})
    for key in PROFILE_KEYS:
        if key not in release:
            report("PROFILE", "Cargo.toml", f"profile.release does not state {key}")
    for name, profile in top.get("profile", {}).items():
        if profile.get("overflow-checks") is False or (name == "release" and release.get("overflow-checks") is not True):
            report("OVERFLOW", "Cargo.toml", f"profile.{name} leaves integer overflow unchecked")
    toolchain = root / "rust-toolchain.toml"
    channel = load(toolchain).get("toolchain", {}).get("channel", "") if toolchain.is_file() else ""
    if not CHANNEL.fullmatch(channel):
        report("TOOLCHAIN", "rust-toolchain.toml", "no exact channel such as 1.100.1 or nightly-2026-12-08")
    check_lock(root, report)
    return {"format": "cargo-manifest-check/1", "packages": len(manifests), "problems": problems}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=pathlib.Path, help="the folder that holds the workspace Cargo.toml")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    try:
        result = check(args.root.resolve(strict=True))
    except (OSError, ValueError, KeyError, AttributeError, TypeError) as error:
        print(f"cannot check: {type(error).__name__}: {error}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(result, indent=2))
    else:
        for p in result["problems"]:
            print(f"{p['code']:<14} {p['where']}: {p['text']}")
        print(f"{'FAIL' if result['problems'] else 'PASS'}: {result['packages']} packages, {len(result['problems'])} problems")
    return 1 if result["problems"] else 0


if __name__ == "__main__":
    sys.exit(main())
