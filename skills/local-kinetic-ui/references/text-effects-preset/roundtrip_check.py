#!/usr/bin/env python3
"""Round-trip checker for the text-effects-preset/1 model.

Reconstructs every preset's full parameter set from the model files
(schema.json + presets/*.json) and compares it, value for value,
against the independently extracted evidence dumps:

  interface   instance vector vs the preset group's interface defaults
  content     instance content vs the object ID properties
  font_ref    instance font name vs the String to Curves font binding
  finishing   instance WeightedNormal values vs the modifier dump
  materials   fresh defaults + recorded deviations vs the material
              node-parameter dump (every node of every material)
  template    the model's central claim: internal GN node parameters
              are identical across presets except the classified
              deltas recorded in each instance's structure section

Usage: roundtrip_check.py <model_dir> <evidence_dir>
Exit 0 = every check passed. Floats compare exactly (JSON repr
round-trip is bit-exact for these values).
"""
import json
import sys
from pathlib import Path

PRESETS = ["BASIC", "ACTION", "BOLD", "Gold", "Rewayet", "SILVER"]
fails = []


def check(cond, msg):
    if not cond:
        fails.append(msg)
    return cond


def load(d, name):
    return json.loads((Path(d) / name).read_text())


def clean(rec):
    rec = dict(rec)
    rec["props"] = {k: v for k, v in rec["props"].items()
                    if not k.startswith("bl_") and k != "location_absolute"}
    return rec


def main():
    model_dir, ev_dir = sys.argv[1], sys.argv[2]
    schema = load(model_dir, "schema.json")
    params = schema["parameters"]
    order = sorted(params.values(), key=lambda r: r["index"])
    fresh = load(ev_dir, "mat-FRESH.json")["fresh_nodes"]
    gn2 = {}
    for p in PRESETS:
        d = load(ev_dir, f"gn2-{p}.json")
        gn2[p] = {k: clean(v) for k, v in
                  d["groups"][list(d["groups"])[0]].items()}

    for p in PRESETS:
        inst = load(Path(model_dir) / "presets", f"{p}.json")
        gn = load(ev_dir, f"gn-{p}.json")["gn_modifiers"][0]
        ob = load(ev_dir, f"dump-{p}.json")["objects"][0]
        mat = load(ev_dir, f"mat-{p}.json")["materials"]

        for rec in order:
            got = inst["interface"][rec["id"]]
            want = gn["interface"][rec["index"]].get("default")
            check(got == want,
                  f"{p} interface {rec['id']}: model {got!r} != {want!r}")
            if isinstance(got, (int, float)) and not isinstance(got, bool):
                if rec["min"] is not None:
                    check(rec["min"] <= got,
                          f"{p} interface {rec['id']} below min")
                if rec["max"] is not None:
                    check(got <= rec["max"],
                          f"{p} interface {rec['id']} above max")
        ip = ob["id_props"]
        check(inst["content"] == {
            "text": ip.get("sna_text_input"),
            "use_caps": bool(ip.get("sna_use_caps", 0)),
            "reverse_text": bool(ip.get("sna_reverse_text", 0)),
            "hv_toggle": bool(ip.get("sna_hv_toggle", 0))},
            f"{p} content mismatch")
        stc = gn2[p]["String to Curves"]["inputs"].get("Font")
        check(inst["font_ref"] == stc["ref"], f"{p} font_ref mismatch")
        wn = [m for m in ob["modifiers"]
              if m["type"] == "WEIGHTED_NORMAL"][0]
        check(inst["finishing"]["weighted_normal"] == {
            k: wn[k] for k in ("mode", "weight", "thresh", "keep_sharp",
                               "use_face_influence")},
            f"{p} finishing mismatch")
        slots = [s for s in ob["material_slots"] if s is not None]
        check([m["name"] for m in inst["materials"]] == slots,
              f"{p} material slot order mismatch")
        for minst in inst["materials"]:
            ev_nodes = mat[minst["name"]]
            check(sorted(ev_nodes) == sorted(
                set(ev_nodes) | set(minst["deviations"])),
                f"{p}/{minst['name']} node set mismatch")
            for nname, ev in ev_nodes.items():
                f = fresh[ev["type"]]
                got = {"inputs": dict(f["inputs"]),
                       "props": dict(f["props"])}
                dev = minst["deviations"].get(nname, {})
                got["inputs"].update(dev.get("inputs", {}))
                got["props"].update(dev.get("props", {}))
                if "group_ref" in dev:
                    got["group_ref"] = dev["group_ref"]
                want = {"inputs": ev["inputs"], "props": ev["props"]}
                if "group_ref" in ev:
                    want["group_ref"] = ev["group_ref"]
                check(got == want,
                      f"{p}/{minst['name']}/{nname} reconstruction differs")
        # template claim: shared nodes equal BASIC's except classified
        classified = set(inst["structure"]["shared_node_deltas"])
        for k in set(gn2[p]) & set(gn2["BASIC"]):
            if k in classified:
                continue
            check(gn2[p][k] == gn2["BASIC"][k],
                  f"{p} template claim fails at node {k}")
        check(sorted(set(gn2[p]) - set(gn2["BASIC"])) ==
              inst["structure"]["extra_nodes_vs_basic"],
              f"{p} extra-node record mismatch")
        check(sorted(set(gn2["BASIC"]) - set(gn2[p])) ==
              inst["structure"]["missing_nodes_vs_basic"],
              f"{p} missing-node record mismatch")
        print(f"{p}: checks complete")

    if fails:
        print(f"\nROUND-TRIP FAIL ({len(fails)}):")
        for f in fails[:40]:
            print("  -", f)
        return 1
    print("\nROUND-TRIP PASS: all six presets reconstruct exactly "
          "from the model (interface, content, font_ref, finishing, "
          "materials, template claim).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
