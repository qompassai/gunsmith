#!/usr/bin/env python3
"""Does a change to a Rust library break the code that uses it?

Compiles one consumer file against the old library and the new one. The
consumer is ordinary downstream code: it names what your users name.
Runs rustc on files you wrote. Never point it at a stranger's code.
"""
import argparse
import pathlib
import re
import subprocess
import sys
import tempfile

TIMEOUT = 120
CODE = re.compile(r"^error(?:\[(E\d+)\])?: (.+)$", re.M)


def rustc(*args):
    return subprocess.run(["rustc", "--edition=2024", *map(str, args)], capture_output=True, text=True, timeout=TIMEOUT)


def compile_against(library, consumer, name, folder):
    """Return the compiler's errors for the consumer, or None if it builds."""
    folder.mkdir()
    built = rustc("--crate-type=rlib", "--crate-name", name, "--cap-lints=allow", "--out-dir", folder, library)
    if built.returncode:
        raise ValueError(f"{library} does not compile on its own:\n{built.stderr}")
    used = rustc("--crate-type=lib", "--crate-name=consumer", "--cap-lints=allow", "--emit=metadata", "--out-dir", folder,
                 "--extern", f"{name}={folder / f'lib{name}.rlib'}", consumer)
    return None if used.returncode == 0 else used.stderr


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("old", type=pathlib.Path)
    parser.add_argument("new", type=pathlib.Path)
    parser.add_argument("consumer", type=pathlib.Path)
    parser.add_argument("--crate", required=True, help="the library's crate name, as the consumer writes it")
    args = parser.parse_args()
    if not re.fullmatch(r"[a-z_][a-z0-9_]*", args.crate):
        parser.error("--crate must be a Rust crate name")
    try:
        with tempfile.TemporaryDirectory() as tmp:
            before = compile_against(args.old, args.consumer, args.crate, pathlib.Path(tmp, "old"))
            if before is not None:
                raise ValueError(f"the consumer does not compile against the old library, so it proves nothing:\n{before}")
            after = compile_against(args.new, args.consumer, args.crate, pathlib.Path(tmp, "new"))
    except (OSError, ValueError, subprocess.TimeoutExpired) as error:
        print(f"cannot probe: {error}", file=sys.stderr)
        return 2
    if after is None:
        print("COMPILES: this consumer still builds. That clears only what it uses.")
        return 0
    for code, text in CODE.findall(after):
        if not text.startswith("aborting"):
            print(f"  {code or 'error'}: {text}")
    print("BREAKS: a user's code stops building. Major change.")
    return 1


if __name__ == "__main__":
    sys.exit(main())
