//! Census-export battery (T0): half validation, half
//! adversarial, over a fixture fleet. The export must reproduce
//! the census surfaces it joins — fleet census, card verdicts,
//! surface budgets, verbatim server.json, skill census + verify
//! verdicts — with no field a census surface did not produce,
//! and a member that cannot be probed must be carried with its
//! failure named, never dropped.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use gunsmith::Config;
use gunsmith::client;
use gunsmith::export;
use gunsmith::ops;

const FAKE_SERVER: &str = r#"
import sys, json
tools = sys.argv[1].split(",") if len(sys.argv) > 1 and sys.argv[1] else []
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
        result = {"tools": [{"name": t, "description": "fake tool " + t,
                             "inputSchema": {"type": "object"}} for t in tools]}
        print(json.dumps({"jsonrpc": "2.0", "id": req["id"], "result": result}), flush=True)
    elif method == "ping":
        print(json.dumps({"jsonrpc": "2.0", "id": req["id"], "result": {}}), flush=True)
    else:
        print(json.dumps({"jsonrpc": "2.0", "id": req["id"],
                          "error": {"code": -32601, "message": "method not found"}}), flush=True)
"#;

fn fixture_root(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gunsmith-export-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn card_json(name: &str, command: &str, args: &[&str], tools: &[&str]) -> String {
    json!({
        "name": name,
        "description": format!("{name} fixture member."),
        "version": "1.2.3",
        "capabilities": {"extensions": [{
            "uri": "https://qompass.ai/extensions/mcp-interface/v1",
            "required": false,
            "description": "fixture",
            "params": {
                "registryName": "ai.qompass/alpha",
                "implementation": "rmcp",
                "interface": "mcp",
                "invocation": {
                    "command": command,
                    "args": args,
                    "transport": "stdio",
                    "protocolEra": "2026-07-28",
                },
                "tools": tools,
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

const SERVER_JSON: &str = r#"{"$schema": "https://static.modelcontextprotocol.io/schemas/2025-12-11/server.schema.json", "name": "ai.qompass/alpha", "title": "Alpha", "description": "Alpha fixture server.", "version": "1.2.3", "packages": []}"#;

/// Fixture fleet: `sentinel-pass` and `sentinel-twin` serving
/// the identical tool surface (the A4 overlap pair), `broken`
/// with a malformed card, `ghost` manifest-only — plus one
/// well-formed skill.
fn build_fleet(tag: &str) -> (PathBuf, Config) {
    let root = fixture_root(tag);
    let opt = root.join("opt");
    let fake = root.join("fake_server.py");
    write(&fake, FAKE_SERVER);
    let fake_str = fake.display().to_string();

    for member in ["sentinel-pass", "sentinel-twin"] {
        let dir = opt.join(member);
        write(&dir.join("bin").join(member), "#!/bin/sh\n");
        write(
            &dir.join("specs").join("agent-card.json"),
            &card_json(
                "Alpha",
                "/usr/bin/python3",
                &[&fake_str, "alpha_one,alpha_two"],
                &["alpha_one", "alpha_two"],
            ),
        );
    }
    write(
        &opt.join("sentinel-pass").join("specs").join("server.json"),
        SERVER_JSON,
    );
    let broken = opt.join("broken");
    write(&broken.join("bin").join("broken"), "#!/bin/sh\n");
    write(&broken.join("specs").join("agent-card.json"), "{not json");

    let manifest = root.join("MANIFEST.md");
    write(
        &manifest,
        "# MANIFEST\n\n## 1. Per-member sections\n\n\
         ### sentinel-pass — INSTALLED\n### sentinel-twin — INSTALLED\n\
         ### broken — INSTALLED\n### ghost — QUEUED\n",
    );
    let skill = root.join("custom-skills").join("local-alpha");
    write(
        &skill.join("SKILL.md"),
        "---\nname: local-alpha\ndescription: A fine fixture skill.\n---\nBody names `alpha_one`.\n",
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
    (root, cfg)
}

fn export(cfg: &Config) -> Value {
    export::census_export(cfg, &json!({"generated_at": "2026-12-09T00:00:00Z"})).unwrap()
}

fn member_entry<'a>(doc: &'a Value, name: &str) -> &'a Value {
    doc["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "mcp-member" && e["name"] == name)
        .unwrap()
}

// ---------- validation half ----------

#[test]
fn export_envelope_and_join_are_complete() {
    let (_root, cfg) = build_fleet("envelope");
    let doc = export(&cfg);
    assert_eq!(doc["format"], "gunsmith-census-export/1");
    assert_eq!(doc["snapshot"]["census_tool"], "gunsmith");
    assert_eq!(doc["snapshot"]["census_version"], env!("CARGO_PKG_VERSION"));
    let source_id = doc["snapshot"]["source_snapshot_id"].as_str().unwrap();
    assert!(source_id.starts_with("sha256:") && source_id.len() == 7 + 64);

    // The census sections are the census ops' own outputs.
    assert_eq!(doc["fleet_census"], ops::fleet_census(&cfg).unwrap());
    assert_eq!(doc["skill_census"], ops::skill_census(&cfg).unwrap());
    assert_eq!(doc["summary"]["member_count"], 4);
    assert_eq!(doc["summary"]["skill_count"], 1);

    // Member entry: verdict + budget from the one live surface.
    let pass = member_entry(&doc, "sentinel-pass");
    assert_eq!(pass["card_verify"]["verdict"], "agree", "{pass}");
    assert_eq!(pass["surface_index"]["tool_count"], 2);
    assert!(
        pass["surface_index"]["budget"]["full_list_tokens"]
            .as_u64()
            .unwrap()
            > 0
    );
    // server.json of record, verbatim.
    assert_eq!(
        pass["server_json"],
        serde_json::from_str::<Value>(SERVER_JSON).unwrap()
    );
    assert_eq!(pass["census"]["card"]["state"], "present");

    // Skill entry: census facts + verify verdict.
    let skill = doc["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "skill")
        .unwrap();
    assert_eq!(skill["verify"]["verdict"], "well-formed");
    assert_eq!(skill["census"]["format_ok"], true);
}

#[test]
fn export_is_byte_identical_from_the_same_census_state() {
    let (_root, cfg) = build_fleet("deterministic");
    let a = export(&cfg);
    let b = export(&cfg);
    assert_eq!(
        serde_json::to_string(&a).unwrap(),
        serde_json::to_string(&b).unwrap()
    );
    // And the identity survives a different envelope timestamp.
    let c = export::census_export(&cfg, &json!({"generated_at": "2027-01-01T00:00:00Z"})).unwrap();
    assert_eq!(
        a["snapshot"]["source_snapshot_id"],
        c["snapshot"]["source_snapshot_id"]
    );
}

#[test]
fn overlap_findings_name_the_identical_pair() {
    let (_root, cfg) = build_fleet("overlap");
    let doc = export(&cfg);
    let pairs = doc["overlap_findings"]["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), 1, "{}", doc["overlap_findings"]);
    assert_eq!(
        pairs[0]["members"],
        json!(["sentinel-pass", "sentinel-twin"])
    );
    assert_eq!(pairs[0]["jaccard"], 1.0);
    assert_eq!(doc["overlap_findings"]["threshold"], 0.5);
    assert_eq!(doc["summary"]["overlap_pair_count"], 1);
}

// ---------- adversarial half ----------

#[test]
fn malformed_and_absent_members_are_carried_not_dropped() {
    let (_root, cfg) = build_fleet("adversarial");
    let doc = export(&cfg);
    let broken = member_entry(&doc, "broken");
    assert_eq!(broken["card_verify"]["verdict"], "unverifiable");
    assert!(broken["surface_error"]["code"].is_string());
    let ghost = member_entry(&doc, "ghost");
    assert_eq!(ghost["census"]["install_state"], "no-dir");
    assert_eq!(ghost["server_json"], Value::Null);
    // Every census member appears exactly once as an entry.
    let member_entries = doc["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "mcp-member")
        .count();
    assert_eq!(member_entries, 4);
}

#[test]
fn export_of_an_empty_fleet_is_an_empty_snapshot_not_an_error() {
    let root = fixture_root("empty");
    let manifest = root.join("MANIFEST.md");
    write(&manifest, "# MANIFEST\n");
    let cfg = Config {
        opt_root: root.join("opt"),
        manifest_path: manifest,
        mirror_roots: vec![root.join("mirrors")],
        skills_roots: vec![root.join("custom-skills")],
        catalogue_root: root.join("wannier"),
        data_dir: root.join("data"),
        home: root.clone(),
    };
    let doc = export(&cfg);
    assert_eq!(doc["summary"]["member_count"], 0);
    assert_eq!(doc["entries"].as_array().unwrap().len(), 0);
}

// ---------- server face ----------

#[test]
fn server_face_lists_census_export() {
    let live = client::fetch_stdio(
        env!("CARGO_BIN_EXE_gunsmith"),
        &[],
        std::time::Duration::from_secs(10),
    )
    .unwrap();
    let names: Vec<&str> = live.tools.iter().map(|t| t.name.as_str()).collect();
    assert!(names.contains(&"census_export"), "{names:?}");
    assert_eq!(names.len(), gunsmith::ops::OWN_TOOLS.len());
}
