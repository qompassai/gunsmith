#!/usr/bin/env python3
"""verify — run frozen checks against a candidate tree (nano-freeze/1).

The verifier, not the candidate, supplies the checks: the frozen suite
is copied from the freeze directory into a sandbox copy of the
candidate, so a candidate cannot edit, weaken, or select the checks it
is judged by. If the candidate tree itself carries check files whose
hashes differ from the freeze manifest, the run is INVALID — editing a
frozen check is a tamper, not a repair.

Every run injects the verifier-owned sentinel pair (AGENTS.md verifier
clause, 2026-12-08 extension): one check engineered to pass, one
engineered to fail. If the must-fail sentinel passes, the must-pass
sentinel fails, or either is missing from the results, the run is
INVALID — the harness demonstrably did not execute what it claims.

The pass is bound to the candidate's content hash: any later edit to
the candidate voids it (--validate-pass re-checks the binding).

Verdicts (the paper's three statuses, plus the estate's INVALID):
  Succeeded / Completed with gaps / Delivered with failures / INVALID
Exit codes: 0 / 3 / 4 / 5 respectively. Failure summaries name the
failing check, its status, and the exception line — never check code.

Usage:
  verify.py --freeze FREEZE_DIR --candidate DIR --out REPORT.json
            [--checks-dir checks] [--runner-cmd "cmd ..."]
  verify.py --validate-pass REPORT.json --candidate DIR
"""

import argparse
import hashlib
import json
import os
import re
import shlex
import shutil
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nano_common as nc

SENTINEL_MODULE = "test_zz_sentinel"
SENTINEL_PASS = "SentinelTests.test_sentinel_must_pass"
SENTINEL_FAIL = "SentinelTests.test_sentinel_must_fail"
_EXC_LINE = re.compile(r"^((?:\w+\.)*\w*(?:Error|Exception|Failure))\b.*$")


def sentinel_source(salt):
    return (
        '"""Verifier-owned sentinel pair. Injected by verify.py at run\n'
        'time; never part of any tree under test. Salt: %s"""\n'
        "import unittest\n\n\n"
        "class SentinelTests(unittest.TestCase):\n"
        "    def test_sentinel_must_pass(self):\n"
        "        self.assertEqual(1 + 1, 2)\n\n"
        "    def test_sentinel_must_fail(self):\n"
        "        self.assertEqual(1 + 1, 3)\n" % salt)


def find_result(results, suffix):
    for tid, status in results.items():
        if tid.endswith(suffix):
            return status
    return None


def failure_summaries(output, failing_ids):
    """Per failing check: status + the exception line, truncated.
    Summaries carry error types and locations, never check code."""
    summaries = {}
    blocks = re.split(r"^={10,}$", output, flags=re.M)
    for block in blocks:
        m = re.match(r"\s*(FAIL|ERROR): (\S+) \(([^)]+)\)", block)
        if not m:
            continue
        tid = nc.join_test_id(m.group(3), m.group(2))
        if tid not in failing_ids:
            continue
        exc = ""
        for line in block.splitlines():
            em = _EXC_LINE.match(line.strip())
            if em:
                exc = line.strip()[:200]
        summaries[tid] = exc
    return summaries


def candidate_tamper(manifest, candidate, checks_dir):
    """Frozen check files present in the candidate but altered."""
    altered = []
    for rel, digest in manifest["check_hashes"].items():
        path = os.path.join(candidate, rel)
        if os.path.exists(path) and nc.sha256_file(path) != digest:
            altered.append(rel)
    return altered


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--freeze")
    ap.add_argument("--candidate", required=True)
    ap.add_argument("--out")
    ap.add_argument("--checks-dir", default="checks")
    ap.add_argument("--runner-cmd")
    ap.add_argument("--validate-pass")
    args = ap.parse_args(argv)

    if args.validate_pass:
        with open(args.validate_pass, "r", encoding="utf-8") as fh:
            report = json.load(fh)
        _, digest = nc.hash_tree(args.candidate)
        if digest == report["candidate_hash"]:
            print("verify: pass binding intact (candidate unchanged)")
            return 0
        print("verify: VOID — candidate changed after the pass; "
              "the verdict no longer binds to this tree")
        return 1

    if not args.freeze or not args.out:
        ap.error("--freeze and --out are required for a verify run")
    with open(os.path.join(args.freeze, "freeze-manifest.json"),
              "r", encoding="utf-8") as fh:
        manifest = json.load(fh)
    manifest_hash = nc.sha256_file(
        os.path.join(args.freeze, "freeze-manifest.json"))
    checks_dir = manifest.get("checks_dir", args.checks_dir)
    _, candidate_hash = nc.hash_tree(args.candidate)

    invalid = []
    altered = candidate_tamper(manifest, args.candidate, checks_dir)
    if altered:
        invalid.append("candidate edited frozen check file(s): %s"
                       % ", ".join(sorted(altered)))

    salt = hashlib.sha256(
        (manifest_hash + os.urandom(16).hex()).encode()).hexdigest()[:16]
    with tempfile.TemporaryDirectory(prefix="nano-verify-") as tmp:
        sandbox = os.path.join(tmp, "tree")
        nc.copy_tree(args.candidate, sandbox)
        target_checks = os.path.join(sandbox, checks_dir)
        if os.path.exists(target_checks):
            shutil.rmtree(target_checks)
        nc.copy_tree(os.path.join(args.freeze, checks_dir), target_checks)
        with open(os.path.join(target_checks, SENTINEL_MODULE + ".py"),
                  "w", encoding="utf-8") as fh:
            fh.write(sentinel_source(salt))
        runner_cmd = shlex.split(args.runner_cmd) if args.runner_cmd else None
        results, meta = nc.run_suite(sandbox, checks_dir, runner_cmd)

    sp = find_result(results, SENTINEL_PASS)
    sf = find_result(results, SENTINEL_FAIL)
    if sp is None or sf is None:
        invalid.append("sentinel pair missing from results "
                       "(must-pass: %s, must-fail: %s)" % (sp, sf))
    else:
        if sp != "ok":
            invalid.append("must-pass sentinel did not pass (%s)" % sp)
        if sf == "ok":
            invalid.append("must-fail sentinel PASSED — the harness "
                           "reported success vacuously")
        elif sf not in ("fail", "error"):
            invalid.append("must-fail sentinel in unexpected state (%s)" % sf)
    if not meta["parse_complete"]:
        invalid.append("runner output unreadable (parsed %d of %s tests)"
                       % (meta["parsed_count"], meta["ran_count"]))

    failures = []
    for tid in sorted(manifest["baseline"]):
        status = results.get(tid)
        if status != "ok":
            failures.append({"test": tid, "status": status or "missing"})
    summaries = failure_summaries(meta["output"],
                                  {f["test"] for f in failures})
    for failure in failures:
        failure["summary"] = summaries.get(failure["test"], "")

    if invalid:
        verdict, code = "INVALID", 5
    elif failures:
        verdict, code = "Delivered with failures", 4
    elif manifest["excluded"]:
        verdict, code = "Completed with gaps", 3
    else:
        verdict, code = "Succeeded", 0

    report = {
        "format": "nano-verify/1",
        "verdict": verdict,
        "invalid_reasons": invalid,
        "failures": failures,
        "gaps": sorted(manifest["excluded"]),
        "sentinel": {"must_pass": sp, "must_fail": sf, "salt": salt},
        "candidate_hash": candidate_hash,
        "manifest_hash": manifest_hash,
        "checks_run": meta["parsed_count"],
    }
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(report, fh, indent=2, sort_keys=True)
        fh.write("\n")
    print("verify: %s (%d frozen checks, %d failures)"
          % (verdict, len(manifest["baseline"]), len(failures)))
    return code


if __name__ == "__main__":
    sys.exit(main())
