#!/usr/bin/env python3
"""knockout — per-capability fault-disable census (nano-freeze/1).

For each capability leaf in the capabilities file, copy the ORIGINAL
tree to an isolated directory, disable the leaf (remove its source
paths), and rerun the check suite. A leaf the suite cannot see die is
UNDETECTED: the suite has no check that exercises that capability, and
freeze must refuse until the test designer adds one. This is the
estate's systematic form of the planted control — every selected
leaf, before freezing, not per-gate ad hoc.

Usage:
  knockout.py --repo DIR --capabilities FILE --out REPORT.json
              [--checks-dir checks]

Exit 0 always (the report is the verdict); exit 2 on usage errors.
"""

import argparse
import json
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nano_common as nc


def disable_leaf(tree, cap):
    action = cap.get("disable", {}).get("action", "remove")
    paths = cap.get("disable", {}).get("paths", cap["paths"])
    for rel in paths:
        target = os.path.join(tree, rel)
        if action == "remove":
            if os.path.isdir(target):
                import shutil
                shutil.rmtree(target)
            elif os.path.exists(target):
                os.remove(target)
        elif action == "rename":
            if os.path.exists(target):
                os.rename(target, target + ".disabled")
        else:
            raise ValueError("unknown disable action: %s" % action)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--repo", required=True)
    ap.add_argument("--capabilities", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--checks-dir", default="checks")
    args = ap.parse_args(argv)

    caps_data = nc.load_capabilities(args.capabilities)
    _, checks_hash = nc.hash_tree(
        args.repo, [r for r in nc.tree_files(args.repo)
                    if r.split(os.sep)[0] == args.checks_dir])
    leaves = []
    for cap in caps_data["capabilities"]:
        with tempfile.TemporaryDirectory(prefix="nano-knockout-") as tmp:
            tree = os.path.join(tmp, "tree")
            nc.copy_tree(args.repo, tree)
            disable_leaf(tree, cap)
            results, meta = nc.run_suite(tree, args.checks_dir)
        failing = sorted(t for t, s in results.items() if s != "ok")
        detected = bool(failing) or not meta["parse_complete"]
        leaves.append({
            "name": cap["name"],
            "detected": detected,
            "mode": ("suite-failure" if failing else
                     "collection-or-harness-break" if detected else
                     "undetected"),
            "failing_checks": failing,
        })
    report = {
        "format": "nano-knockout/1",
        "repo": os.path.basename(os.path.abspath(args.repo)),
        "capabilities_hash": nc.capabilities_hash(args.capabilities),
        "checks_hash": checks_hash,
        "leaves": leaves,
        "undetected": [leaf["name"] for leaf in leaves if not leaf["detected"]],
    }
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(report, fh, indent=2, sort_keys=True)
        fh.write("\n")
    print("knockout: %d/%d leaves detected; undetected: %s"
          % (sum(1 for leaf in leaves if leaf["detected"]), len(leaves),
             ", ".join(report["undetected"]) or "none"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
