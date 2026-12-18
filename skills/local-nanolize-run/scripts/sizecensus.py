#!/usr/bin/env python3
"""sizecensus — source-token accounting per capability (nano-freeze/1).

One measure, both sides: the same deterministic tokeniser counts the
original and the candidate, so a before/after comparison is a property
of the trees, not of the counter. Accounting follows the paper:
source + config tokens; check files and whitelisted files excluded
(whitelisted files pass through a rewrite unchanged and are reported
in the manifest, not the size).

Usage:
  sizecensus.py --repo DIR --capabilities FILE --out REPORT.json
                [--checks-dir checks]
"""

import argparse
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nano_common as nc


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--repo", required=True)
    ap.add_argument("--capabilities", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--checks-dir", default="checks")
    args = ap.parse_args(argv)

    caps_data = nc.load_capabilities(args.capabilities)
    total, per_capability, per_file = nc.count_tokens(
        args.repo, caps_data, args.checks_dir)
    attributed = sum(per_capability.values())
    report = {
        "format": "nano-sizecensus/1",
        "repo": os.path.basename(os.path.abspath(args.repo)),
        "total_tokens": total,
        "per_capability": per_capability,
        "unattributed_tokens": total - attributed,
        "per_file": per_file,
    }
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(report, fh, indent=2, sort_keys=True)
        fh.write("\n")
    print("sizecensus: %s — %d tokens (%s)"
          % (report["repo"], total,
             ", ".join("%s %d" % kv for kv in sorted(per_capability.items()))))
    return 0


if __name__ == "__main__":
    sys.exit(main())
