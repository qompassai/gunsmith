//! Integration tests for the move-library-check CLI.
//!
//! Half validation, half adversarial (estate 50/50 rule). The
//! adversarial half is planted defects: each broken library is refused
//! with its defect class named in the output — a refusal that does not
//! name its class is a failed test, not a pass.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output};

fn run_check(json_text: &str, tag: &str) -> (Output, PathBuf) {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "move-library-check-test-{}-{tag}.json",
        std::process::id()
    ));
    let mut file = std::fs::File::create(&path).expect("create temp fixture");
    file.write_all(json_text.as_bytes()).expect("write fixture");
    drop(file);
    let output = Command::new(env!("CARGO_BIN_EXE_move-library-check"))
        .arg("check")
        .arg(&path)
        .output()
        .expect("run checker");
    (output, path)
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is utf8")
}

fn valid_move(id: &str) -> String {
    format!(
        r#"{{"id": "{id}", "name": "Move {id}", "family": "one-word",
        "uses": ["hook"], "jobs": ["open-the-film"], "principles": ["rhythm"],
        "measured": {{"duration_s": {{"value": 1.5, "unit": "s",
          "method": "ffprobe + frame count", "basis": "measured"}}}},
        "provenance": {{"kind": "film", "locator": "https://example.invalid/film",
          "window": "0-12.5s", "studied_on": "2026-12-15",
          "study_record": "~/workspace/study/record.md", "rights": "analysis-only"}},
        "spirit": "one word lands per beat"}}"#
    )
}

fn library(moves: &str) -> String {
    format!(r#"{{"format": "motion-library/1", "moves": [{moves}]}}"#)
}

// ---------------------------------------------------------------------
// Validation half.

#[test]
fn seed_example_library_is_valid() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/library.json"
    ))
    .expect("read seed example");
    let (output, path) = run_check(&text, "seed");
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert!(stdout(&output).contains("verdict=VALID moves=3"));
    let _ = std::fs::remove_file(path);
}

#[test]
fn single_valid_move_passes() {
    let (output, path) = run_check(&library(&valid_move("alpha")), "one");
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert!(stdout(&output).contains("verdict=VALID moves=1"));
    let _ = std::fs::remove_file(path);
}

#[test]
fn intake_frames_move_with_hash_passes() {
    let mv = valid_move("beta").replace(
        r#""kind": "film", "locator": "https://example.invalid/film""#,
        r#""kind": "intake-frames", "locator": "~/workspace/intake/FRAMES.md",
          "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef""#,
    );
    let (output, path) = run_check(&library(&mv), "intake");
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    let _ = std::fs::remove_file(path);
}

// ---------------------------------------------------------------------
// Adversarial half: planted defects, each refused by name.

#[test]
fn missing_provenance_is_refused_by_name() {
    let mv = valid_move("gamma");
    let mv = mv.replace(
        ",
        \"provenance\": {\"kind\": \"film\", \"locator\": \"https://example.invalid/film\",
          \"window\": \"0-12.5s\", \"studied_on\": \"2026-12-15\",
          \"study_record\": \"~/workspace/study/record.md\", \"rights\": \"analysis-only\"}",
        "",
    );
    assert!(!mv.contains("provenance"), "fixture must drop provenance");
    let (output, path) = run_check(&library(&mv), "noprov");
    assert_eq!(output.status.code(), Some(1));
    let out = stdout(&output);
    assert!(out.contains("class=missing-provenance"), "{out}");
    assert!(out.contains("move=gamma"), "{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn empty_provenance_field_is_refused_by_name() {
    let mv = valid_move("delta").replace("https://example.invalid/film", "");
    let (output, path) = run_check(&library(&mv), "emptyprov");
    assert_eq!(output.status.code(), Some(1));
    let out = stdout(&output);
    assert!(out.contains("class=missing-provenance"), "{out}");
    assert!(out.contains("field: locator"), "{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn intake_frames_without_hash_is_refused_by_name() {
    let mv = valid_move("epsilon").replace(r#""kind": "film""#, r#""kind": "intake-frames""#);
    let (output, path) = run_check(&library(&mv), "nohash");
    assert_eq!(output.status.code(), Some(1));
    let out = stdout(&output);
    assert!(out.contains("class=missing-provenance"), "{out}");
    assert!(out.contains("sha256"), "{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn unmeasured_move_is_refused_by_name() {
    let mv = valid_move("zeta").replace(
        r#""measured": {"duration_s": {"value": 1.5, "unit": "s",
          "method": "ffprobe + frame count", "basis": "measured"}},"#,
        r#""measured": {},"#,
    );
    assert!(
        mv.contains("\"measured\": {}"),
        "fixture must empty measured"
    );
    let (output, path) = run_check(&library(&mv), "unmeasured");
    assert_eq!(output.status.code(), Some(1));
    let out = stdout(&output);
    assert!(out.contains("class=unmeasured-move"), "{out}");
    assert!(out.contains("move=zeta"), "{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn visual_read_only_move_is_refused_as_unmeasured() {
    let mv = valid_move("eta").replace("\"basis\": \"measured\"", "\"basis\": \"visual-read\"");
    let (output, path) = run_check(&library(&mv), "visualonly");
    assert_eq!(output.status.code(), Some(1));
    let out = stdout(&output);
    assert!(out.contains("class=unmeasured-move"), "{out}");
    assert!(out.contains("basis=measured"), "{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn unknown_family_is_refused_by_name() {
    let mv = valid_move("theta").replace("\"one-word\"", "\"sparkle-zoom\"");
    let (output, path) = run_check(&library(&mv), "badfamily");
    assert_eq!(output.status.code(), Some(1));
    let out = stdout(&output);
    assert!(out.contains("class=unknown-family"), "{out}");
    assert!(out.contains("sparkle-zoom"), "{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn unknown_use_principle_and_operator_are_refused_by_name() {
    let mv = valid_move("iota")
        .replace("\"hook\"", "\"cold-open\"")
        .replace("\"rhythm\"", "\"vibes\"")
        .replace(
            "\"spirit\": \"one word lands per beat\"",
            "\"spirit\": \"x\", \"remix\": [{\"operator\": \"shuffle\", \"note\": \"n\"}]",
        );
    let (output, path) = run_check(&library(&mv), "badwords");
    assert_eq!(output.status.code(), Some(1));
    let out = stdout(&output);
    assert!(out.contains("class=unknown-use"), "{out}");
    assert!(out.contains("class=unknown-principle"), "{out}");
    assert!(out.contains("class=unknown-operator"), "{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn duplicate_move_id_is_refused_by_name() {
    let text = library(&format!("{}, {}", valid_move("kappa"), valid_move("kappa")));
    let (output, path) = run_check(&text, "dup");
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("class=duplicate-move-id"));
    let _ = std::fs::remove_file(path);
}

#[test]
fn wrong_format_tag_is_refused() {
    let text = library(&valid_move("lambda")).replace("motion-library/1", "motion-library/9");
    let (output, path) = run_check(&text, "badtag");
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("class=bad-format"));
    let _ = std::fs::remove_file(path);
}

#[test]
fn malformed_json_exits_2_without_a_verdict() {
    let (output, path) = run_check("{\"format\": ", "broken");
    assert_eq!(output.status.code(), Some(2));
    assert!(!stdout(&output).contains("verdict="));
    let _ = std::fs::remove_file(path);
}

#[test]
fn missing_file_exits_2() {
    let output = Command::new(env!("CARGO_BIN_EXE_move-library-check"))
        .arg("check")
        .arg("/nonexistent/move-library.json")
        .output()
        .expect("run checker");
    assert_eq!(output.status.code(), Some(2));
}
