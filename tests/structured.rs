//! Structured outputs (conventions audit §2, adopted per-consumer
//! 2026-12-12): the two verify tools declare an `outputSchema`
//! and return `structuredContent` alongside their unchanged text;
//! tools without a named machine consumer stay text-only.
//!
//! A scripted client drives the real binary over stdio against a
//! fixture fleet: `beta` is installed with no card (card_verify
//! answers its unverifiable payload without a live session), and
//! one well-formed skill sits in the corpus for skill_verify.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{Value, json};

const TIMEOUT: Duration = Duration::from_secs(60);

fn fixture_root(tag: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("gunsmith-structured-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Fixture fleet: `beta` installed (bin only, no card), one
/// well-formed skill `local-alpha`, empty mirrors/catalogue.
fn build_fleet(tag: &str) -> PathBuf {
    let root = fixture_root(tag);
    let beta = root.join("opt").join("beta");
    write(&beta.join("bin").join("beta"), "#!/bin/sh\n");
    write(
        &root.join("MANIFEST.md"),
        "# MANIFEST\n\n## 1. Per-member sections\n\n### beta — INSTALLED\n",
    );
    let skill = "---\nname: local-alpha\ndescription: fixture skill for structured-output tests.\n---\n\n# Alpha\n\nBody text.\n";
    write(
        &root
            .join("workspace")
            .join("custom-skills")
            .join("local-alpha")
            .join("SKILL.md"),
        skill,
    );
    write(
        &root
            .join("custom-skills")
            .join("local-alpha")
            .join("SKILL.md"),
        skill,
    );
    for dir in [
        root.join(".GH").join("Qompass"),
        root.join(".GH").join("NTRanch"),
        root.join("wannier"),
        root.join("data"),
    ] {
        std::fs::create_dir_all(dir).unwrap();
    }
    root
}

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

    fn discover(&mut self) {
        let frame = self.rpc("server/discover", json!({"_meta": meta()}));
        assert!(frame.get("result").is_some(), "discover failed: {frame}");
    }

    fn call(&mut self, name: &str, arguments: Value) -> Value {
        let frame = self.rpc(
            "tools/call",
            json!({"name": name, "arguments": arguments, "_meta": meta()}),
        );
        let result = frame
            .get("result")
            .unwrap_or_else(|| panic!("no result: {frame}"));
        assert_ne!(
            result.get("isError").and_then(Value::as_bool),
            Some(true),
            "{name} errored: {frame}"
        );
        result.clone()
    }
}

// ---------- validation half ----------

#[test]
fn verify_tools_declare_output_schemas_and_carry_structured_content() {
    let root = build_fleet("schemas");
    let mut session = spawn_server(&root);
    session.discover();

    let frame = session.rpc("tools/list", json!({"_meta": meta()}));
    let tools = frame["result"]["tools"]
        .as_array()
        .expect("tools array")
        .clone();
    let by_name = |name: &str| {
        tools
            .iter()
            .find(|t| t["name"] == name)
            .unwrap_or_else(|| panic!("tool {name} listed"))
    };

    let card_verify = by_name("card_verify");
    let schema = card_verify
        .get("outputSchema")
        .expect("card_verify declares outputSchema");
    assert_eq!(schema["type"], json!("object"));
    let required: Vec<&str> = schema["required"]
        .as_array()
        .expect("required array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        required.contains(&"member") && required.contains(&"verdict"),
        "core required: {schema}"
    );

    let skill_verify = by_name("skill_verify");
    let schema = skill_verify
        .get("outputSchema")
        .expect("skill_verify declares outputSchema");
    let required: Vec<&str> = schema["required"]
        .as_array()
        .expect("required array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        required.contains(&"skill") && required.contains(&"verdict"),
        "core required: {schema}"
    );

    // Per-consumer law: a tool with no named machine consumer
    // declares no schema.
    let census = by_name("fleet_census");
    assert!(
        census.get("outputSchema").is_none(),
        "fleet_census stays schema-free: {census}"
    );

    // card_verify on the card-less member: structuredContent rides
    // alongside text, and the two carry the same payload.
    let result = session.call("card_verify", json!({"member": "beta"}));
    let structured = result
        .get("structuredContent")
        .expect("structuredContent present");
    assert_eq!(structured["member"], json!("beta"));
    assert_eq!(structured["verdict"], json!("unverifiable"));
    let text = result["content"][0]["text"].as_str().expect("text content");
    let parsed: Value = serde_json::from_str(text).expect("text is JSON");
    assert_eq!(&parsed, structured, "text and structured payloads agree");

    // skill_verify on the fixture skill.
    let result = session.call("skill_verify", json!({"skill": "local-alpha"}));
    let structured = result
        .get("structuredContent")
        .expect("structuredContent present");
    assert_eq!(structured["skill"], json!("local-alpha"));
    assert_eq!(structured["verdict"], json!("well-formed"));
    assert_eq!(structured["format_ok"], json!(true));

    // fleet_census stays text-only.
    let result = session.call("fleet_census", json!({}));
    assert!(
        result.get("structuredContent").is_none(),
        "no structuredContent without a schema"
    );

    let _ = std::fs::remove_dir_all(&root);
}

// ---------- adversarial half ----------

#[test]
fn structured_carriage_does_not_change_error_paths() {
    let root = build_fleet("errors");
    let mut session = spawn_server(&root);
    session.discover();

    // Unknown member: the op fails as before (error result, no
    // structuredContent invented for failures).
    let frame = session.rpc(
        "tools/call",
        json!({"name": "card_verify", "arguments": {"member": "ghost"}, "_meta": meta()}),
    );
    if let Some(result) = frame.get("result") {
        assert!(
            result.get("structuredContent").is_none(),
            "failures carry no structuredContent: {frame}"
        );
    }

    let _ = std::fs::remove_dir_all(&root);
}
