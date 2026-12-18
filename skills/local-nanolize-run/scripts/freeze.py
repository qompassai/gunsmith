#!/usr/bin/env python3
"""freeze — snapshot a check suite under verifier control (nano-freeze/1).

Copies the check suite into the freeze directory, hashes every check
file, runs the suite on the ORIGINAL tree (twice; a check that does
not pass both runs is excluded and recorded, never silently dropped),
and writes freeze-manifest.json binding: check-file hashes, the
baseline (per-check expected result), the capability census hash, and
the knock-out census outcome.

Refusals (fail-closed, exit 1):
  - the knock-out report is missing, stale (capabilities or check
    hashes no longer match), or shows an UNDETECTED leaf — a suite
    that cannot see a capability die does not freeze;
  - the baseline runs disagree with the runner's own test count
    (harness output unreadable — nothing freezes on a dead harness).

Usage:
  freeze.py --repo DIR --capabilities FILE --knockout-report FILE
            --out FREEZE_DIR [--checks-dir checks] [--runs 2]
"""

import argparse
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nano_common as nc


def refuse(msg):
    print("freeze: REFUSED — %s" % msg, file=sys.stderr)
    return 1


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--repo", required=True)
    ap.add_argument("--capabilities", required=True)
    ap.add_argument("--knockout-report", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--checks-dir", default="checks")
    ap.add_argument("--runs", type=int, default=2)
    args = ap.parse_args(argv)

    caps_data = nc.load_capabilities(args.capabilities)
    check_rels = [r for r in nc.tree_files(args.repo)
                  if r.split(os.sep)[0] == args.checks_dir]
    if not check_rels:
        return refuse("no check files under %s/" % args.checks_dir)
    check_hashes, checks_hash = nc.hash_tree(args.repo, check_rels)

    with open(args.knockout_report, "r", encoding="utf-8") as fh:
        knockout = json.load(fh)
    if knockout.get("capabilities_hash") != nc.capabilities_hash(args.capabilities):
        return refuse("knock-out report is stale: capabilities file changed "
                      "since the census ran")
    if knockout.get("checks_hash") != checks_hash:
        return refuse("knock-out report is stale: check suite changed "
                      "since the census ran")
    if knockout.get("undetected"):
        return refuse("knock-out census has undetected leaves: %s — the "
                      "suite cannot see these capabilities die; strengthen "
                      "the checks first"
                      % ", ".join(knockout["undetected"]))

    runs = []
    for _ in range(args.runs):
        results, meta = nc.run_suite(args.repo, args.checks_dir)
        if not meta["parse_complete"]:
            return refuse("baseline run output unreadable (parsed %d of %s "
                          "tests) — harness failure, nothing freezes"
                          % (meta["parsed_count"], meta["ran_count"]))
        runs.append(results)
    all_ids = sorted({tid for run in runs for tid in run})
    baseline, excluded = {}, {}
    for tid in all_ids:
        states = [run.get(tid) for run in runs]
        if all(s == "ok" for s in states):
            baseline[tid] = "ok"
        elif len(set(states)) > 1:
            excluded[tid] = "flaky on the original: %s" % "/".join(
                str(s) for s in states)
        else:
            excluded[tid] = "does not pass on the original: %s" % states[0]
    if not baseline:
        return refuse("no check passes on the original — nothing to freeze")

    os.makedirs(args.out, exist_ok=True)
    frozen_checks = os.path.join(args.out, args.checks_dir)
    if os.path.exists(frozen_checks):
        import shutil
        shutil.rmtree(frozen_checks)
    nc.copy_tree(os.path.join(args.repo, args.checks_dir), frozen_checks)

    _, source_hash = nc.hash_tree(args.repo)
    whitelist_hashes = {}
    for rel in caps_data.get("whitelist", []):
        path = os.path.join(args.repo, rel)
        if os.path.exists(path):
            whitelist_hashes[rel] = nc.sha256_file(path)
    manifest = {
        "format": "nano-freeze/1",
        "repo": os.path.basename(os.path.abspath(args.repo)),
        "capabilities_hash": nc.capabilities_hash(args.capabilities),
        "capabilities": [c["name"] for c in caps_data["capabilities"]],
        "checks_dir": args.checks_dir,
        "check_hashes": check_hashes,
        "checks_hash": checks_hash,
        "baseline": baseline,
        "excluded": excluded,
        "knockout": {leaf["name"]: leaf["detected"]
                     for leaf in knockout["leaves"]},
        "whitelist_hashes": whitelist_hashes,
        "original_tree_hash": source_hash,
    }
    with open(os.path.join(args.out, "freeze-manifest.json"), "w",
              encoding="utf-8") as fh:
        json.dump(manifest, fh, indent=2, sort_keys=True)
        fh.write("\n")
    print("freeze: froze %d checks (%d excluded) from %s"
          % (len(baseline), len(excluded), manifest["repo"]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
