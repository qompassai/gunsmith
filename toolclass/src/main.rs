//! toolclass CLI.
//!
//!   toolclass classify --export EXPORT.json [--out OUT.json]
//!   toolclass merge    --snapshot SNAPSHOT.json --classes CLASSES.json [--out OUT.json]
//!   toolclass ruleset
//!
//! Output defaults to stdout. Exit codes: 0 ok, 2 usage/input error.

use std::process::ExitCode;

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn read_json(path: &str) -> Result<serde_json::Value, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read {path}: {e}"))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("parse {path}: {e}"))
}

fn emit(doc: &serde_json::Value, out: Option<String>) -> Result<(), String> {
    let bytes = toolclass::to_bytes(doc);
    match out {
        Some(path) => std::fs::write(&path, bytes).map_err(|e| format!("write {path}: {e}")),
        None => {
            use std::io::Write;
            std::io::stdout()
                .write_all(&bytes)
                .map_err(|e| format!("write stdout: {e}"))
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        return Err("usage: toolclass <classify|merge|ruleset> [flags]".into());
    };
    match cmd.as_str() {
        "classify" => {
            let export_path =
                arg_value(&args, "--export").ok_or("classify requires --export EXPORT.json")?;
            let export = read_json(&export_path)?;
            let doc = toolclass::classify_export(&export)?;
            emit(&doc, arg_value(&args, "--out"))
        }
        "merge" => {
            let snapshot_path =
                arg_value(&args, "--snapshot").ok_or("merge requires --snapshot SNAPSHOT.json")?;
            let classes_path =
                arg_value(&args, "--classes").ok_or("merge requires --classes CLASSES.json")?;
            let snapshot = read_json(&snapshot_path)?;
            let classes = read_json(&classes_path)?;
            let (doc, matched, unmatched) = toolclass::merge_into_snapshot(&snapshot, &classes)?;
            eprintln!("merge: {matched} entries gained verification.tool_classes");
            if !unmatched.is_empty() {
                eprintln!(
                    "merge: {} entries had no classifier member (left untouched): {}",
                    unmatched.len(),
                    unmatched.join(", ")
                );
            }
            emit(&doc, arg_value(&args, "--out"))
        }
        "ruleset" => {
            let doc = serde_json::json!({
                "ruleset_version": toolclass::ruleset::RULESET_VERSION,
                "taxonomy": {
                    "mcp": toolclass::ruleset::MCP_TAXONOMY,
                    "skills": toolclass::ruleset::AST_TAXONOMY,
                },
                "rules": toolclass::ruleset::RULES.iter().map(|r| serde_json::json!({
                    "id": r.id, "class": r.class, "title": r.class_title,
                    "capability": r.capability, "phrases": r.phrases,
                    "words": r.words, "name_tokens": r.name_tokens,
                })).collect::<Vec<_>>(),
            });
            emit(&doc, None)
        }
        other => Err(format!(
            "unknown subcommand {other:?}; expected classify|merge|ruleset"
        )),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("toolclass: {e}");
            ExitCode::from(2)
        }
    }
}
