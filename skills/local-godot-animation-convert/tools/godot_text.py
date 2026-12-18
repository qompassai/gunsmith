# godot_text.py — a tolerant parser for Godot 4 text scene/resource files
# (.tscn / .tres), stdlib only. Estate lane tooling for the Modification
# App animation rung (modapp-animation-rung-20261217). Values map to
# Python natives; Godot constructors and resource references map to Ref
# instances tagged by kind ("ctor:Vector2", "ext", "sub", "nodepath",
# "strname"). Numbers are Num (a float subclass) carrying the raw
# literal, so key times can be re-derived as exact rationals.
from __future__ import annotations

import json
import re


class Num(float):
    """A float that remembers its source literal."""

    __slots__ = ("raw",)

    def __new__(cls, raw: str) -> "Num":
        obj = float.__new__(cls, float(raw))
        obj.raw = raw
        return obj


class Ref:
    """A tagged Godot value that is not a plain Python native."""

    __slots__ = ("kind", "data")

    def __init__(self, kind: str, data) -> None:
        self.kind = kind
        self.data = data

    def __repr__(self) -> str:
        return f"Ref({self.kind!r}, {self.data!r})"


class ParseError(Exception):
    pass


_NUM_RE = re.compile(r"[+-]?(\d+\.\d*|\.\d+|\d+)([eE][+-]?\d+)?")
_IDENT_RE = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")


class ValueParser:
    def __init__(self, text: str) -> None:
        self.s = text
        self.i = 0
        self.n = len(text)

    def ws(self) -> None:
        while self.i < self.n and self.s[self.i] in " \t\r\n":
            self.i += 1

    def peek(self) -> str:
        return self.s[self.i] if self.i < self.n else ""

    def error(self, msg: str) -> ParseError:
        return ParseError(f"{msg} at offset {self.i} in {self.s[max(0, self.i - 40):self.i + 40]!r}")

    def value(self):
        self.ws()
        c = self.peek()
        if c == '"':
            return self.string()
        if c == "&":
            self.i += 1
            return Ref("strname", self.string())
        if c == "^":
            self.i += 1
            return Ref("nodepath", self.string())
        if c == "[":
            return self.array()
        if c == "{":
            return self.dictionary()
        if c.isdigit() or c in "+-.":
            m = _NUM_RE.match(self.s, self.i)
            if m:
                raw = m.group(0)
                self.i = m.end()
                return Num(raw)
            raise self.error("bad number")
        m = _IDENT_RE.match(self.s, self.i)
        if m:
            word = m.group(0)
            self.i = m.end()
            if word == "true":
                return True
            if word == "false":
                return False
            if word == "null":
                return None
            if word == "inf":
                return Num("inf")
            if word == "nan":
                return Num("nan")
            self.ws()
            if self.peek() == "[":
                # Typed container constructor: Array[Dictionary](...),
                # Dictionary[String, int](...) — the bracketed type
                # arguments are part of the constructor's name.
                start = self.i
                depth = 0
                while self.i < self.n:
                    ch = self.s[self.i]
                    self.i += 1
                    if ch == "[":
                        depth += 1
                    elif ch == "]":
                        depth -= 1
                        if depth == 0:
                            break
                word = word + self.s[start:self.i]
                self.ws()
            if self.peek() == "(":
                return self.ctor(word)
            return Ref("ident", word)
        raise self.error(f"unexpected character {c!r}")

    def string(self) -> str:
        # self.s[self.i] == '"'
        self.i += 1
        out: list[str] = []
        while self.i < self.n:
            c = self.s[self.i]
            if c == '"':
                self.i += 1
                return "".join(out)
            if c == "\\":
                self.i += 1
                if self.i >= self.n:
                    break
                e = self.s[self.i]
                if e == "n":
                    out.append("\n")
                elif e == "t":
                    out.append("\t")
                elif e == "r":
                    out.append("\r")
                elif e == "\\":
                    out.append("\\")
                elif e == '"':
                    out.append('"')
                elif e == "'":
                    out.append("'")
                elif e == "u":
                    out.append(chr(int(self.s[self.i + 1:self.i + 5], 16)))
                    self.i += 4
                elif e == "U":
                    out.append(chr(int(self.s[self.i + 1:self.i + 9], 16)))
                    self.i += 8
                else:
                    out.append(e)
                self.i += 1
                continue
            out.append(c)
            self.i += 1
        raise self.error("unterminated string")

    def array(self) -> list:
        self.i += 1  # [
        items = []
        while True:
            self.ws()
            if self.peek() == "]":
                self.i += 1
                return items
            items.append(self.value())
            self.ws()
            if self.peek() == ",":
                self.i += 1
                continue
            if self.peek() == "]":
                self.i += 1
                return items
            raise self.error("expected ',' or ']' in array")

    def dictionary(self) -> dict:
        self.i += 1  # {
        out: dict = {}
        while True:
            self.ws()
            if self.peek() == "}":
                self.i += 1
                return out
            key = self.value()
            self.ws()
            if self.peek() not in ":=":
                raise self.error("expected ':' in dictionary")
            self.i += 1
            val = self.value()
            if isinstance(key, Ref):
                key = f"@{key.kind}:{key.data}"
            elif isinstance(key, (dict, list)):
                # Godot permits any Variant as a dictionary key; an
                # unhashable key is carried by its canonical JSON form.
                key = json.dumps(to_jsonable(key), sort_keys=True)
            out[key] = val
            self.ws()
            if self.peek() == ",":
                self.i += 1
                continue
            if self.peek() == "}":
                self.i += 1
                return out
            raise self.error("expected ',' or '}' in dictionary")

    def ctor(self, name: str):
        self.i += 1  # (
        args = []
        while True:
            self.ws()
            if self.peek() == ")":
                self.i += 1
                break
            args.append(self.value())
            self.ws()
            if self.peek() == ",":
                self.i += 1
                continue
            if self.peek() == ")":
                self.i += 1
                break
            raise self.error(f"expected ',' or ')' in {name}(...)")
        if name == "ExtResource":
            return Ref("ext", args[0] if args else "")
        if name == "SubResource":
            return Ref("sub", args[0] if args else "")
        if name == "NodePath":
            return Ref("nodepath", args[0] if args else "")
        return Ref("ctor:" + name, args)


def parse_value_text(text: str):
    p = ValueParser(text)
    v = p.value()
    p.ws()
    if p.i != p.n:
        raise ParseError(f"trailing content after value at offset {p.i}")
    return v


def to_jsonable(v):
    if isinstance(v, Num):
        return float(v)
    if isinstance(v, Ref):
        return {"@" + v.kind: to_jsonable(v.data)}
    if isinstance(v, dict):
        return {str(k): to_jsonable(x) for k, x in v.items()}
    if isinstance(v, (list, tuple)):
        return [to_jsonable(x) for x in v]
    return v


class BalanceState:
    """Incremental bracket/string state over a streamed value fragment.

    Carrying the state line by line keeps multi-line value assembly
    linear; rescanning the accumulated text per line is quadratic on
    the extraction's large dialogue resources.
    """

    __slots__ = ("depth", "in_str", "esc")

    def __init__(self) -> None:
        self.depth = 0
        self.in_str = False
        self.esc = False

    def feed(self, text: str) -> None:
        for c in text:
            if self.in_str:
                if self.esc:
                    self.esc = False
                elif c == "\\":
                    self.esc = True
                elif c == '"':
                    self.in_str = False
                continue
            if c == '"':
                self.in_str = True
            elif c in "[{(":
                self.depth += 1
            elif c in "]})":
                self.depth -= 1

    @property
    def open(self) -> bool:
        # An unterminated string also means the value continues:
        # Godot permits literal multi-line strings.
        return self.depth > 0 or self.in_str


_HEADER_RE = re.compile(r"^\[([A-Za-z_]+)\s*(.*?)\]\s*$")
_PROP_RE = re.compile(r"^([A-Za-z0-9_./\-]+)\s*=\s*(.*)$")


def _parse_header_attrs(text: str) -> dict:
    attrs: dict = {}
    p = ValueParser(text)
    while True:
        p.ws()
        if p.i >= p.n:
            return attrs
        m = _IDENT_RE.match(p.s, p.i)
        if not m:
            raise ParseError(f"bad header attribute at offset {p.i} in {text!r}")
        key = m.group(0)
        p.i = m.end()
        p.ws()
        if p.peek() != "=":
            raise ParseError(f"expected '=' after header attribute {key!r}")
        p.i += 1
        attrs[key] = p.value()


class Section:
    __slots__ = ("kind", "attrs", "props")

    def __init__(self, kind: str, attrs: dict) -> None:
        self.kind = kind
        self.attrs = attrs
        self.props: dict = {}


class GodotFile:
    def __init__(self) -> None:
        self.sections: list[Section] = []

    def of_kind(self, kind: str) -> list[Section]:
        return [s for s in self.sections if s.kind == kind]

    @property
    def ext_resources(self) -> dict:
        out = {}
        for s in self.of_kind("ext_resource"):
            out[str(s.attrs.get("id", ""))] = s.attrs
        return out

    @property
    def sub_resources(self) -> dict:
        out = {}
        for s in self.of_kind("sub_resource"):
            out[str(s.attrs.get("id", ""))] = s
        return out

    @property
    def nodes(self) -> list[Section]:
        return self.of_kind("node")

    @property
    def resource_section(self) -> Section | None:
        rs = self.of_kind("resource")
        return rs[0] if rs else None


def parse_godot_text(text: str) -> GodotFile:
    gf = GodotFile()
    current: Section | None = None
    lines = text.split("\n")
    i = 0
    while i < len(lines):
        line = lines[i]
        i += 1
        stripped = line.strip()
        if not stripped:
            continue
        if stripped.startswith("["):
            m = _HEADER_RE.match(stripped)
            if not m:
                raise ParseError(f"malformed section header: {stripped!r}")
            current = Section(m.group(1), _parse_header_attrs(m.group(2)))
            gf.sections.append(current)
            continue
        if current is None:
            raise ParseError(f"content before first section: {stripped!r}")
        m = _PROP_RE.match(line)
        if not m:
            # Continuation lines are consumed by the balance loop below;
            # reaching here means a stray line — tolerate comments only.
            if stripped.startswith(";"):
                continue
            raise ParseError(f"unrecognised line: {stripped!r}")
        key, val_text = m.group(1), m.group(2)
        state = BalanceState()
        state.feed(val_text)
        while state.open and i < len(lines):
            val_text += "\n" + lines[i]
            state.feed("\n" + lines[i])
            i += 1
        current.props[key] = parse_value_text(val_text)
    return gf
