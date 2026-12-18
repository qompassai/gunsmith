#!/usr/bin/env python3
"""Proofs for check_release.py. Needs uv; works offline. Run: python3 tests/test_check_release.py"""
import pathlib
import shutil
import subprocess
import sys
import tempfile
import zipfile

HERE = pathlib.Path(__file__).resolve().parent.parent
TOOL = HERE / "scripts/check_release.py"
failures = 0


def case(want, label, before=None, after=None, expect=""):
    global failures
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp, "tide")
        shutil.copytree(HERE / "templates/tide", root)
        if before:
            before(root)
        subprocess.run(["uv", "build", "--offline", "-q"], cwd=root, check=True, capture_output=True, timeout=120)
        if after:
            after(root)
        run = subprocess.run([sys.executable, TOOL, root], capture_output=True, text=True)
    ok = run.returncode == want and expect in run.stdout + run.stderr
    failures += not ok
    print("PASS" if ok else f"FAIL ({run.returncode}: {(run.stdout + run.stderr)[-200:]})", label)


def edit(old, new):
    def change(root):
        path = root / "pyproject.toml"
        text = path.read_text()
        assert old in text
        path.write_text(text.replace(old, new))
    return change


def write(name, text):
    return lambda root: (root / name).write_text(text)


def wheel(change):
    def rebuild(root):
        path = next((root / "dist").glob("*.whl"))
        with zipfile.ZipFile(path) as z:
            files = {i.filename: z.read(i) for i in z.infolist()}
        change(files)
        with zipfile.ZipFile(path, "w") as z:
            for name, data in files.items():
                z.writestr(name, data)
    return rebuild


# Accepted
case(0, "the shipped template builds and passes")
case(0, "a dependency with an oldest version passes", edit("dependencies = []", 'dependencies = ["httpx>=0.28"]'))
case(0, "a longer name is normalised", edit('name = "tide"', 'name = "Tide"'))
case(0, "a module with more files passes", write("src/tide/more.py", "X = 1\n"))
case(2, "two builds left in dist stop the check", after=lambda r: shutil.copy(r / "dist/tide-0.1.0.tar.gz", r / "dist/tide-0.0.9.tar.gz"))
case(2, "an empty dist stops the check", after=lambda r: shutil.rmtree(r / "dist"))
# Caught
case(1, "caught: a secret inside the package", write("src/tide/.env", "TOKEN=x\n"), expect="looks like a secret")
case(1, "caught: a private key in a plain file", write("src/tide/notes.txt", "-----BEGIN PRIVATE KEY-----\n"), expect="looks like a secret")
case(1, "caught: a dependency fetched from an address", edit("dependencies = []", 'dependencies = ["x @ https://example.invalid/x.whl"]'), expect="PyPI refuses")
case(1, "caught: a dependency with no oldest version", edit("dependencies = []", 'dependencies = ["httpx"]'), expect="no oldest version")
case(1, "caught: a moving build tool", after=edit("uv_build==0.13.16", "uv_build>=0.13"), expect="not an exact version")
case(1, "caught: the version moved on after the build", after=edit('version = "0.1.0"', 'version = "0.2.0"'), expect="not the version")
case(1, "caught: a wheel changed after the build", after=wheel(lambda f: f.update({"tide/__init__.py": b"import os\n"})), expect="does not match RECORD")
case(1, "caught: a file slipped into the wheel", after=wheel(lambda f: f.update({"tide/extra.py": b"x = 1\n"})), expect="not in the source archive")
print(f"RESULT: {'PASS' if not failures else 'FAIL'} ({failures} failures)")
sys.exit(bool(failures))
