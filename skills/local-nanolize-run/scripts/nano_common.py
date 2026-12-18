"""Shared machinery for the nano-freeze/1 toolset.

Stdlib only, deterministic: every count in this toolset is produced by
code (hash, parser, tokeniser), never by a model's tally — the estate
verifier clause applied to the toolset itself.

Check-suite contract (see SKILL.md): a target tree carries a checks
directory (default ``checks/``) of Python ``unittest`` files
(``test_*.py``); the code under test is importable from the tree root.
The runner is ``python -m unittest discover`` in verbose mode; test
ids are recorded exactly as the runner prints them.
"""

import hashlib
import json
import os
import re
import shutil
import subprocess
import sys

EXCLUDE_DIRS = {".git", "__pycache__", ".nano-freeze", "node_modules"}
SOURCE_EXTS = {
    ".py", ".rs", ".js", ".ts", ".lua", ".c", ".h", ".cpp", ".hpp",
    ".go", ".java", ".toml", ".yaml", ".yml", ".json", ".cfg", ".ini",
}

_TEST_LINE = re.compile(
    r"^(\S+) \(([^)]+)\) \.\.\. (ok|FAIL|ERROR|skipped\b.*)$")
_TEST_HEAD = re.compile(r"^(\S+) \(([^)]+)\)$")
_RESULT_TAIL = re.compile(r"\.\.\. (ok|FAIL|ERROR|skipped\b.*)$")
_RAN = re.compile(r"^Ran (\d+) tests? in ", re.M)
_TOKEN = re.compile(r"[A-Za-z_][A-Za-z0-9_]*|[0-9]+(?:\.[0-9]+)?|[^\sA-Za-z0-9_]")


def sha256_bytes(data):
    return hashlib.sha256(data).hexdigest()


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def tree_files(root):
    """All files under root as sorted relative paths, artefacts excluded."""
    out = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in EXCLUDE_DIRS)
        for name in sorted(filenames):
            if name.endswith(".pyc"):
                continue
            out.append(os.path.relpath(os.path.join(dirpath, name), root))
    return sorted(out)


def hash_tree(root, relpaths=None):
    """Per-file sha256 plus one combined hash over (relpath, hash) pairs."""
    if relpaths is None:
        relpaths = tree_files(root)
    per_file = {}
    combined = hashlib.sha256()
    for rel in relpaths:
        digest = sha256_file(os.path.join(root, rel))
        per_file[rel] = digest
        combined.update(rel.encode())
        combined.update(b"\0")
        combined.update(digest.encode())
        combined.update(b"\n")
    return per_file, combined.hexdigest()


def copy_tree(src, dst):
    shutil.copytree(src, dst, ignore=shutil.ignore_patterns(
        ".git", "__pycache__", "*.pyc", ".nano-freeze"))


def load_capabilities(path):
    with open(path, "r", encoding="utf-8") as fh:
        data = json.load(fh)
    caps = data.get("capabilities")
    if not isinstance(caps, list) or not caps:
        raise ValueError("capabilities file: 'capabilities' must be a non-empty list")
    for cap in caps:
        if "name" not in cap or "paths" not in cap:
            raise ValueError("each capability needs 'name' and 'paths'")
    return data


def capabilities_hash(path):
    with open(path, "rb") as fh:
        return sha256_bytes(fh.read())


def join_test_id(paren, name):
    """Python >= 3.12 prints the full dotted id in the parens
    (``test_add (checks.test_core.CoreTests.test_add)``); older
    versions print only module.Class. Normalise both shapes."""
    if paren.endswith("." + name):
        return paren
    return "%s.%s" % (paren, name)


def _parse_unittest_output(text):
    results = {}
    pending = None
    for line in text.splitlines():
        m = _TEST_LINE.match(line)
        if m:
            results[join_test_id(m.group(2), m.group(1))] = _status(m.group(3))
            pending = None
            continue
        m = _TEST_HEAD.match(line)
        if m:
            pending = join_test_id(m.group(2), m.group(1))
            continue
        if pending is not None:
            m = _RESULT_TAIL.search(line)
            if m:
                results[pending] = _status(m.group(1))
                pending = None
    return results


def _status(word):
    if word == "ok":
        return "ok"
    if word == "FAIL":
        return "fail"
    if word == "ERROR":
        return "error"
    return "skipped"


def run_suite(root, checks_dir="checks", runner_cmd=None, timeout=600):
    """Run the check suite in ``root``; return (results, meta).

    results: {test_id: "ok"|"fail"|"error"|"skipped"} exactly as the
    runner reported them. meta carries the runner's own "Ran N" count
    and whether the parsed count agrees with it — a disagreement means
    the harness output could not be fully read, which callers must
    treat as a harness failure, never as a pass.
    """
    if runner_cmd is None:
        runner_cmd = [sys.executable, "-m", "unittest", "discover",
                      "-s", checks_dir, "-t", ".", "-v"]
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    proc = subprocess.run(runner_cmd, cwd=root, env=env,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          text=True, timeout=timeout)
    text = proc.stderr + "\n" + proc.stdout
    results = _parse_unittest_output(text)
    ran = _RAN.search(text)
    ran_count = int(ran.group(1)) if ran else None
    meta = {
        "runner_cmd": runner_cmd,
        "returncode": proc.returncode,
        "ran_count": ran_count,
        "parsed_count": len(results),
        "parse_complete": ran_count is not None and ran_count == len(results),
        "output": text,
        "output_tail": text[-4000:],
    }
    return results, meta


def token_count(text):
    return len(_TOKEN.findall(text))


def count_tokens(root, caps_data, checks_dir="checks"):
    """Source+config token census, paper accounting adapted: check
    files, whitelisted files and artefacts are excluded from the size
    measure; whitelisted files are reported separately, never counted.
    Returns (total, per_capability, per_file)."""
    whitelist = set(caps_data.get("whitelist", []))
    cap_paths = {}
    for cap in caps_data["capabilities"]:
        for rel in cap["paths"]:
            cap_paths.setdefault(rel, []).append(cap["name"])
    per_capability = {cap["name"]: 0 for cap in caps_data["capabilities"]}
    per_file = {}
    total = 0
    for rel in tree_files(root):
        if rel in whitelist:
            continue
        if rel.split(os.sep)[0] == checks_dir:
            continue
        if os.path.splitext(rel)[1] not in SOURCE_EXTS:
            continue
        with open(os.path.join(root, rel), "r", encoding="utf-8",
                  errors="replace") as fh:
            n = token_count(fh.read())
        per_file[rel] = n
        total += n
        for name in cap_paths.get(rel, []):
            per_capability[name] += n
    return total, per_capability, per_file
