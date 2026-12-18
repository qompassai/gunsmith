#!/usr/bin/env python3
"""Check built Python packages before anyone uploads them. Opens the archives; installs and runs nothing."""
import argparse
import base64
import csv
import email
import hashlib
import io
import pathlib
import re
import sys
import tarfile
import tomllib
import zipfile

ARCHIVE_CAP = 256 * 1024 * 1024
FILE_CAP = 10_000
EXACT = re.compile(r"[A-Za-z0-9._-]+(?:\[[^\]]*\])?\s*==\s*[^,*\s]+")
BOUNDED = re.compile(r"[A-Za-z0-9._-]+(?:\[[^\]]*\])?\s*(?:>=|==|~=)\s*\d")
SECRET = re.compile(r"(?:^|/)(?:\.env[^/]*|\.netrc|\.pypirc|id_[a-z0-9]+|[^/]*\.(?:pem|key|p12|kdbx))$", re.I)
PRIVATE = re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----")
STRAY = re.compile(r"(?:^|/)(?:\.git|\.venv|__pycache__|node_modules|\.mypy_cache|\.ruff_cache)(?:/|$)|\.pyc$")


def wheel_files(path):
    with zipfile.ZipFile(path) as z:
        items = [i for i in z.infolist() if not i.is_dir()]
        if len(items) > FILE_CAP or sum(i.file_size for i in items) > ARCHIVE_CAP:
            raise ValueError(f"{path.name} is too large to check")
        return {i.filename: z.read(i) for i in items}


def sdist_files(path, problems):
    files, total = {}, 0
    with tarfile.open(path, "r:gz") as tar:
        for count, item in enumerate(tar):
            total += item.size
            if count > FILE_CAP or total > ARCHIVE_CAP:
                raise ValueError(f"{path.name} is too large to check")
            if item.isfile():
                files[item.name] = tar.extractfile(item).read()
            elif not item.isdir():
                problems.append(f"{path.name}: {item.name} is a link or a device")
    return files


def check_record(wheel, files, problems):
    name = next((n for n in files if n.endswith(".dist-info/RECORD")), None)
    if name is None:
        problems.append(f"{wheel}: no RECORD")
        return
    listed = {}
    for path, digest, _ in csv.reader(io.StringIO(files[name].decode())):
        listed[path] = digest
    for path, data in files.items():
        want = "sha256=" + base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode()
        if path != name and listed.get(path) != want:
            problems.append(f"{wheel}: {path} does not match RECORD")
    for path in listed.keys() - files.keys():
        problems.append(f"{wheel}: RECORD lists {path}, which is missing")


def check(root):
    problems = []
    config = tomllib.loads((root / "pyproject.toml").read_text(encoding="utf-8"))
    project = config["project"]
    name, version = re.sub(r"[-_.]+", "_", project["name"]).lower(), project.get("version")
    if version is None:
        raise ValueError("this check needs a version written in pyproject.toml")
    for need in config.get("build-system", {}).get("requires", []) or [""]:
        if not EXACT.fullmatch(need.split(";")[0].strip()):
            problems.append(f"pyproject: build requirement {need!r} is not an exact version")
    groups = [project.get("dependencies", []), *project.get("optional-dependencies", {}).values()]
    for need in (n for g in groups for n in g):
        if "@" in need:
            problems.append(f"pyproject: {need!r} points at an address, which PyPI refuses")
        elif not BOUNDED.match(need):
            problems.append(f"pyproject: {need!r} states no oldest version")
    for field in ("requires-python", "license", "readme", "description"):
        if not project.get(field):
            problems.append(f"pyproject: {field} is missing")

    dist = root / "dist"
    wheels, sdists = sorted(dist.glob("*.whl")), sorted(dist.glob("*.tar.gz"))
    if not wheels or len(sdists) != 1:
        raise ValueError(f"dist holds {len(wheels)} wheels and {len(sdists)} source archives: expected at least one and exactly one")
    source = sdist_files(sdists[0], problems)
    if sdists[0].name != f"{name}-{version}.tar.gz":
        problems.append(f"{sdists[0].name}: not the version in pyproject.toml")
    contents = {sdists[0].name: source}
    for path in wheels:
        files = contents[path.name] = wheel_files(path)
        if not path.name.startswith(f"{name}-{version}-"):
            problems.append(f"{path.name}: not the version in pyproject.toml")
        check_record(path.name, files, problems)
        meta = next((v for k, v in files.items() if k.endswith(".dist-info/METADATA")), b"")
        if email.message_from_bytes(meta)["Version"] != version:
            problems.append(f"{path.name}: METADATA states another version")
        if not any(".dist-info/licenses/" in n for n in files):
            problems.append(f"{path.name}: no licence text")
        shipped = {hashlib.sha256(v).digest() for v in source.values()}
        for n, data in files.items():
            if n.endswith((".py", ".pyi")) and hashlib.sha256(data).digest() not in shipped:
                problems.append(f"{path.name}: {n} is not in the source archive")
    for archive, files in contents.items():
        for n, data in files.items():
            if SECRET.search(n) or PRIVATE.search(data):
                problems.append(f"{archive}: {n} looks like a secret")
            if STRAY.search(n):
                problems.append(f"{archive}: {n} does not belong in a release")
            if n.startswith("/") or ".." in n.split("/"):
                problems.append(f"{archive}: {n} points outside the package")
    return problems, sum(map(len, contents.values()))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=pathlib.Path, help="the folder that holds pyproject.toml and dist/")
    args = parser.parse_args()
    try:
        problems, count = check(args.root)
    except (OSError, ValueError, KeyError, tarfile.TarError, zipfile.BadZipFile) as error:
        print(f"cannot check: {type(error).__name__}: {error}", file=sys.stderr)
        return 2
    print("\n".join(problems + [f"{'FAIL' if problems else 'PASS'}: {count} files, {len(problems)} problems"]))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
