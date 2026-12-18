#!/usr/bin/env python3
"""Proofs for api_probe.py, one per rule the skill states. Run: python3 tests/test_api_probe.py"""
import pathlib
import subprocess
import sys
import tempfile

TOOL = pathlib.Path(__file__).resolve().parent.parent / "scripts/api_probe.py"
failures = 0


def probe(old, new, consumer, crate="tide"):
    with tempfile.TemporaryDirectory() as tmp:
        for name, text in (("old.rs", old), ("new.rs", new), ("use.rs", consumer)):
            pathlib.Path(tmp, name).write_text(text)
        return subprocess.run([sys.executable, TOOL, "old.rs", "new.rs", "use.rs", "--crate", crate],
                              cwd=tmp, capture_output=True, text=True).returncode


def check(want, label, *case, **options):
    global failures
    got = probe(*case, **options)
    failures += got != want
    print("PASS" if got == want else f"FAIL (exit {got})", label)


ENUM, MATCH = "pub enum Wind { Calm, Gale }", "pub fn f(w: tide::Wind) -> u8 { match w { tide::Wind::Calm => 0, tide::Wind::Gale => 1 } }"
OPEN, LOOSE = "#[non_exhaustive] " + ENUM, "pub fn f(w: tide::Wind) -> u8 { match w { tide::Wind::Calm => 0, _ => 1 } }"
STRUCT, LITERAL = "pub struct Port { pub depth: u8 }", "pub fn f() -> tide::Port { tide::Port { depth: 3 } }"
TRAIT, IMPL = "pub trait Boat { fn name(&self) -> u8; }", "pub struct S; impl tide::Boat for S { fn name(&self) -> u8 { 1 } }"
FN, CALL = "pub fn depth(m: u8) -> u8 { m }", "pub fn f() -> u8 { tide::depth(3) }"
# Safe changes
check(0, "adding a function is safe", FN, FN + " pub fn high() {}", CALL)
check(0, "a new variant is safe when the enum was already open", OPEN, OPEN.replace("Gale", "Gale, Storm"), LOOSE)
check(0, "a new private field is safe when one already exists", "pub struct P { a: u8 } impl P { pub fn new() -> P { P { a: 1 } } }",
      "pub struct P { a: u8, b: u8 } impl P { pub fn new() -> P { P { a: 1, b: 2 } } }", "pub fn f() -> tide::P { tide::P::new() }")
check(0, "a trait method with a default is safe for implementers", TRAIT, TRAIT.replace("}", "fn flag(&self) -> u8 { 0 } }"), IMPL)
check(0, "making an unsafe function safe is safe", "pub unsafe fn g() {}", "pub fn g() {}", "pub fn f() { unsafe { tide::g() } }")
check(0, "moving an item is safe if the old path still works", FN, "mod deep { " + FN + " } pub use deep::depth;", CALL)
# Breaking changes
check(1, "caught: a removed function", FN, "", CALL)
check(1, "caught: a new variant on a closed enum", ENUM, ENUM.replace("Gale", "Gale, Storm"), MATCH)
check(1, "caught: closing words on an existing enum", ENUM, OPEN, MATCH)
check(1, "caught: a new field on an all-public struct", STRUCT, STRUCT.replace("u8", "u8, pub tide: u8"), LITERAL)
check(1, "caught: a trait method with no default", TRAIT, TRAIT.replace("}", "fn flag(&self) -> u8; }"), IMPL)
check(1, "caught: a lost Clone", "#[derive(Clone)] " + STRUCT, STRUCT, "pub fn f(p: &tide::Port) -> tide::Port { p.clone() }")
check(1, "caught: a type that can no longer cross threads", "pub struct H(pub u8, ());", "pub struct H(pub u8, std::rc::Rc<()>);",
      "fn s<T: Send>() {} pub fn f() { s::<tide::H>() }")
check(1, "caught: a tighter bound", "pub fn g<T>(_: T) {}", "pub fn g<T: Copy>(_: T) {}", "pub fn f() { tide::g(String::new()) }")
# A probe that proves nothing must say so
check(2, "refused: a consumer that never compiled", FN, FN, "pub fn f() { tide::nothing() }")
check(2, "refused: a new library that does not compile", FN, "pub fn", CALL)
check(2, "refused: a crate name that is really an option", FN, FN, CALL, crate="--cfg")
print(f"RESULT: {'PASS' if not failures else 'FAIL'} ({failures} failures)")
sys.exit(bool(failures))
