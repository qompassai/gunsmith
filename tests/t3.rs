//! The T3 gate battery (T-D DESIGN.md §9 + the CCR package's
//! S4 requirement), over fixture fleets:
//! - parity: a fetched schema is byte-identical to the served
//!   tool object, and a call corpus validates identically
//!   against the served original and the fetched copy;
//! - display parity: the display schema differs from the full
//!   schema ONLY by the four named §4 elisions (required,
//!   property names, and types survive untouched);
//! - derivation drill: a member whose surface drifts after an
//!   index was taken is named by the diff — the stale fetch is
//!   refused by name, the new surface indexes clean;
//! - adversarial: zero-tool member (empty index + note, never
//!   an omission), fetch of a nonexistent tool (typed refusal
//!   naming what IS served), surface changing between index
//!   and fetch (the drill's second half);
//! - S4: census outputs are index-first (summary lines carry
//!   the routing fields; full detail rides under `detail` and
//!   via the on-demand member fetch).

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

use gunsmith::Config;
use gunsmith::client;
use gunsmith::ops;
use gunsmith::view;

/// A fake member server with three surface variants, chosen by
/// argv: `rich` (two tools, schemas exercising every §4
/// elision), `changed` (the drift variant: alpha_one renamed
/// and re-schematized), `empty` (a valid empty tools/list).
const FAKE_SERVER: &str = r##"
import sys, json
variant = sys.argv[1] if len(sys.argv) > 1 else "rich"
LONG = "x" * 200
RICH = [
  {"name": "alpha_one",
   "description": "Does the alpha thing. More detail follows here.",
   "inputSchema": {"type": "object",
                   "properties": {
                     "mode": {"type": "string", "enum": ["a", "b", "c", "d", "e", "f"]},
                     "count": {"type": "integer"},
                     "sub": {"$ref": "#/$defs/Thing"},
                     "note": {"type": "string", "description": LONG}},
                   "required": ["mode"],
                   "examples": [{"mode": "a"}]}},
  {"name": "alpha_two",
   "description": "Does the second thing.",
   "inputSchema": {"type": "object"}},
]
CHANGED = [
  {"name": "alpha_renamed",
   "description": "Does the alpha thing, renamed.",
   "inputSchema": {"type": "object",
                   "properties": {"mode": {"type": "string"}},
                   "required": ["mode"]}},
  {"name": "alpha_two",
   "description": "Does the second thing.",
   "inputSchema": {"type": "object"}},
]
TOOLS = {"rich": RICH, "changed": CHANGED, "empty": []}[variant]
for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    try:
        req = json.loads(line)
    except Exception:
        continue
    if "id" not in req:
        continue
    method = req.get("method", "")
    if method == "server/discover":
        result = {"supportedVersions": ["2026-07-28"],
                  "_meta": {"io.modelcontextprotocol/serverInfo":
                            {"name": "alpha", "version": "1.2.3"}}}
        print(json.dumps({"jsonrpc": "2.0", "id": req["id"], "result": result}), flush=True)
    elif method == "tools/list":
        print(json.dumps({"jsonrpc": "2.0", "id": req["id"],
                          "result": {"tools": TOOLS}}), flush=True)
    else:
        print(json.dumps({"jsonrpc": "2.0", "id": req["id"],
                          "error": {"code": -32601, "message": "method not found"}}), flush=True)
"##;

fn fixture_root(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gunsmith-t3-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn card_json(command: &str, args: &[&str]) -> String {
    json!({
        "name": "Alpha",
        "description": "fixture member.",
        "version": "1.2.3",
        "capabilities": {"extensions": [{
            "uri": "https://qompass.ai/extensions/mcp-interface/v1",
            "required": false,
            "description": "fixture",
            "params": {
                "implementation": "rmcp",
                "interface": "mcp",
                "invocation": {
                    "command": command,
                    "args": args,
                    "transport": "stdio",
                    "protocolEra": "2026-07-28",
                },
                "tools": ["alpha_one", "alpha_two"],
            },
        }], "pushNotifications": false, "streaming": false},
        "defaultInputModes": ["application/json"],
        "defaultOutputModes": ["application/json"],
        "skills": [],
        "supportedInterfaces": [{
            "url": command,
            "protocolBinding": "https://qompass.ai/extensions/mcp-interface/v1",
            "protocolVersion": "1.0",
        }],
    })
    .to_string()
}

/// Fixture fleet: `alpha` (rich surface) + `empty` (zero
/// tools), plus one fixture skill for the S4 census shape.
fn build_fleet(tag: &str) -> (PathBuf, Config, PathBuf) {
    let root = fixture_root(tag);
    let opt = root.join("opt");
    let fake = root.join("fake_server.py");
    write(&fake, FAKE_SERVER);
    let fake_str = fake.display().to_string();

    let alpha = opt.join("alpha");
    write(&alpha.join("bin").join("alpha"), "#!/bin/sh\n");
    let alpha_card = alpha.join("specs").join("agent-card.json");
    write(
        &alpha_card,
        &card_json("/usr/bin/python3", &[&fake_str, "rich"]),
    );

    let empty = opt.join("empty");
    write(&empty.join("bin").join("empty"), "#!/bin/sh\n");
    write(
        &empty.join("specs").join("agent-card.json"),
        &card_json("/usr/bin/python3", &[&fake_str, "empty"]),
    );

    let skill = root.join("custom-skills").join("local-alpha");
    write(
        &skill.join("SKILL.md"),
        "---\nname: local-alpha\ndescription: A fine fixture skill.\n---\nBody.\n",
    );

    let manifest = root.join("MANIFEST.md");
    write(
        &manifest,
        "# MANIFEST\n\n## 1. Per-member sections\n\n### alpha — INSTALLED\n### empty — INSTALLED\n",
    );
    let cfg = Config {
        opt_root: opt,
        manifest_path: manifest,
        mirror_roots: vec![root.join("mirrors")],
        skills_roots: vec![root.join("custom-skills")],
        catalogue_root: root.join("wannier"),
        data_dir: root.join("data"),
        home: root.clone(),
    };
    (root, cfg, alpha_card)
}

fn direct_surface(cfg: &Config, variant: &str) -> client::LiveSurface {
    let fake = cfg.home.join("fake_server.py");
    client::fetch_stdio(
        "/usr/bin/python3",
        &[fake.display().to_string(), variant.to_string()],
        Duration::from_secs(10),
    )
    .unwrap()
}

// ---------- parity ----------

#[test]
fn fetch_returns_the_served_tool_object_byte_identical() {
    let (_root, cfg, _card) = build_fleet("parity");
    let served = direct_surface(&cfg, "rich");
    let served_tool = served
        .tools
        .iter()
        .find(|t| t.name == "alpha_one")
        .unwrap()
        .raw
        .clone();

    let fetched =
        ops::surface_fetch(&cfg, &json!({"member": "alpha", "tool": "alpha_one"})).unwrap();
    assert_eq!(
        serde_json::to_string(&fetched["full"]).unwrap(),
        serde_json::to_string(&served_tool).unwrap(),
        "fetched full schema must equal the served tool object byte for byte"
    );
    assert_eq!(
        fetched["full_tokens"],
        json!(view::est_tokens(&served_tool))
    );

    // The index's per-tool costs are measured on the same raw
    // objects the member serves.
    let index = ops::surface_index(&cfg, &json!({"member": "alpha"})).unwrap();
    assert_eq!(index["tool_count"], 2);
    let entry = index["index"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["tool"] == "alpha_one")
        .unwrap()
        .clone();
    assert_eq!(entry["full_tokens"], json!(view::est_tokens(&served_tool)));
    assert_eq!(index["counter"], json!(view::TOKEN_COUNTER));
    assert!(
        index["budget"]["index_tokens"].as_u64().unwrap()
            < index["budget"]["full_list_tokens"].as_u64().unwrap(),
        "the index must cost less than the full list it indexes: {index}"
    );
}

/// A deliberately small validator over the fixture's schema
/// subset (object type, required, property types, enum
/// membership) — enough to run a call corpus against a schema
/// and get an accept/reject verdict.
fn validate(schema: &Value, args: &Value) -> bool {
    if schema.get("type").and_then(Value::as_str) == Some("object") {
        let Some(obj) = args.as_object() else {
            return false;
        };
        if let Some(required) = schema.get("required").and_then(Value::as_array) {
            for key in required {
                if obj.get(key.as_str().unwrap_or("")).is_none() {
                    return false;
                }
            }
        }
        if let Some(props) = schema.get("properties").and_then(Value::as_object) {
            for (key, sub) in props {
                if let Some(value) = obj.get(key)
                    && !validate(sub, value)
                {
                    return false;
                }
            }
        }
        return true;
    }
    if let Some(members) = schema.get("enum").and_then(Value::as_array) {
        return members.iter().any(|m| m == args);
    }
    match schema.get("type").and_then(Value::as_str) {
        Some("string") => args.is_string(),
        Some("integer") => args.is_i64() || args.is_u64(),
        Some("boolean") => args.is_boolean(),
        _ => true, // $ref and untyped nodes: accepted by this subset
    }
}

#[test]
fn call_corpus_validates_identically_against_served_and_fetched() {
    let (_root, cfg, _card) = build_fleet("corpus");
    let served = direct_surface(&cfg, "rich");
    let served_schema = served
        .tools
        .iter()
        .find(|t| t.name == "alpha_one")
        .unwrap()
        .raw["inputSchema"]
        .clone();
    let fetched =
        ops::surface_fetch(&cfg, &json!({"member": "alpha", "tool": "alpha_one"})).unwrap();
    let fetched_schema = fetched["full"]["inputSchema"].clone();

    // Half validation, half adversarial.
    let corpus: Vec<(Value, bool)> = vec![
        (json!({"mode": "a"}), true),
        (json!({"mode": "f", "count": 3}), true),
        (json!({"mode": "a", "note": "hi"}), true),
        (json!({}), false),                          // missing required
        (json!({"mode": "zzz"}), false),             // outside the enum
        (json!({"mode": "a", "count": "x"}), false), // wrong type
    ];
    for (args, expected) in &corpus {
        assert_eq!(validate(&served_schema, args), *expected, "served: {args}");
        assert_eq!(
            validate(&fetched_schema, args),
            validate(&served_schema, args),
            "parity broken for {args}"
        );
    }

    // Display parity: the simplified schema keeps the
    // acceptance-relevant structure — required, property names,
    // types — and differs ONLY by the named §4 elisions.
    let display = &fetched["display"]["inputSchema"];
    assert_eq!(display["required"], json!(["mode"]));
    let full_props: Vec<&String> = served_schema["properties"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    let display_props: Vec<&String> = display["properties"].as_object().unwrap().keys().collect();
    assert_eq!(full_props, display_props);
    assert_eq!(display["properties"]["count"]["type"], json!("integer"));
    assert_eq!(
        display["properties"]["mode"]["enum"],
        json!({"$elidedEnumCount": 6})
    );
    assert_eq!(display["properties"]["sub"]["$ref"], json!("<elided:$ref>"));
    assert!(display.get("examples").is_none());
    let note = display["properties"]["note"]["description"]
        .as_str()
        .unwrap();
    assert!(note.ends_with("…[truncated]"), "{note}");
}

// ---------- derivation drill ----------

#[test]
fn drifted_surface_is_named_and_the_new_surface_indexes_clean() {
    let (_root, cfg, alpha_card) = build_fleet("drill");
    let fake = cfg.home.join("fake_server.py");
    let fake_str = fake.display().to_string();

    let before = ops::surface_index(&cfg, &json!({"member": "alpha"})).unwrap();
    let names_before: Vec<&str> = before["index"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["tool"].as_str().unwrap())
        .collect();
    assert!(names_before.contains(&"alpha_one"));

    // Plant the drift: the member's invocation now serves the
    // changed surface (alpha_one renamed, schema changed).
    write(
        &alpha_card,
        &card_json("/usr/bin/python3", &[&fake_str, "changed"]),
    );

    let after = ops::surface_index(&cfg, &json!({"member": "alpha"})).unwrap();
    let names_after: Vec<&str> = after["index"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["tool"].as_str().unwrap())
        .collect();
    assert!(names_after.contains(&"alpha_renamed"));
    assert!(!names_after.contains(&"alpha_one"));
    assert_ne!(
        serde_json::to_string(&before["index"]).unwrap(),
        serde_json::to_string(&after["index"]).unwrap(),
        "the committed-vs-live diff must fail on a drifted surface"
    );

    // The stale name is refused, naming the member's real
    // surface; the renamed tool fetches whole.
    let err =
        ops::surface_fetch(&cfg, &json!({"member": "alpha", "tool": "alpha_one"})).unwrap_err();
    assert_eq!(err.code, "GUN-NO-SUCH-TOOL");
    assert!(err.message.contains("alpha_renamed"), "{}", err.message);
    let renamed =
        ops::surface_fetch(&cfg, &json!({"member": "alpha", "tool": "alpha_renamed"})).unwrap();
    assert_eq!(renamed["full"]["name"], json!("alpha_renamed"));
}

#[test]
fn undrifted_view_regenerates_byte_identical() {
    let (_root, cfg, _card) = build_fleet("stable");
    let a = ops::surface_index(&cfg, &json!({"member": "alpha"})).unwrap();
    let b = ops::surface_index(&cfg, &json!({"member": "alpha"})).unwrap();
    assert_eq!(
        serde_json::to_string(&a).unwrap(),
        serde_json::to_string(&b).unwrap(),
        "same live surface in, same view out — the §5 diff's precondition"
    );
}

// ---------- adversarial ----------

#[test]
fn zero_tool_member_renders_empty_index_with_note() {
    let (_root, cfg, _card) = build_fleet("empty");
    let view = ops::surface_index(&cfg, &json!({"member": "empty"})).unwrap();
    assert_eq!(view["tool_count"], 0);
    assert_eq!(view["index"].as_array().unwrap().len(), 0);
    assert!(
        view["note"].as_str().unwrap().contains("zero tools"),
        "{view}"
    );
}

#[test]
fn fetch_of_nonexistent_tool_is_a_typed_refusal() {
    let (_root, cfg, _card) = build_fleet("nosuch");
    let err = ops::surface_fetch(&cfg, &json!({"member": "alpha", "tool": "nope"})).unwrap_err();
    assert_eq!(err.code, "GUN-NO-SUCH-TOOL");
    assert!(err.message.contains("alpha_one"), "{}", err.message);
    assert!(err.message.contains("alpha_two"), "{}", err.message);
}

// ---------- S4: census shapes are index-first ----------

#[test]
fn census_outputs_are_index_first_with_detail_on_demand() {
    let (_root, cfg, _card) = build_fleet("s4");
    let census = ops::fleet_census(&cfg).unwrap();
    let members = census["members"].as_array().unwrap();
    assert_eq!(members.len(), 2);
    for line in members {
        // The battery's paths survive in the summary line.
        assert!(line["card"]["state"].is_string(), "{line}");
        assert!(line["install_state"].is_string(), "{line}");
        // …and the heavy fields do NOT ride in the summary.
        assert!(line.get("reasons").is_none(), "{line}");
        assert!(line.get("bins").is_none(), "{line}");
        assert!(line["card"].get("reasons").is_none(), "{line}");
    }
    let detail = census["detail"].as_array().unwrap();
    assert_eq!(detail.len(), members.len());
    assert!(detail[0]["card"]["reasons"].is_array());

    // Detail for one member is one call away, and equals the
    // census's own detail object for that member.
    let one = ops::fleet_member(&cfg, &json!({"member": "alpha"})).unwrap();
    let from_census = detail
        .iter()
        .find(|d| d["name"] == "alpha")
        .unwrap()
        .clone();
    assert_eq!(one["member"], from_census);

    let skills = ops::skill_census(&cfg).unwrap();
    assert_eq!(skills["skill_count"], 1);
    let line = &skills["skills"].as_array().unwrap()[0];
    assert_eq!(line["name"], json!("local-alpha"));
    assert!(line.get("issues").is_none(), "{line}");
    assert_eq!(line["issue_count"], 0);
    assert!(skills["detail"].as_array().unwrap()[0]["issues"].is_array());
}
