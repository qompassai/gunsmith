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

// ---------- co-located servers (the member-root slot) ----------

/// A card for a co-located fixture server: the fleet card shape
/// plus the registryName its server.json carries (the join
/// invariant verify checks).
fn colocated_card_json(
    name: &str,
    version: &str,
    command: &str,
    args: &[&str],
    tools: &[&str],
    registry_name: &str,
) -> String {
    let mut card: Value = serde_json::from_str(&card_json(name, version, command, args, tools))
        .expect("fixture card parses");
    card["capabilities"]["extensions"][0]["params"]["registryName"] = json!(registry_name);
    card.to_string()
}

/// Extend a fixture fleet with a root member ("host") carrying
/// co-located servers under its specs dir:
/// - "host-tool": its own card pair + its own binary in the
///   root's bin/ (an executable copy of the fake server), and
/// - "host-missing": a declaration whose binary does not exist,
/// - "sentinel-pass": a declaration re-using an enrolled name
///   (skipped — first enrolment wins),
/// - "host-data": a specs subdirectory with data but no card
///   (not a declaration, never enrolled).
fn build_colocated_fleet(tag: &str) -> (PathBuf, Config) {
    use std::os::unix::fs::PermissionsExt;
    let (root, cfg) = build_fleet(tag);
    let opt = cfg.opt_root.clone();
    let fake_str = root.join("fake_server.py").display().to_string();
    let host = opt.join("host");
    write(&host.join("bin").join("host"), "#!/bin/sh\n");
    // host-tool's own binary: the fake server itself, executable.
    let tool_bin = host.join("bin").join("host-tool");
    write(&tool_bin, &format!("#!/usr/bin/python3\n{FAKE_SERVER}"));
    std::fs::set_permissions(&tool_bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    let tool_cmd = tool_bin.display().to_string();
    write(
        &host.join("specs").join("agent-card.json"),
        &card_json(
            "Alpha",
            "1.2.3",
            "/usr/bin/python3",
            &[&fake_str, "host_one"],
            &["host_one"],
        ),
    );
    write(
        &host.join("specs").join("host-tool").join("agent-card.json"),
        &colocated_card_json(
            "Alpha",
            "1.2.3",
            &tool_cmd,
            &["tool_one,tool_two"],
            &["tool_one", "tool_two"],
            "io.github.NTRanch/host-tool",
        ),
    );
    write(
        &host.join("specs").join("host-tool").join("server.json"),
        &json!({"name": "io.github.NTRanch/host-tool", "version": "1.2.3"}).to_string(),
    );
    // host-missing: the declaration names a binary that is not
    // in the root's bin/.
    let missing_cmd = host.join("bin").join("host-missing").display().to_string();
    write(
        &host.join("specs").join("host-missing").join("agent-card.json"),
        &card_json("Alpha", "1.2.3", &missing_cmd, &[], &["missing_one"]),
    );
    // A co-located declaration re-using an enrolled root name.
    write(
        &host.join("specs").join("sentinel-pass").join("agent-card.json"),
        &card_json("Alpha", "1.2.3", "/usr/bin/python3", &[&fake_str, "x"], &["x"]),
    );
    // Data, not a declaration.
    write(&host.join("specs").join("host-data").join("data.json"), "{}");
    (root, cfg)
}

#[test]
fn colocated_servers_enrol_under_their_root() {
    let (_root, cfg) = build_colocated_fleet("colocated-census");
    let report = ops::fleet_census(&cfg).unwrap();
    // 4 base members + host + host-tool + host-missing = 7;
    // host-data is not a declaration; the sentinel-pass
    // declaration is skipped (name already enrolled).
    assert_eq!(report["member_count"], 7, "{report}");
    assert_eq!(report["root_count"], 5, "{report}");
    assert_eq!(report["colocated_count"], 2, "{report}");
    let detail = report["detail"].as_array().unwrap();
    let by_name = |n: &str| detail.iter().find(|m| m["name"] == n).unwrap().clone();
    let tool = by_name("host-tool");
    assert_eq!(tool["roster_source"], "colocated");
    assert_eq!(tool["root"], "host");
    assert_eq!(tool["install_state"], "installed");
    assert_eq!(tool["bins"], json!(["host-tool"]));
    assert_eq!(tool["card"]["state"], "present");
    assert_eq!(tool["card"]["declared_tools"], 2);
    assert_eq!(tool["server_json"]["present"], true);
    let host = by_name("host");
    assert_eq!(host["root"], Value::Null);
    assert_eq!(host["colocated"], json!(["host-missing", "host-tool"]));
    assert_eq!(by_name("sentinel-pass")["root"], Value::Null);
}

#[test]
fn colocated_member_verifies_against_its_own_surface() {
    let (_root, cfg) = build_colocated_fleet("colocated-verify");
    let report = ops::card_verify(&cfg, &json!({"member": "host-tool"})).unwrap();
    assert_eq!(report["verdict"], "agree", "{report}");
    assert_eq!(report["live"]["tools"], json!(["tool_one", "tool_two"]));
    // The root's own surface is judged on its own card, not on
    // the union with its co-located servers.
    let report = ops::card_verify(&cfg, &json!({"member": "host"})).unwrap();
    assert_eq!(report["verdict"], "agree", "{report}");
    assert_eq!(report["live"]["tools"], json!(["host_one"]));
}

#[test]
fn colocated_missing_binary_fails_closed() {
    let (_root, cfg) = build_colocated_fleet("colocated-missing");
    let report = ops::fleet_census(&cfg).unwrap();
    let detail = report["detail"].as_array().unwrap();
    let missing = detail.iter().find(|m| m["name"] == "host-missing").unwrap();
    assert_eq!(missing["install_state"], "dir-empty", "{missing}");
    assert_eq!(missing["card"]["state"], "disagreeing", "{missing}");
    // Verify cannot reach a live surface: a hard failure, not
    // an agree and not a silent skip.
    assert!(ops::card_verify(&cfg, &json!({"member": "host-missing"})).is_err());
    // Regeneration refuses by name before writing anything.
    let err = ops::card_regenerate(&cfg, &json!({"member": "host-missing"})).unwrap_err();
    assert_eq!(err.code, "GUN-NOT-INSTALLED");
}

#[test]
fn colocated_regenerate_writes_its_own_specs_dir() {
    let (root, cfg) = build_colocated_fleet("colocated-regen");
    // The root's mirror: a co-located server's repo of record
    // is its root's repo.
    std::fs::create_dir_all(root.join("mirrors").join("host")).unwrap();
    let host_card_path = cfg
        .opt_root
        .join("host")
        .join("specs")
        .join("agent-card.json");
    let host_card_before = std::fs::read_to_string(&host_card_path).unwrap();
    let report = ops::card_regenerate(&cfg, &json!({"member": "host-tool"})).unwrap();
    assert_eq!(report["regenerated"], true, "{report}");
    assert!(
        report["wrote"]
            .as_str()
            .unwrap()
            .ends_with("host/specs/host-tool/agent-card.json"),
        "{report}"
    );
    assert_eq!(report["server_json_restamped"], true, "{report}");
    let staged = root
        .join("mirrors")
        .join("host")
        .join(".well-known")
        .join("host-tool");
    assert!(staged.join("agent-card.json").exists());
    assert!(staged.join("server.json").exists());
    // The root's own card pair is byte-untouched.
    assert_eq!(
        std::fs::read_to_string(&host_card_path).unwrap(),
        host_card_before
    );
    // And the regenerated card still verifies.
    let report = ops::card_verify(&cfg, &json!({"member": "host-tool"})).unwrap();
    assert_eq!(report["verdict"], "agree", "{report}");
}

/// Edit host-tool's card params, regenerate, and hand back the
/// card file's text with the params the edit left behind.
fn regenerate_with_params(tag: &str, edit: impl FnOnce(&mut Value)) -> (String, Value, Value) {
    let (_root, cfg) = build_colocated_fleet(tag);
    let path = cfg.opt_root.join("host/specs/host-tool/agent-card.json");
    let mut card: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    edit(&mut card["capabilities"]["extensions"][0]["params"]);
    write(&path, &card.to_string());
    ops::card_regenerate(&cfg, &json!({"member": "host-tool"})).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let after: Value = serde_json::from_str(&text).unwrap();
    let before = card["capabilities"]["extensions"][0]["params"].clone();
    let after = after["capabilities"]["extensions"][0]["params"].clone();
    (text, before, after)
}

#[test]
fn regenerate_keeps_params_it_does_not_author() {
    // phlow's a2a block, neemu's profiles (no `name`, so not a
    // launch declaration), and keys no generator has heard of.
    let (_, before, after) = regenerate_with_params("params-keep", |p| {
        p["a2a"] =
            json!({"transport": "http-loopback", "skills": 1, "approvalGate": "ask — first"});
        p["defaultProfile"] = json!("core");
        p["profiles"] = json!([{"profile": "core", "description": "Default.",
            "invocation": {"command": "/opt/x", "args": ["--profile", "core"]}}]);
        p["x-unknown"] = json!({"z": [1, 2.5, null, {"b": 1, "a": ""}], "a": false});
        p["x-null"] = Value::Null;
    });
    for key in ["a2a", "defaultProfile", "profiles", "x-unknown", "x-null"] {
        assert!(after.get(key).is_some(), "{key} was dropped");
        assert_eq!(after[key].to_string(), before[key].to_string(), "{key}");
    }
}

#[test]
fn regenerate_never_revives_stale_authored_params() {
    // Adversarial: carrying keys over must not shield a wrong
    // value under a key the generator does author.
    let (text, _, after) = regenerate_with_params("params-stale", |p| {
        p["tools"] = json!(["ghost_tool"]);
        p["interface"] = json!("STALE");
        p["implementation"] = json!("STALE");
        p["registryName"] = json!("io.github.NTRanch/STALE");
        p["invocation"]["protocolEra"] = json!("STALE");
        p["invocation"]["oldFlag"] = json!("STALE");
        p["generatedFrom"] = json!({"generator": "STALE", "sourceCommit": "STALE"});
    });
    assert!(!text.contains("STALE"), "{text}");
    assert!(!text.contains("ghost_tool"), "{text}");
    assert_eq!(after["tools"], json!(["tool_one", "tool_two"]));
}
