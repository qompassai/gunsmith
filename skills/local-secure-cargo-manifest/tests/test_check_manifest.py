#!/usr/bin/env python3
"""Proofs for check_manifest.py. Run: python3 tests/test_check_manifest.py"""
import json
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent.parent
TOOL, TEMPLATES = HERE / "scripts/check_manifest.py", HERE / "templates"
ROOT, MEMBER, CHAIN = ((TEMPLATES / n).read_text() for n in
                       ("workspace.Cargo.toml", "member.Cargo.toml", "rust-toolchain.toml"))
LOCK = 'version = 4\n[[package]]\nname = "app"\nversion = "0.1.0"\n'
REG = '[[package]]\nname = "itoa"\nversion = "1.0.15"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n'
failures = 0


def codes(root=ROOT, member=MEMBER, chain=CHAIN, lock=LOCK, files=()):
    with tempfile.TemporaryDirectory() as tmp:
        base = pathlib.Path(tmp)
        (base / "crates/app").mkdir(parents=True)
        for name, text in {"Cargo.toml": root, "crates/app/Cargo.toml": member, "rust-toolchain.toml": chain,
                           "Cargo.lock": lock, **dict(files)}.items():
            if text is not None:
                (base / name).write_text(text)
        run = subprocess.run([sys.executable, TOOL, base, "--json"], capture_output=True, text=True)
        return {"CANNOT"} if run.returncode == 2 else {p["code"] for p in json.loads(run.stdout)["problems"]}


def check(got, want, label):
    global failures
    ok = got == want
    failures += not ok
    print("PASS" if ok else f"FAIL (got {sorted(got)})", label)


def dep(line, table="dependencies"):
    return MEMBER + f"\n[{table}]\n{line}\n"


OPEN = MEMBER.replace("publish = false", 'publish = ["crates-io"]')
UNSAFE = MEMBER.replace("[lints]\nworkspace = true", "")
DENIED = UNSAFE + '''[lints.rust]
warnings = { level = "deny", priority = -1 }
unsafe_code = "deny"
unsafe_op_in_unsafe_fn = "deny"
[lints.cargo]
unused_dependencies = "deny"
[lints.clippy]
undocumented_unsafe_blocks = "deny"
'''
# Accepted
check(codes(), set(), "the shipped templates pass")
check(codes(member=dep('itoa = "=1.0.15"')), set(), "an exact version passes")
check(codes(member=dep('itoa = { version = "=1.0.15", default-features = false }')), set(), "an exact version in a table passes")
check(codes(member=dep('itoa = { git = "https://example.invalid/i", rev = "' + "a" * 40 + '" }')), set(), "a Git source at a full commit passes")
check(codes(member=dep("itoa.workspace = true"), root=ROOT.replace("# itoa", "itoa")), set(), "an inherited exact version passes")
check(codes(member=dep('core = { path = "../core" }')), set(), "a path inside the project passes")
check(codes(member=OPEN + '[dependencies]\nitoa = "1.0.15"\n'), set(), "a published library may state a full minimum version")
check(codes(member=DENIED), set(), "a crate that needs unsafe may deny it with both companion lints")
check(codes(lock=LOCK + REG + 'checksum = "' + "0" * 64 + '"\n'), set(), "a lockfile with checksums passes")
check(codes(chain=CHAIN.replace("1.100.1", "nightly-2026-12-08")), set(), "a dated nightly passes")
check(codes(root=ROOT.replace('resolver = "3"', "")), {"RESOLVER"}, "a missing resolver is named")
check(codes(lock=None), {"LOCK-MISSING"}, "a missing lockfile is named")
# Attempts to slip past
check(codes(member=dep('itoa = "1"')), {"DEP-VERSION"}, "refused: a loose version")
check(codes(member=dep('itoa = "*"')), {"DEP-VERSION"}, "refused: any version")
check(codes(member=dep('itoa = "=1.0"')), {"DEP-VERSION"}, "refused: an equals sign on a partial version")
check(codes(member=dep('itoa = "=1.0.15, <3"')), {"DEP-VERSION"}, "refused: a range dressed as a pin")
check(codes(member=OPEN + '[dependencies]\nitoa = "1"\n'), {"DEP-VERSION"}, "refused: a loose version in a published library")
check(codes(member=dep('itoa = { git = "https://example.invalid/i", branch = "main" }')), {"DEP-GIT"}, "refused: a Git branch")
check(codes(member=dep('itoa = { git = "https://example.invalid/i", rev = "abc1234" }')), {"DEP-GIT"}, "refused: a short commit")
check(codes(member=dep('itoa = "1"', "target.'cfg(unix)'.build-dependencies")), {"DEP-VERSION"}, "refused: a loose version hidden in a target table")
check(codes(root=ROOT + '\n[patch.crates-io]\nitoa = { git = "https://example.invalid/i" }\n'), {"DEP-GIT"}, "refused: a patch to a moving source")
check(codes(member=MEMBER.replace("edition.workspace = true", 'edition = "2021"')), {"EDITION"}, "refused: one member on an older edition")
check(codes(member=UNSAFE), {"LINT-WARNINGS", "LINT-UNSAFE", "LINT-UNUSED"}, "refused: a member that does not inherit the lints")
check(codes(member=DENIED.replace('unsafe_op_in_unsafe_fn = "deny"\n', "")), {"LINT-UNSAFE"}, "refused: unsafe denied without its companions")
check(codes(root=ROOT.replace("overflow-checks = true", "overflow-checks = false")), {"OVERFLOW"}, "refused: overflow checks off")
check(codes(root=ROOT + "\n[profile.fast]\ninherits = \"release\"\noverflow-checks = false\n"), {"OVERFLOW"}, "refused: overflow checks off in a custom profile")
check(codes(member=MEMBER.replace("build = false", "")), {"BUILD-SCRIPT"}, "refused: a build script left to discovery")
check(codes(member=MEMBER + "[profile.release]\nlto = true\n"), {"PROFILE"}, "refused: a profile Cargo would ignore")
check(codes(chain=CHAIN.replace("1.100.1", "stable")), {"TOOLCHAIN"}, "refused: a rolling toolchain")
check(codes(lock=LOCK + REG), {"LOCK-CHECKSUM"}, "refused: a registry package without a checksum")
check(codes(root="not toml ["), {"CANNOT"}, "a broken manifest is an error, not a pass")
print(f"RESULT: {'PASS' if not failures else 'FAIL'} ({failures} failures)")
sys.exit(bool(failures))
