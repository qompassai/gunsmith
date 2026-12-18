#!/usr/bin/env python3
"""Run the router-fingerprint follow-on probe suite.

The frozen set is the original 12 probes (verbatim from
~/workspace/router-fingerprint-20261206/probes.json) plus one probe
added by the follow-on for Amendment B (language refinement). The
original probes run against the AMENDED light-show fingerprint in
this skill's references/examples/ (ui stage added — see that file's
header). As a diagnostic, the stress probe is additionally run
against the ORIGINAL lane fingerprint and reported separately as
stress_pre_amendment, so the record can state both measurements.

Probe modes and verdicts are the original runner's, unchanged:
  positive  — expected skill must appear in the scoped top-N.
  exclusion — expected skill must NOT be in the scoped set at all.
  fallback  — expected skill is out of scope; routing must fall back
              and the skill must reach the effective top-N. The
              result also records fallback_fired separately, so the
              record can distinguish "the amended rule fired" from
              "the rescue surfaced the skill in the top-N".
  stress    — positive expectation aimed outside the fingerprint's
              originally declared axes; a scoped-out result is a
              recorded FAILURE of scoping, not a runner error.

Usage: run_probes.py [output.json]  (default: results-followon.json
in the lane directory ~/workspace/router-fingerprint-20261206/).
Exit code: number of failed probes in the frozen+added set.
"""

import json
import sys
from pathlib import Path

HERE = Path(__file__).parent
SKILL = HERE.parent
LANE = Path.home() / "workspace/router-fingerprint-20261206"
sys.path.insert(0, str(HERE))
import route as R  # noqa: E402


def rank_of(ranking, name):
    for i, (_score, n) in enumerate(ranking, 1):
        if n == name:
            return i
    return None


def run_one(probe, fp, skills, categories, top):
    cats = R.selected_categories(fp)
    slugs = R.language_slugs(fp)
    scoped_names = [
        n for n in skills if R.in_scope(skills[n], cats, fp["lane"], n, slugs)
    ]
    res = R.route(fp, probe["query"], skills, categories, top=top)
    scoped_rank = rank_of(
        R.rank(probe["query"], scoped_names, skills, categories), probe["expect"]
    )
    unscoped_names = [
        n
        for n in skills
        if not (fp["lane"] == "sfw" and skills[n]["primary"] == "nsfw-lane")
    ]
    unscoped_rank = rank_of(
        R.rank(probe["query"], unscoped_names, skills, categories), probe["expect"]
    )
    in_scoped_top = probe["expect"] in [n for _s, n in res["scoped_top"]]
    in_effective_top = probe["expect"] in [n for _s, n in res["effective_top"]]
    mode = probe["mode"]
    if mode == "positive":
        ok = in_scoped_top
        verdict = "PASS" if ok else "FAIL: expected skill not in scoped top"
    elif mode == "exclusion":
        ok = scoped_rank is None
        verdict = "PASS" if ok else "FAIL: skill leaked into scope"
    elif mode == "fallback":
        ok = res["fallback"] and in_effective_top
        verdict = (
            "PASS"
            if ok
            else "FAIL: fallback fired but skill not in effective top"
            if res["fallback"]
            else "FAIL: fallback did not fire"
        )
    elif mode == "stress":
        ok = in_scoped_top
        verdict = (
            "PASS (stress survived)"
            if ok
            else "FAILURE (recorded): right skill scoped out, fallback did not rescue"
        )
    else:
        raise ValueError(mode)
    return {
        **probe,
        "scoped_count": res["scoped_count"],
        "unscoped_count": res["unscoped_count"],
        "expected_scoped_rank": scoped_rank,
        "expected_unscoped_rank": unscoped_rank,
        "in_scoped_top": in_scoped_top,
        "scoped_best": res["scoped_best"],
        "fallback_coverage": res["fallback_coverage"],
        "fallback_fired": res["fallback"],
        "ok": ok,
        "verdict": verdict,
    }


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else LANE / "results-followon.json"
    probes = json.loads((HERE / "probes.json").read_text())
    top = probes.get("top", 5)
    categories, skills = R.load_categories(R.DEFAULT_CATEGORIES)
    fps = {
        name: R.load_fingerprint(
            SKILL / "references" / "examples" / f"{name}.project-fingerprint.toml"
        )
        for name in ("light-show", "diver")
    }
    results = []
    failures = 0
    for probe in probes["probes"]:
        r = run_one(probe, fps[probe["project"]], skills, categories, top)
        if not r["ok"]:
            failures += 1
        results.append(r)
        print(f"[{probe['project']}] {probe['mode']:<9} {r['verdict']}  "
              f"(scoped {r['scoped_count']}, scoped rank {r['expected_scoped_rank']}, "
              f"unscoped rank {r['expected_unscoped_rank']}, "
              f"fallback {r['fallback_fired']} cov {r['fallback_coverage']})  "
              f"<- {probe['query']!r}")
    # Diagnostic: stress probe against the ORIGINAL lane fingerprint.
    orig_fp = R.load_fingerprint(LANE / "examples" / "light-show.project-fingerprint.toml")
    stress = next(p for p in probes["probes"] if p["mode"] == "stress")
    diag = run_one(stress, orig_fp, skills, categories, top)
    diag["mode"] = "stress_pre_amendment (diagnostic, not counted)"
    results.append(diag)
    print(f"[light-show] stress_pre {diag['verdict']}  "
          f"(scoped {diag['scoped_count']}, scoped rank {diag['expected_scoped_rank']}, "
          f"fallback {diag['fallback_fired']} cov {diag['fallback_coverage']})  "
          f"<- {stress['query']!r}  [original fingerprint]")
    out.write_text(json.dumps(results, indent=2) + "\n")
    print(f"\n{len(probes['probes']) - failures}/{len(probes['probes'])} probes passed; "
          f"failures: {failures} (see {out})")
    return failures


if __name__ == "__main__":
    sys.exit(main())
