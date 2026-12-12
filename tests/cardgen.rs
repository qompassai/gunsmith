//! Gates for the cardgen workflow (all three paths, both
//! surfaces, the guidance artefact, and the draft round-trip
//! between the CLI and the MCP tool).
//!
//! Surfaces exercised here: the library core behind the
//! `card_workflow` tool, the CLI wizard (scripted stdin), the
//! CLI binary's non-interactive actions, and a scripted stdio
//! MCP session against the real binary (the Apps protocol
//! proof for the card-studio lives in tests/apps.rs).

use std::io::{BufRead, BufReader, Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{Value, json};

use gunsmith::Config;
use gunsmith::cardgen;

const TIMEOUT: Duration = Duration::from_secs(60);

fn fixture_config(tag: &str) -> (PathBuf, Config) {
    let root = std::env::temp_dir().join(format!(
        "gunsmith-cardgen-{tag}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("data")).unwrap();
    let cfg = Config {
        opt_root: root.join("opt"),
        manifest_path: root.join("MANIFEST.md"),
        mirror_roots: vec![root.join("mirrors")],
        skills_roots: vec![root.join("custom-skills")],
        catalogue_root: root.join("wannier"),
        data_dir: root.join("data"),
        home: root.clone(),
    };
    (root, cfg)
}

fn full_fields() -> Value {
    json!({
        "name": "Testling",
        "description": "A test server for the cardgen gates.",
        "version": "0.1.0",
        "provider.organization": "Qompass AI",
        "provider.url": "https://qompass.ai",
        "documentationUrl": "https://example.com/testling",
        "interface.command": "/opt/testling/bin/testling",
        "registryName": "ai.qompass/testling",
        "skills.0.id": "surface",
        "skills.0.name": "Surface",
        "skills.0.description": "The testling surface (testling_run).",
        "skills.0.tags": "mcp, test",
        "skills.0.examples": "Run the testling surface",
    })
}

// ---------- the artefacts ----------

#[test]
fn catalog_carries_three_paths_taxonomy_and_skeletons() {
    let cat = cardgen::catalog();
    let paths: Vec<&str> = cat["paths"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    assert_eq!(paths, ["template", "category", "blank"]);
    assert!(cat["templates"].as_array().unwrap().len() >= 5);
    // The selector taxonomy, vendored: 12 top-level categories.
    assert_eq!(cat["categories"].as_array().unwrap().len(), 12);
    // A skeleton for every category with at least one server.
    let skels = cat["skeletons"].as_array().unwrap();
    assert_eq!(skels.len(), 12);
    for sk in skels {
        assert!(
            !sk["provenance"]["servers_filed"]
                .as_array()
                .unwrap()
                .is_empty(),
            "skeleton {} files no servers",
            sk["category"]
        );
        assert!(
            !sk["skill_groups"].as_array().unwrap().is_empty(),
            "skeleton {} has no skill groups",
            sk["category"]
        );
    }
}

#[test]
fn guidance_covers_every_walked_field_and_examples_trace() {
    for field in cardgen::WALK_FIELDS {
        if *field == "capabilities" {
            assert!(cardgen::guidance_for("capabilities").is_some());
            continue;
        }
        assert!(
            cardgen::guidance_for(field).is_some(),
            "no guidance for walked field {field}"
        );
    }
    for field in cardgen::SKILL_FIELDS {
        assert!(
            cardgen::guidance_for(field).is_some(),
            "no guidance for skill field {field}"
        );
    }
    assert!(cardgen::guidance_for("registryName").is_some());
    // Every example in the artefact traces to a named real
    // card; the one field with no examples carries the note
    // saying why (no fleet card has one yet — §9 gap).
    let guidance = cardgen::guidance();
    for f in guidance["fields"].as_array().unwrap() {
        let examples = f["examples"].as_array().unwrap();
        if examples.is_empty() {
            assert!(
                f.get("examples_note").is_some(),
                "field {} has neither examples nor the recorded note",
                f["field"]
            );
            continue;
        }
        for e in examples {
            let source = e["source"].as_str().unwrap_or("");
            assert!(
                source.contains("card (/opt/"),
                "example for {} does not name its source card: {source}",
                f["field"]
            );
        }
    }
}

// ---------- the three paths through the workflow op ----------

#[test]
fn template_path_generates_a_valid_card() {
    let (_root, cfg) = fixture_config("template");
    let started = cardgen::workflow(
        &cfg,
        &json!({
            "action": "start", "path": "template", "template": "template-meister",
            "draft": "t1",
            "fields": {
                "name": "Newling",
                "description": "A new server generated from the Meister template.",
                "interface.command": "/opt/newling/bin/newling",
                "registryName": "ai.qompass/newling",
                "documentationUrl": "https://example.com/newling",
            },
        }),
    )
    .unwrap();
    assert_eq!(started["draft_state"]["path"], "template");
    let finished = cardgen::workflow(
        &cfg,
        &json!({"action": "finish", "draft": "t1"}),
    )
    .unwrap();
    assert_eq!(finished["valid"], true);
    let card = &finished["card"];
    assert_eq!(card["name"], "Newling");
    assert_eq!(
        card["supportedInterfaces"][0]["url"],
        "/opt/newling/bin/newling"
    );
    assert!(cardgen::validate_card(card).is_empty());
    // §9-extended fields present on a generated card.
    assert!(card.get("url").is_some());
    assert!(card["provider"]["url"].is_string());
}

#[test]
fn category_path_generates_a_valid_card() {
    let (_root, cfg) = fixture_config("category");
    cardgen::workflow(
        &cfg,
        &json!({
            "action": "start", "path": "category", "category": "agents",
            "draft": "c1",
            "fields": {
                "name": "Agentling",
                "description": "An agents-category server from the skeleton.",
                "version": "0.2.0",
                "interface.command": "/opt/agentling/bin/agentling",
                "registryName": "ai.qompass/agentling",
                "documentationUrl": "https://example.com/agentling",
            },
        }),
    )
    .unwrap();
    let review = cardgen::workflow(&cfg, &json!({"action": "review", "draft": "c1"})).unwrap();
    assert_eq!(
        review["problems"],
        json!([]),
        "category draft should be complete after facts: {}",
        review["problems"]
    );
    let finished = cardgen::workflow(
        &cfg,
        &json!({"action": "finish", "draft": "c1"}),
    )
    .unwrap();
    assert_eq!(finished["valid"], true);
    assert!(cardgen::validate_card(&finished["card"]).is_empty());
}

#[test]
fn blank_path_generates_a_valid_card() {
    let (_root, cfg) = fixture_config("blank");
    cardgen::workflow(
        &cfg,
        &json!({
            "action": "start", "path": "blank", "draft": "b1",
            "fields": full_fields(),
        }),
    )
    .unwrap();
    let finished = cardgen::workflow(
        &cfg,
        &json!({"action": "finish", "draft": "b1"}),
    )
    .unwrap();
    assert_eq!(finished["valid"], true);
    let card = &finished["card"];
    assert_eq!(card["name"], "Testling");
    assert_eq!(card["skills"][0]["examples"][0], "Run the testling surface");
}

#[test]
fn incomplete_draft_is_refused_at_finish() {
    let (_root, cfg) = fixture_config("incomplete");
    cardgen::workflow(
        &cfg,
        &json!({"action": "start", "path": "blank", "draft": "bad"}),
    )
    .unwrap();
    let review = cardgen::workflow(&cfg, &json!({"action": "review", "draft": "bad"})).unwrap();
    assert!(!review["problems"].as_array().unwrap().is_empty());
    assert!(
        cardgen::workflow(&cfg, &json!({"action": "finish", "draft": "bad"})).is_err(),
        "an incomplete draft must not finish"
    );
}

// ---------- the wizard (TUI surface), scripted ----------

#[test]
fn wizard_blank_walk_with_guidance_toggles_preserves_text() {
    let (root, cfg) = fixture_config("wizard");
    // Answers in walk order (capabilities is rendered, not
    // entered). `!guide` before the name toggles the panel
    // off; the pending field is re-prompted and the answer
    // still lands. At review, `!guide` toggles back on.
    let script = [
        "!guide",
        "Testling",
        "A test server for the cardgen wizard gate.",
        "0.1.0",
        "Qompass AI",
        "https://qompass.ai",
        "https://example.com/testling",
        "", // url — defaults to the command at render
        "/opt/testling/bin/testling",
        "", // binding — keep the fleet default
        "", // protocolVersion — keep 1.0
        "ai.qompass/testling",
        "", // input modes — default at render
        "", // output modes — default at render
        // skills group 0
        "surface",
        "Surface",
        "The testling surface (testling_run).",
        "mcp, test",
        "Run the testling surface",
        // no further groups
        "n",
        // review: toggle guidance, then finish
        "!guide",
        "done",
    ];
    let input_text = script.join("\n") + "\n";
    let mut input = Cursor::new(input_text.into_bytes());
    let mut out: Vec<u8> = Vec::new();
    let draft_ref = root.join("wizard-draft.json");
    let card_path = root.join("wizard-card.json");
    let report = cardgen::run_wizard(
        &cfg,
        "blank",
        "",
        draft_ref.to_str().unwrap(),
        &card_path,
        "2026-12-12",
        &mut input,
        &mut out,
    )
    .expect("wizard completes");
    assert_eq!(report["valid"], true);
    let transcript = String::from_utf8(out).unwrap();
    assert!(transcript.contains("guidance off"), "toggle reported");
    assert!(
        transcript.contains("best practice"),
        "guidance panel rendered while on"
    );
    let card: Value =
        serde_json::from_str(&std::fs::read_to_string(&card_path).unwrap()).unwrap();
    assert_eq!(card["name"], "Testling", "entered text survived the toggles");
    assert_eq!(card["skills"][0]["id"], "surface");
    assert!(cardgen::validate_card(&card).is_empty());
    // The draft file the wizard wrote is the shared state:
    // the workflow op (tool surface) can read and re-finish it.
    let shown = cardgen::workflow(
        &cfg,
        &json!({"action": "show", "draft": draft_ref.to_str().unwrap()}),
    )
    .unwrap();
    assert_eq!(shown["draft_state"]["fields"]["name"], "Testling");
    assert_eq!(shown["draft_state"]["guidance_visible"], true);
}

// ---------- cross-surface round-trip: CLI <-> MCP tool ----------

struct Session {
    stdin: std::process::ChildStdin,
    lines: mpsc::Receiver<String>,
    next_id: i64,
    _child: Child,
}

fn spawn_server(root: &Path) -> Session {
    let mut child = Command::new(env!("CARGO_BIN_EXE_gunsmith"))
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", root)
        .env("GUNSMITH_OPT_ROOT", root.join("opt"))
        .env("GUNSMITH_MANIFEST", root.join("MANIFEST.md"))
        .env("GUNSMITH_CATALOGUE_ROOT", root.join("wannier"))
        .env("GUNSMITH_DATA_DIR", root.join("data"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn gunsmith");
    let stdin = child.stdin.take().expect("stdin");
    let stdout = child.stdout.take().expect("stdout");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if tx.send(line.clone()).is_err() {
                        break;
                    }
                }
            }
        }
    });
    Session {
        stdin,
        lines: rx,
        next_id: 0,
        _child: child,
    }
}

fn meta() -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
    })
}

impl Session {
    fn rpc(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        let frame = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let mut line = serde_json::to_string(&frame).unwrap();
        line.push('\n');
        self.stdin.write_all(line.as_bytes()).unwrap();
        self.stdin.flush().unwrap();
        loop {
            let line = self
                .lines
                .recv_timeout(TIMEOUT)
                .unwrap_or_else(|_| panic!("no response to {method} within {TIMEOUT:?}"));
            let frame: Value = serde_json::from_str(&line).expect("response is JSON");
            if frame.get("id").and_then(Value::as_i64) == Some(id) {
                return frame;
            }
        }
    }

    fn call_workflow(&mut self, args: Value) -> Value {
        let frame = self.rpc(
            "tools/call",
            json!({"name": "card_workflow", "arguments": args, "_meta": meta()}),
        );
        let result = frame
            .get("result")
            .unwrap_or_else(|| panic!("no result: {frame}"));
        assert_ne!(
            result.get("isError").and_then(Value::as_bool),
            Some(true),
            "card_workflow errored: {frame}"
        );
        let text = result["content"][0]["text"].as_str().expect("text content");
        serde_json::from_str(text).expect("workflow text is JSON")
    }
}

fn cli(root: &Path, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_gunsmith"))
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", root)
        .env("GUNSMITH_OPT_ROOT", root.join("opt"))
        .env("GUNSMITH_MANIFEST", root.join("MANIFEST.md"))
        .env("GUNSMITH_CATALOGUE_ROOT", root.join("wannier"))
        .env("GUNSMITH_DATA_DIR", root.join("data"))
        .args(args)
        .output()
        .expect("run gunsmith CLI");
    assert!(
        output.status.success(),
        "CLI {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn draft_round_trips_between_cli_and_mcp_tool() {
    let (root, _cfg) = fixture_config("roundtrip");
    std::fs::create_dir_all(root.join("opt")).unwrap();
    std::fs::write(root.join("MANIFEST.md"), "# MANIFEST\n").unwrap();
    std::fs::create_dir_all(root.join("wannier")).unwrap();
    let draft_path = root.join("shared-draft.json");
    let draft_ref = draft_path.to_str().unwrap();

    // Surface A (CLI): start a blank draft and set two fields.
    let started: Value = serde_json::from_str(&cli(
        &root,
        &["cardgen", "start", "--path", "blank", "--draft", draft_ref],
    ))
    .unwrap();
    assert_eq!(started["draft_state"]["path"], "blank");
    cli(
        &root,
        &[
            "cardgen", "set", "--draft", draft_ref, "--field", "name", "--value", "Roundtrip",
        ],
    );

    // Surface B (the MCP tool over a scripted stdio session):
    // read the CLI's draft, set the remaining fields, finish.
    let mut session = spawn_server(&root);
    let discovered = session.rpc(
        "server/discover",
        json!({"_meta": meta()}),
    );
    assert!(discovered.get("result").is_some(), "discover: {discovered}");
    let shown = session.call_workflow(json!({"action": "show", "draft": draft_ref}));
    assert_eq!(shown["draft_state"]["fields"]["name"], "Roundtrip");
    let mut fields = full_fields();
    fields["name"] = json!("Roundtrip");
    let fields_obj = fields.as_object().unwrap().clone();
    for (k, v) in fields_obj {
        session.call_workflow(json!({
            "action": "set", "draft": draft_ref,
            "field": k, "value": v.as_str().unwrap(),
        }));
    }
    let finished = session.call_workflow(json!({"action": "finish", "draft": draft_ref}));
    assert_eq!(finished["valid"], true);
    assert_eq!(finished["card"]["name"], "Roundtrip");

    // And back: the CLI reads the tool's finished draft state.
    let cli_shown: Value = serde_json::from_str(&cli(
        &root,
        &["cardgen", "show", "--draft", draft_ref],
    ))
    .unwrap();
    assert_eq!(cli_shown["draft_state"]["fields"]["name"], "Roundtrip");
}
