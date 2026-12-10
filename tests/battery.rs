//! The gate battery: half validation, half adversarial, over
//! fixture fleets. The sentinel pair lives here by name: a
//! `sentinel-pass` member whose card exactly matches its fake
//! live surface (verify MUST agree) and a `sentinel-fail`
//! member whose card omits a served tool (verify MUST
//! disagree, naming the tool). If either behaves otherwise,
//! every other verdict in this battery is void.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

use gunsmith::Config;
use gunsmith::client::{self, ClientFailure};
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
        # The real fleet's shape: serverInfo rides inside _meta.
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

const LEGACY_SERVER: &str = r#"
import sys, json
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
    if method == "initialize":
        print(json.dumps({"jsonrpc": "2.0", "id": req["id"],
                          "error": {"code": -32022, "message": "Unsupported protocol version",
                                    "data": {"requested": "2026-07-28",
                                             "supported": ["2025-06-18"]}}}), flush=True)
    else:
        print(json.dumps({"jsonrpc": "2.0", "id": req["id"],
                          "error": {"code": -32601, "message": "method not found"}}), flush=True)
"#;

const SILENT_SERVER: &str = "import time\ntime.sleep(30)\n";

fn fixture_root(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gunsmith-battery-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn card_json(name: &str, version: &str, command: &str, args: &[&str], tools: &[&str]) -> String {
    json!({
        "name": name,
        "description": format!("{name} fixture member."),
        "version": version,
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

/// Build a fixture fleet: sentinel-pass, sentinel-fail, broken
/// (malformed card), ghost (manifest-only, no /opt dir).
fn build_fleet(tag: &str) -> (PathBuf, Config) {
    let root = fixture_root(tag);
    let opt = root.join("opt");
    let fake = root.join("fake_server.py");
    write(&fake, FAKE_SERVER);
    let fake_str = fake.display().to_string();

    // sentinel-pass: card declares exactly what the fake serves.
    let sp = opt.join("sentinel-pass");
    write(&sp.join("bin").join("sentinel-pass"), "#!/bin/sh\n");
    write(
        &sp.join("specs").join("agent-card.json"),
        &card_json(
            "Alpha",
            "1.2.3",
            "/usr/bin/python3",
            &[&fake_str, "alpha_one,alpha_two"],
            &["alpha_one", "alpha_two"],
        ),
    );
    // sentinel-fail: card omits alpha_two, which the fake serves.
    let sf = opt.join("sentinel-fail");
    write(&sf.join("bin").join("sentinel-fail"), "#!/bin/sh\n");
    write(
        &sf.join("specs").join("agent-card.json"),
        &card_json(
            "Alpha",
            "1.2.3",
            "/usr/bin/python3",
            &[&fake_str, "alpha_one,alpha_two"],
            &["alpha_one"],
        ),
    );
    // broken: malformed card JSON.
    let br = opt.join("broken");
    write(&br.join("bin").join("broken"), "#!/bin/sh\n");
    write(&br.join("specs").join("agent-card.json"), "{not json");

    let manifest = root.join("MANIFEST.md");
    write(
        &manifest,
        "# MANIFEST\n\n## 1. Per-member sections\n\n\
         ### sentinel-pass — INSTALLED\n### sentinel-fail — INSTALLED\n\
         ### broken — INSTALLED\n### ghost — QUEUED\n",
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

// ---------- validation half ----------

#[test]
fn census_reads_the_fixture_fleet() {
    let (_root, cfg) = build_fleet("census");
    let report = ops::fleet_census(&cfg).unwrap();
    assert_eq!(report["member_count"], 4);
    let members = report["members"].as_array().unwrap();
    let by_name = |n: &str| members.iter().find(|m| m["name"] == n).unwrap().clone();
    assert_eq!(by_name("sentinel-pass")["card"]["state"], "present");
    assert_eq!(by_name("broken")["card"]["state"], "malformed");
    assert_eq!(by_name("ghost")["install_state"], "no-dir");
}

#[test]
fn sentinel_pass_member_agrees() {
    let (_root, cfg) = build_fleet("pass");
    let report = ops::card_verify(&cfg, &json!({"member": "sentinel-pass"})).unwrap();
    assert_eq!(report["verdict"], "agree", "{report}");
    assert_eq!(report["session"], "discover");
}

#[test]
fn skill_census_validates_fixture_skills() {
    let (root, cfg) = build_fleet("skills");
    let good = root.join("custom-skills").join("local-alpha");
    write(
        &good.join("SKILL.md"),
        "---\nname: local-alpha\ndescription: A fine fixture skill.\n---\nBody names `alpha_one`.\n",
    );
    let report = ops::skill_census(&cfg).unwrap();
    assert_eq!(report["skill_count"], 1);
    assert_eq!(report["malformed_count"], 0);
    let verify = ops::skill_verify(&cfg, &json!({"skill": "local-alpha"})).unwrap();
    assert_eq!(verify["verdict"], "well-formed");
    assert_eq!(verify["referenced_tools"].as_array().unwrap().len(), 1);
}

// ---------- adversarial half ----------

#[test]
fn sentinel_fail_member_disagrees_and_names_the_tool() {
    let (_root, cfg) = build_fleet("fail");
    let report = ops::card_verify(&cfg, &json!({"member": "sentinel-fail"})).unwrap();
    assert_eq!(report["verdict"], "disagree", "{report}");
    let diffs = report["diffs"].as_array().unwrap();
    assert!(
        diffs
            .iter()
            .any(|d| d["field"] == "tool alpha_two" && d["verdict"] == "live-only"),
        "{diffs:?}"
    );
}

#[test]
fn malformed_card_fails_closed() {
    let (_root, cfg) = build_fleet("malformed");
    let report = ops::card_verify(&cfg, &json!({"member": "broken"})).unwrap();
    assert_eq!(report["verdict"], "unverifiable");
}

#[test]
fn legacy_refusal_is_classified_not_retried() {
    let root = fixture_root("legacy");
    let script = root.join("legacy.py");
    write(&script, LEGACY_SERVER);
    let err = client::fetch_stdio(
        "/usr/bin/python3",
        &[script.display().to_string()],
        Duration::from_secs(5),
    )
    .unwrap_err();
    assert!(
        matches!(err, ClientFailure::RefusedLegacy { .. }),
        "{err:?}"
    );
}

#[test]
fn silent_server_times_out() {
    let root = fixture_root("silent");
    let script = root.join("silent.py");
    write(&script, SILENT_SERVER);
    let err = client::fetch_stdio(
        "/usr/bin/python3",
        &[script.display().to_string()],
        Duration::from_millis(800),
    )
    .unwrap_err();
    assert!(matches!(err, ClientFailure::Timeout(_)), "{err:?}");
}

#[test]
fn skill_with_mismatched_name_is_malformed() {
    let (root, cfg) = build_fleet("badskill");
    let bad = root.join("custom-skills").join("local-wrong");
    write(
        &bad.join("SKILL.md"),
        "---\nname: local-other\ndescription: Name does not match the directory.\n---\nBody.\n",
    );
    let report = ops::skill_census(&cfg).unwrap();
    assert_eq!(report["malformed_count"], 1);
}

#[test]
fn regenerate_refuses_cli_and_missing_members() {
    let (_root, cfg) = build_fleet("regen");
    // ghost is not installed: typed refusal, not a panic.
    let err = ops::card_regenerate(&cfg, &json!({"member": "ghost"})).unwrap_err();
    assert_eq!(err.code, "GUN-NOT-INSTALLED");
    // unknown member: typed refusal.
    let err = ops::card_verify(&cfg, &json!({"member": "nobody"})).unwrap_err();
    assert_eq!(err.code, "GUN-NO-SUCH-MEMBER");
    let _: &Value = &json!(null);
}
