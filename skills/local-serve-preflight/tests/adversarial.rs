//! Adversarial-half integration tests: invalid, gamed, and
//! malformed inputs are failed or refused by name — never passed,
//! never a panic. Per the contract's rule of record, a missing
//! verdict artefact is a FAIL (exit 1), never a load error; only
//! the manifest's own load failures are exit 2.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// SHA-256 of the bytes `abc` (the stand-in server binary).
const BINARY_SHA: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const DEVICE_UUID: &str = "GPU-1111";
/// The verdict reader's size bound, mirrored for the oversize test.
const VERDICT_BYTES_MAX: usize = 1024 * 1024;

fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("serve-gate-adv-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("sandbox dir");
    dir
}

fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, text).expect("write file");
    path
}

fn run(manifest: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_serve_gate"))
        .arg(manifest)
        .output()
        .expect("run serve_gate")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout utf8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr utf8")
}

fn verdict_json(binary: &Path, binary_sha: &str) -> String {
    format!(
        r#"{{
  "format": "serve-verdict/1",
  "run_id": "llama-1700000000",
  "engine": "llama",
  "verdict": "VALID",
  "classification": "ok",
  "retryable": false,
  "reason": "preflight passed and the battery completed",
  "started_at": "2026-12-09T00:00:00-08:00",
  "finished_at": "2026-12-09T00:05:00-08:00",
  "binary": {{"path": "{}", "sha256": "{binary_sha}", "version": "1.0"}},
  "device": {{"declared_name": "NVIDIA RTX A6000", "declared_uuid": "{DEVICE_UUID}", "resident_name": "NVIDIA RTX A6000", "resident_uuid": "{DEVICE_UUID}"}},
  "residency": {{"server_pid": 4242, "floor_mib": 7651, "resident_mib": 8000}},
  "log_scan": {{"pattern_set": "sglang-v1", "pass": true, "matched": ["cuda device init"], "fallback_hits": []}},
  "probe": {{"floor_tok_per_s": 10, "measured_tok_per_s": 42.5, "completion_tokens": 128}},
  "case_timeout_s": 300,
  "report": "battery-llama.json"
}}"#,
        binary.display()
    )
}

fn manifest_text(binary: &Path, verdict: &Path) -> String {
    format!(
        "serve-gate/1\n\
         engine llama\n\
         binary path {}\n\
         binary sha256 {BINARY_SHA}\n\
         device name NVIDIA RTX A6000\n\
         device uuid {DEVICE_UUID}\n\
         residency-floor-mib 7651\n\
         throughput-floor-tok-per-s 10\n\
         verdict file {}\n",
        binary.display(),
        verdict.display()
    )
}

/// A sandbox with the passing pair; returns (dir, binary, verdict,
/// manifest). Tests then break exactly one thing.
fn setup(name: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let dir = sandbox(name);
    let binary = write(&dir, "server-binary", "abc");
    let verdict = write(
        &dir,
        "verdict-llama.json",
        &verdict_json(&binary, BINARY_SHA),
    );
    let manifest = write(&dir, "manifest.txt", &manifest_text(&binary, &verdict));
    (dir, binary, verdict, manifest)
}

fn rewrite_verdict(verdict: &Path, edits: &[(&str, &str)]) {
    let mut text = fs::read_to_string(verdict).expect("verdict");
    for (from, to) in edits {
        assert!(text.contains(from), "fixture must contain `{from}`");
        text = text.replace(from, to);
    }
    fs::write(verdict, text).expect("rewrite verdict");
}

#[test]
fn invalid_verdict_fails() {
    let (_dir, _binary, verdict, manifest) = setup("invalid");
    rewrite_verdict(
        &verdict,
        &[
            ("\"verdict\": \"VALID\"", "\"verdict\": \"INVALID\""),
            (
                "\"classification\": \"ok\"",
                "\"classification\": \"server-error\"",
            ),
        ],
    );
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let out = stdout(&output);
    assert!(out.contains("check verdict-valid: FAIL"), "{out}");
    assert!(
        out.contains("verdict is INVALID (classification server-error"),
        "{out}"
    );
    assert!(out.contains("serve-gate: FAIL"), "{out}");
}

#[test]
fn binary_sha_mismatch_against_file_fails() {
    // The binary on disk is not the binary the manifest declares.
    let (_dir, binary, _verdict, manifest) = setup("bin-mismatch");
    fs::write(&binary, "abd").expect("swap binary");
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let out = stdout(&output);
    assert!(out.contains("check binary-sha: FAIL"), "{out}");
    assert!(out.contains(&format!("!= manifest {BINARY_SHA}")), "{out}");
    // The verdict-side checks are unaffected: only binary-sha fails.
    assert!(out.contains("check verdict-binary-sha: PASS"), "{out}");
}

#[test]
fn verdict_binary_sha_mismatch_fails() {
    // The run's binary is not the manifest's declared incumbent.
    let (_dir, _binary, verdict, manifest) = setup("verdict-mismatch");
    let other_sha = "0".repeat(64);
    rewrite_verdict(&verdict, &[(BINARY_SHA, &other_sha)]);
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let out = stdout(&output);
    assert!(out.contains("check verdict-binary-sha: FAIL"), "{out}");
    assert!(
        out.contains(&format!("verdict binary sha256 {other_sha}")),
        "{out}"
    );
    assert!(out.contains("check binary-sha: PASS"), "{out}");
}

#[test]
fn wrong_resident_uuid_fails() {
    let (_dir, _binary, verdict, manifest) = setup("wrong-uuid");
    rewrite_verdict(
        &verdict,
        &[(
            "\"resident_uuid\": \"GPU-1111\"",
            "\"resident_uuid\": \"GPU-9999\"",
        )],
    );
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let out = stdout(&output);
    assert!(out.contains("check resident-device: FAIL"), "{out}");
    assert!(
        out.contains("resident_uuid GPU-9999 != manifest device uuid GPU-1111"),
        "{out}"
    );
}

#[test]
fn residency_one_mib_under_floor_fails() {
    let (_dir, _binary, verdict, manifest) = setup("under-floor");
    rewrite_verdict(
        &verdict,
        &[("\"resident_mib\": 8000", "\"resident_mib\": 7650")],
    );
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let out = stdout(&output);
    assert!(out.contains("check residency: FAIL"), "{out}");
    assert!(
        out.contains("resident 7650 MiB below floor 7651 MiB"),
        "{out}"
    );
}

#[test]
fn probe_under_floor_fails() {
    let (_dir, _binary, verdict, manifest) = setup("slow-probe");
    rewrite_verdict(
        &verdict,
        &[(
            "\"measured_tok_per_s\": 42.5",
            "\"measured_tok_per_s\": 9.999",
        )],
    );
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let out = stdout(&output);
    assert!(out.contains("check throughput: FAIL"), "{out}");
    assert!(
        out.contains("measured 9.999 tok/s below floor 10 tok/s"),
        "{out}"
    );
}

#[test]
fn log_scan_false_fails() {
    let (_dir, _binary, verdict, manifest) = setup("logscan");
    rewrite_verdict(&verdict, &[("\"pass\": true", "\"pass\": false")]);
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let out = stdout(&output);
    assert!(out.contains("check log-scan: FAIL"), "{out}");
    assert!(out.contains("log_scan.pass is false"), "{out}");
}

#[test]
fn missing_verdict_file_is_fail_not_load_error() {
    // Rule of record: no verdict artefact = INVALID. Exit 1, with
    // every verdict-dependent check named as not evaluable.
    let (_dir, _binary, verdict, manifest) = setup("missing-verdict");
    fs::remove_file(&verdict).expect("remove verdict");
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let out = stdout(&output);
    assert!(out.contains("check verdict-format: FAIL"), "{out}");
    assert!(out.contains("no verdict artefact = INVALID"), "{out}");
    assert!(out.contains("check residency: FAIL"), "{out}");
    assert!(out.contains("not evaluable: no verdict artefact"), "{out}");
    assert!(out.contains("check binary-sha: PASS"), "{out}");
    assert!(out.contains("serve-gate: FAIL"), "{out}");
}

#[test]
fn malformed_manifest_is_load_error() {
    let (dir, binary, verdict, _manifest) = setup("bad-manifest");
    // Unknown directive.
    let bad = write(
        &dir,
        "bad.txt",
        &manifest_text(&binary, &verdict).replace("engine llama", "engien llama"),
    );
    let output = run(&bad);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("unknown directive"),
        "{}",
        stderr(&output)
    );

    // Missing a required statement.
    let incomplete = write(
        &dir,
        "incomplete.txt",
        &manifest_text(&binary, &verdict).replace("device uuid GPU-1111\n", ""),
    );
    let output = run(&incomplete);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("missing `device uuid`"),
        "{}",
        stderr(&output)
    );

    // Wrong header.
    let wrong_header = write(
        &dir,
        "wrong-header.txt",
        &manifest_text(&binary, &verdict).replace("serve-gate/1", "serve-gate/2"),
    );
    let output = run(&wrong_header);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("first directive must be `serve-gate/1`"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn malformed_verdict_json_is_fail_no_panic() {
    let (_dir, _binary, verdict, manifest) = setup("bad-json");
    fs::write(&verdict, "{ \"format\": \"serve-verdict/1\", oops").expect("corrupt verdict");
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    assert!(!stderr(&output).contains("panick"), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("check verdict-format: FAIL"), "{out}");
    assert!(out.contains("does not parse as serve-verdict/1"), "{out}");
    assert!(out.contains("serve-gate: FAIL"), "{out}");
}

#[test]
fn oversized_verdict_json_is_refused_no_panic() {
    let (_dir, _binary, verdict, manifest) = setup("oversized");
    fs::write(&verdict, vec![b' '; VERDICT_BYTES_MAX + 1]).expect("oversize verdict");
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    assert!(!stderr(&output).contains("panick"), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("check verdict-format: FAIL"), "{out}");
    assert!(out.contains("exceeds"), "{out}");
}

#[test]
fn wrong_format_tag_fails() {
    let (_dir, _binary, verdict, manifest) = setup("wrong-tag");
    rewrite_verdict(
        &verdict,
        &[(
            "\"format\": \"serve-verdict/1\"",
            "\"format\": \"serve-verdict/2\"",
        )],
    );
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let out = stdout(&output);
    assert!(out.contains("check verdict-format: FAIL"), "{out}");
    assert!(
        out.contains("format tag is `serve-verdict/2`, not `serve-verdict/1`"),
        "{out}"
    );
}

#[test]
fn null_residency_and_probe_fail() {
    // A run that measured nothing proves nothing: null resident_mib
    // and null measured_tok_per_s fail their checks by name.
    let (_dir, _binary, verdict, manifest) = setup("nulls");
    rewrite_verdict(
        &verdict,
        &[
            ("\"resident_mib\": 8000", "\"resident_mib\": null"),
            (
                "\"measured_tok_per_s\": 42.5",
                "\"measured_tok_per_s\": null",
            ),
            ("\"resident_uuid\": \"GPU-1111\"", "\"resident_uuid\": null"),
        ],
    );
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let out = stdout(&output);
    assert!(out.contains("check residency: FAIL"), "{out}");
    assert!(out.contains("resident_mib is null"), "{out}");
    assert!(out.contains("check throughput: FAIL"), "{out}");
    assert!(out.contains("measured_tok_per_s is null"), "{out}");
    assert!(out.contains("check resident-device: FAIL"), "{out}");
    assert!(out.contains("resident_uuid is null"), "{out}");
}

#[test]
fn extra_key_in_verdict_fails_format() {
    // The schema's keys are exact: an extra key is not
    // serve-verdict/1, however plausible it looks.
    let (_dir, _binary, verdict, manifest) = setup("extra-key");
    rewrite_verdict(
        &verdict,
        &[(
            "\"report\": \"battery-llama.json\"",
            "\"report\": \"battery-llama.json\", \"extra\": 1",
        )],
    );
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let out = stdout(&output);
    assert!(out.contains("check verdict-format: FAIL"), "{out}");
    assert!(out.contains("exactly 16 keys"), "{out}");
}

#[test]
fn duplicate_key_and_trailing_content_fail_format() {
    let (_dir, _binary, verdict, manifest) = setup("dup-key");
    rewrite_verdict(
        &verdict,
        &[(
            "\"engine\": \"llama\"",
            "\"engine\": \"llama\", \"engine\": \"llama\"",
        )],
    );
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    assert!(
        stdout(&output).contains("duplicate object key"),
        "{}",
        stdout(&output)
    );

    let (dir2, binary2, verdict2, manifest2) = setup("trailing");
    let _ = (dir2, binary2);
    let mut text = fs::read_to_string(&verdict2).expect("verdict");
    text.push_str("\n{}");
    fs::write(&verdict2, text).expect("append trailing");
    let output = run(&manifest2);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    assert!(
        stdout(&output).contains("trailing content"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn relative_paths_in_manifest_refused() {
    let (dir, _binary, verdict, _manifest) = setup("relative");
    let text = manifest_text(Path::new("server-binary"), &verdict);
    let manifest = write(&dir, "relative.txt", &text);
    let output = run(&manifest);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("must be absolute"),
        "{}",
        stderr(&output)
    );
}
