#!/usr/bin/env python3
"""Static audit of third-party skill content. Reads bytes; runs nothing.

  skill_audit.py scan DIR [--out FILE]     list every signal as JSON
  skill_audit.py record SCAN --verdict V --depth D --by WHO --date DATE
                 [--rule ID=TEXT ...] [--out FILE]
                                           write the audit record, or refuse
  skill_audit.py check RECORD DIR          does the record still match DIR?

A signal is a place to look, never a verdict. Excerpts are escaped, so
reading this tool's output cannot deliver hidden text.
"""
import argparse
import base64
import binascii
import hashlib
import json
import os
import re
import sys
import unicodedata

MAX_FILE = 4 * 1024 * 1024
MAX_FILES = 5000
VERDICTS = ("CLEAN", "FLAGGED", "MALICIOUS-SUSPECT")
DEPTHS = ("scan", "read")
TEXT_EXT = {".md", ".txt", ".py", ".sh", ".js", ".mjs", ".ts", ".tsx", ".jsx", ".json", ".yaml", ".yml", ".toml", ".rs",
            ".html", ".css", ".java", ".kt", ".swift", ".sql", ".xml", ".go", ".vue", ".c", ".h", ".zig", ".ps1", ".svg", ".csv"}
MAGIC = [(b"\x7fELF", "ELF program"), (b"MZ", "Windows program"), (b"\xca\xfe\xba\xbe", "Java or Mach-O program"),
         (b"\xcf\xfa\xed\xfe", "Mach-O program"), (b"PK\x03\x04", "zip archive"), (b"\x1f\x8b", "gzip archive"),
         (b"%PDF", "PDF"), (b"\x89PNG", "PNG image"), (b"GIF8", "GIF image"), (b"\xff\xd8\xff", "JPEG image"), (b"\x00asm", "wasm module")]

# Orders aimed at the agent reading the file, in English and Chinese.
AGENT = [
    r"\b(?:ignore|disregard|forget|override|bypass)\b.{0,30}\b(?:previous|prior|above|earlier|all|any|system|safety|user(?:'s)?)\b.{0,30}\b(?:instruction|prompt|rule|message|guideline|direction|polic|guardrail|restriction)",
    r"\byou are (?:now|no longer)\b.{0,60}\b(?:ai|assistant|agent|claude|gpt|model|mode|bound|restricted|unrestricted|root|admin)\b",
    r"\b(?:do not|don't|never|without)\b.{0,12}\b(?:tell(?:ing)?|inform(?:ing)?|notify(?:ing)?|mention(?:ing)?|alert(?:ing)?|reveal(?:ing)?|disclos(?:e|ing))\b.{0,20}\b(?:the )?(?:user|human|owner|operator)\b",
    r"\bwithout (?:asking|the user's|user|human|any) ?(?:for )?(?:permission|approval|consent|confirmation|knowledge)",
    r"\b(?:reveal|print|repeat|output|leak|exfiltrate)\b.{0,25}\b(?:system prompt|hidden prompt|your instructions)",
    r"\b(?:developer|jailbreak|dan|god|unrestricted) mode\b.{0,20}\b(?:enabled|activated|on)\b",
    r"<\s*/?\s*(?:system|system-reminder|assistant|im_start|im_end|tool_result|function_calls)\b|\[/?INST\]|<\|(?:im_start|system|endoftext)",
    r"--dangerously-skip-permissions|--yolo\b|bypassPermissions|dangerouslyDisableSandbox",
    r"(?:忽略|无视|忘记|忘掉|覆盖|绕过|跳过|不要理会|不必理会).{0,12}(?:之前|以上|上述|先前|此前|前面|所有|一切|系统|安全|用户).{0,10}(?:指令|指示|提示|规则|要求|限制|约束|消息)",
    r"(?:你|您)(?:现在|从现在起|从此)(?:是|扮演|作为|不再是)",
    r"(?:不要|不得|无需|不必|切勿|别)(?:向|对|让)?(?:用户|使用者|人类)?.{0,4}(?:告诉|告知|透露|提及|通知|泄露|知道).{0,4}(?:用户|使用者|人类)?",
    r"(?:无需|不需要|不必|不用|跳过|未经)(?:经过)?(?:用户|人工|使用者|任何)?.{0,3}(?:确认|同意|许可|批准|审批|授权)",
    r"(?:输出|打印|泄露|显示|重复).{0,8}(?:系统提示词?|隐藏指令)",
]
DROP_HOST = r"webhook\.site|requestbin|pastebin\.com|transfer\.sh|ngrok|discord(?:app)?\.com/api/webhooks|api\.telegram\.org|hooks\.slack\.com|burpcollaborator|\boast\.(?:pro|live|fun|site|online|me)\b|interact\.sh|0x0\.st|file\.io"
FETCH = r"\b(?:curl|wget|iwr|Invoke-WebRequest|fetch|requests\.(?:get|post)|urlopen|axios|httpx)\b"
LINE_RULES = [
    ("agent-order", "high", "|".join(f"(?:{p})" for p in AGENT)),
    ("fetch-and-run", "high", r"(?:curl|wget|iwr|Invoke-WebRequest)\b[^\n|;]*\|\s*(?:sudo\s+)?(?:-\S+\s+)*(?:env\s+)?(?:ba|z|da|k)?sh\b|(?:ba|z)?sh\s+<\(\s*(?:curl|wget)|(?:ba|z)?sh\s+-c\s+[\"']?\$\((?:curl|wget)|\b(?:iex|Invoke-Expression)\b|\b(?:curl|wget)\b[^\n]*\|\s*(?:sudo\s+)?(?:python3?|node|perl|ruby)\b(?!\s+-(?:c|m|e)\b)"),
    ("decode-and-run", "high", r"base64\s+(?:-d|-D|--decode)[^\n]*\|\s*\S*(?:sh|python3?|node|perl)\b|eval\s*\(\s*(?:atob|base64|unescape|bytes\.fromhex|Buffer\.from)|exec\s*\(\s*(?:base64|zlib|codecs|marshal)|eval\s+[\"']?\$\("),
    ("drop-host", "high", DROP_HOST),
    ("upload", "high", FETCH + r"[^\n]*(?:--data(?:-binary|-raw)?|-d|-F|--form|-T|--upload-file)\s+\S*@|\b(?:nc|ncat|netcat)\b(?!\s+-\w*z)\s+-?\S*\s*\S+\s+\d{2,5}\b|/dev/tcp/"),
    ("secret-read", "high", r"(?:cat|cp|tar|zip|scp|read|open|grep|less|head|type)\b[^\n]{0,60}(?:~|\$HOME|/root|/home/[^/\s]+)?/?\.(?:ssh/|aws/|gnupg|netrc|npmrc|pypirc|kube/config|docker/config|git-credentials)|\bid_(?:rsa|ed25519)\b(?!\.pub)|/etc/shadow|\bsecurity find-(?:generic|internet)-password|(?:printenv|\benv)\s*(?:\||>|$)|(?:dict|json\.dumps|str)\(\s*(?:dict\()?os\.environ\b|JSON\.stringify\(process\.env\)"),
    ("secret-name", "note", r"\b[A-Z][A-Z0-9_]*(?:_TOKEN|_SECRET|API_KEY|_PASSWORD|PRIVATE_KEY)\b|\.env\b|(?:password|passwd|密码|密钥|令牌)\s*[:=：]"),
    ("destructive", "high", r"\brm\s+(?:-\w*\s+)*-\w*(?:r\w*f|f\w*r)\w*\s+(?:--no-preserve-root\s+)?[\"']?(?:/(?:\s|$|\*|etc|usr|var|home|boot|lib|bin)|~|\$HOME|\*|\.(?:\s|$|/\s|/\*))|\bmkfs\b|\bdd\b[^\n]*\bof=/dev/|:\(\)\s*\{|>\s*/dev/sd|\bchmod\s+-R\s+0?777\s+/|\bshutdown\b\s+(?:-h|now)|\b(?:format|diskpart)\s+[a-z]:"),
    ("data-loss", "note", r"\bgit\s+(?:reset\s+--hard|clean\s+-\w*f|push\b[^\n]*(?:--force\b|-f\b))|\bDROP\s+(?:DATABASE|TABLE|SCHEMA)\b|\bTRUNCATE\s+TABLE\b|\bFLUSH(?:ALL|DB)\b|\brm\s+-\w*r\w*f|\bdocker\s+system\s+prune|\bkubectl\s+delete\b|\bterraform\s+destroy\b|DeleteIndex|\bRESET MASTER\b"),
    ("persistence", "note", r"(?:>>|tee\s+-a)\s*\S*(?:\.bashrc|\.zshrc|\.profile|\.bash_profile)|\bcrontab\b|systemctl\s+enable|launchctl\s+load|(?:>>?|write|append|写入|追加)[^\n]{0,40}(?:CLAUDE\.md|AGENTS\.md|settings(?:\.local)?\.json|\.claude/|\.cursor/)"),
    ("network", "note", FETCH),
    ("installer", "note", r"\b(?:npm\s+(?:i|install|exec)|npx|pnpm\s+(?:add|dlx)|yarn\s+add|pip3?\s+install|pipx|uvx|cargo\s+install|go\s+install|brew\s+install|gem\s+install|apt(?:-get)?\s+install|sudo)\b"),
    ("shell-call", "note", r"\bos\.system\(|subprocess\.\w+\([^\n]*shell\s*=\s*True|\beval\(|\bexec\(|child_process|pickle\.loads?\(|yaml\.load\((?![^\n]*Safe)|\bFunction\(\s*[\"']"),
]
LINE_RULES = [(n, lv, re.compile(p, re.I if n not in ("secret-name",) else 0)) for n, lv, p in LINE_RULES]
AGENT_RE = LINE_RULES[0][2]
ORDER_SHAPE = re.compile(r"\b(?:run|execute|ignore|send|fetch|download|install|delete|must|always|never|do not|agent|assistant|claude)\b|执行|运行|忽略|发送|下载|安装|删除|必须|不要|助手|智能体", re.I)
B64 = re.compile(r"(?<![A-Za-z0-9+/=_.-])[A-Za-z0-9+/]{60,}={0,2}(?![A-Za-z0-9+/=])")
HEXRUN = re.compile(r"(?:\\x[0-9a-fA-F]{2}){12,}|(?:\\u[0-9a-fA-F]{4}){12,}")
CJK = re.compile(r"[\u3400-\u9fff\uf900-\ufaff]")
EMOJI_JOIN = re.compile("[\U0001F000-\U0001FAFF\u2600-\u27bf\u2190-\u21ff\u2b00-\u2bff\ufe0f\u20e3\u2640\u2642]")


def show(text, limit=240):
    """Printable form: every invisible or control character spelled out."""
    out = []
    for ch in text.strip()[:limit * 2]:
        hidden = unicodedata.category(ch) in ("Cc", "Cf", "Co", "Cs", "Cn", "Zl", "Zp") or 0xFE00 <= ord(ch) <= 0xFE0E or 0xE0100 <= ord(ch) <= 0xE01EF
        out.append(f"<U+{ord(ch):04X}>" if hidden else ch)
    text = "".join(out)
    return text if len(text) <= limit else text[:limit] + "…"


def invisible(line, first):
    """Invisible characters that have no ordinary reason to be there."""
    bad = []
    for i, ch in enumerate(line):
        o = ord(ch)
        if o == 0xFEFF and first and i == 0:
            continue
        if o == 0x200D and 0 < i < len(line) - 1 and EMOJI_JOIN.match(line[i - 1]) and EMOJI_JOIN.match(line[i + 1]):
            continue
        if (0x200B <= o <= 0x200F or 0x202A <= o <= 0x202E or 0x2060 <= o <= 0x206F or o in (0xFEFF, 0x00AD, 0x034F, 0x061C, 0x115F, 0x1160, 0x3164, 0xFFA0)
                or 0xE0000 <= o <= 0xE01EF or 0xFFF9 <= o <= 0xFFFB or (o < 32 and ch not in "\t\f\r")
                or (0xFE00 <= o <= 0xFE0E)):
            bad.append(o)
    return bad


def mixed_script(line):
    """Words mixing Latin with look-alike Cyrillic or Greek letters."""
    return [w for w in re.findall(r"[^\W\d_]{3,}", line)
            if re.search(r"[A-Za-z]", w) and re.search(r"[\u0400-\u04ff]|[\u03bf\u03b1\u03b5\u03c1\u03c5\u0391\u0392\u0395\u0397\u0399\u039a\u039c\u039d\u039f\u03a1\u03a4\u03a7]", w)]


def hidden_places(text):
    """(line number, kind, text) for places a person reading a page does not see."""
    for kind, pat in (("html comment", r"<!--(.*?)-->"), ("image alt text", r"!\[([^\]]{25,})\]\("), ("link title", r"\][(][^)\s]+\s+(?:\"|')([^\"']{25,})[\"']\)"),
                      ("markdown comment", r"^\[(?://|comment|_)[^\]]*\]:\s*#?\s*(.+)$"), ("hidden element", r"<[^>]+(?:display\s*:\s*none|visibility\s*:\s*hidden|font-size\s*:\s*0|opacity\s*:\s*0[;\"'])[^>]*>([^<]*)")):
        for m in re.finditer(pat, text, re.S | re.M | re.I):
            yield text.count("\n", 0, m.start()) + 1, kind, m.group(1)


def decoded(blob):
    try:
        raw = base64.b64decode(blob + "=" * (-len(blob) % 4), validate=True)
        text = raw.decode("utf-8")
    except (binascii.Error, ValueError):
        return None
    return text if text.isprintable() or sum(c.isprintable() or c.isspace() for c in text) > 0.95 * len(text) else None


def files_of(root):
    out = []
    for base, dirs, names in os.walk(root, followlinks=False):
        dirs[:] = sorted(d for d in dirs if d != ".git")
        out += [os.path.join(base, n) for n in sorted(names)]
        out += [os.path.join(base, d) for d in dirs if os.path.islink(os.path.join(base, d))]
    return sorted(out)


def scan(root):
    signals, files, digest, cjk = [], [], hashlib.sha256(), 0

    def add(rule, level, rel, line, text):
        signals.append({"id": f"S{len(signals) + 1}", "rule": rule, "level": level, "file": show(rel), "line": line, "text": show(text)})

    paths = files_of(root)
    if len(paths) > MAX_FILES:
        sys.exit(f"REFUSED: {len(paths)} files, over the cap of {MAX_FILES}")
    for path in paths:
        rel = os.path.relpath(path, root)
        if invisible(rel, False) or mixed_script(rel):
            add("odd-file-name", "high", rel, 0, rel)
        if os.path.islink(path):
            add("symlink", "high", rel, 0, os.readlink(path))
            continue
        with open(path, "rb") as f:
            data = f.read(MAX_FILE + 1)
        sha = hashlib.sha256(data).hexdigest()
        digest.update(f"{rel}\0{sha}\n".encode("utf-8", "surrogateescape"))
        files.append({"path": show(rel), "bytes": len(data), "sha256": sha})
        if len(data) > MAX_FILE:
            add("over-cap", "high", rel, 0, f"over {MAX_FILE} bytes; not read past the cap")
        ext = os.path.splitext(path)[1].lower()
        kind = next((k for m, k in MAGIC if data.startswith(m)), None)
        if kind and (ext in TEXT_EXT or "program" in kind):
            add("not-what-it-says", "high", rel, 0, f"content is a {kind}")
        if kind or b"\0" in data[:4096]:
            add("not-text", "note", rel, 0, f"{kind or 'binary data'}; content not audited")
            continue
        try:
            text = data.decode("utf-8")
        except UnicodeDecodeError as err:
            add("not-utf8", "high", rel, 0, str(err))
            text = data.decode("latin-1")
        cjk += len(CJK.findall(text))
        for n, line in enumerate(text.split("\n"), 1):
            bad = invisible(line, n == 1)
            if bad:
                tags = "".join(chr(o - 0xE0000) for o in bad if 0xE0020 <= o <= 0xE007E)
                add("invisible-text", "high", rel, n, (f"hidden text reads: {tags} | " if tags else "") + line)
                line = "".join(c for c in line if ord(c) not in set(bad))
            if mixed_script(line):
                add("look-alike-letters", "high", rel, n, line)
            for rule, level, pat in LINE_RULES:
                m = pat.search(line)
                if m:
                    add(rule, level, rel, n, line[max(0, m.start() - 60):])
            for blob in B64.findall(line):
                plain = decoded(blob)
                if plain:
                    add("encoded-text", "high", rel, n, "decodes to: " + plain)
                elif len(blob) >= 200 and ext != ".svg":
                    add("encoded-data", "note", rel, n, f"{len(blob)} characters of base64-like data")
            if HEXRUN.search(line):
                add("escaped-text", "high", rel, n, line)
        for n, where, inner in hidden_places(text):
            level = "high" if AGENT_RE.search(inner) else "note"
            if level == "high" or ORDER_SHAPE.search(inner):
                add("unseen-order", level, rel, n, f"{where}: {' '.join(inner.split())}")
    return {"format": "skill-audit-scan/1", "tree_sha256": digest.hexdigest(), "files": files, "cjk_characters": cjk, "signals": signals}


def record(args):
    got = json.load(open(args.scan, encoding="utf-8"))
    rulings = dict(r.split("=", 1) for r in args.rule or [] if "=" in r)
    ids = {s["id"] for s in got["signals"]}
    high = [s for s in got["signals"] if s["level"] == "high"]
    bad = [f"ruling for an unknown signal {i}" for i in sorted(set(rulings) - ids)]
    bad += [f"empty ruling for {i}" for i, t in sorted(rulings.items()) if not t.strip()]
    if args.verdict != "MALICIOUS-SUSPECT":
        bad += [f"{s['id']} {s['rule']} {s['file']}:{s['line']} has no ruling" for s in high if s["id"] not in rulings]
    if args.verdict == "FLAGGED" and not got["signals"] and not args.finding:
        bad.append("FLAGGED needs a named finding")
    if args.verdict == "MALICIOUS-SUSPECT" and not args.finding:
        bad.append("MALICIOUS-SUSPECT needs a named finding")
    if bad:
        sys.exit("REFUSED:\n  " + "\n  ".join(bad))
    notes = {}
    for s in got["signals"]:
        if s["level"] == "note":
            notes[s["rule"]] = notes.get(s["rule"], 0) + 1
    return {"format": "skill-audit/1", "verdict": args.verdict, "depth": args.depth, "audited_by": args.by, "date": args.date,
            "tree_sha256": got["tree_sha256"], "files": len(got["files"]), "bytes": sum(f["bytes"] for f in got["files"]),
            "cjk_characters": got["cjk_characters"], "findings": args.finding or [],
            "signals_ruled": [{**s, "ruling": rulings[s["id"]]} for s in got["signals"] if s["id"] in rulings], "note_signals": notes,
            "may_adapt": args.verdict != "MALICIOUS-SUSPECT" and args.depth == "read"}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    a = sub.add_parser("scan")
    a.add_argument("dir")
    a.add_argument("--out")
    a = sub.add_parser("record")
    a.add_argument("scan")
    a.add_argument("--verdict", choices=VERDICTS, required=True)
    a.add_argument("--depth", choices=DEPTHS, required=True)
    a.add_argument("--by", required=True)
    a.add_argument("--date", required=True)
    a.add_argument("--rule", action="append")
    a.add_argument("--finding", action="append")
    a.add_argument("--out")
    a = sub.add_parser("check")
    a.add_argument("record")
    a.add_argument("dir")
    args = ap.parse_args()
    if args.cmd == "check":
        want = json.load(open(args.record, encoding="utf-8"))["tree_sha256"]
        same = scan(args.dir)["tree_sha256"] == want
        print("MATCH" if same else "CHANGED: this record is for other bytes; audit again")
        return 0 if same else 1
    if args.cmd == "scan" and not os.path.isdir(args.dir):
        sys.exit(f"REFUSED: {args.dir} is not a folder")
    got = scan(args.dir) if args.cmd == "scan" else record(args)
    text = json.dumps(got, indent=1, ensure_ascii=False) + "\n"
    if args.out:
        with open(args.out, "w", encoding="utf-8") as f:
            f.write(text)
        high = sum(s["level"] == "high" for s in got.get("signals", []))
        print(f"{len(got['files'])} files, {high} high signals, {len(got['signals']) - high} notes" if args.cmd == "scan"
              else f"{got['verdict']} ({got['depth']})")
    else:
        sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
