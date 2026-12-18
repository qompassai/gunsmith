//! Validation-half integration tests: a well-formed
//! manifest+verdict pair passes, and values sitting exactly on
//! the floors pass — the boundary is inclusive and exact.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// SHA-256 of the bytes `abc` (the stand-in server binary).
const BINARY_SHA: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const DEVICE_UUID: &str = "GPU-1111";

fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("serve-gate-val-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("sandbox dir");
    dir
}

fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, text).expect("write file");
    path
}

fn run(manifest: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_serve_gate"))
        .arg(manifest)
        .args(extra)
        .output()
        .expect("run serve_gate")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout utf8")
}

/// The base serve-verdict/1 artefact: VALID, resident 8000 MiB on
/// the declared device, probe 42.5 tok/s, log scan passing.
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

fn manifest_text(
    binary: &Path,
    verdict: &Path,
    residency_floor: u64,
    throughput_floor: &str,
) -> String {
    format!(
        "# serve preflight manifest\n\
         serve-gate/1\n\
         engine llama\n\
         binary path {}\n\
         binary sha256 {BINARY_SHA}\n\
         device name NVIDIA RTX A6000\n\
         device uuid {DEVICE_UUID}\n\
         residency-floor-mib {residency_floor}\n\
         throughput-floor-tok-per-s {throughput_floor}\n\
         verdict file {}\n",
        binary.display(),
        verdict.display()
    )
}

/// A sandbox holding the binary, the base verdict artefact, and a
/// manifest declaring floors 7651 MiB / 10 tok/s over them.
fn setup(name: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let dir = sandbox(name);
    let binary = write(&dir, "server-binary", "abc");
    let verdict = write(
        &dir,
        "verdict-llama.json",
        &verdict_json(&binary, BINARY_SHA),
    );
    let manifest = write(
        &dir,
        "manifest.txt",
        &manifest_text(&binary, &verdict, 7651, "10"),
    );
    (dir, binary, verdict, manifest)
}

#[test]
fn passing_pair_passes() {
    let (_dir, _binary, _verdict, manifest) = setup("passing");
    let output = run(&manifest, &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    let out = stdout(&output);
    for check in [
        "binary-sha",
        "verdict-format",
        "verdict-valid",
        "verdict-binary-sha",
        "resident-device",
        "residency",
        "throughput",
        "log-scan",
    ] {
        assert!(out.contains(&format!("check {check}: PASS")), "{out}");
    }
    assert!(
        out.contains("resident 8000 MiB at or above floor 7651 MiB"),
        "{out}"
    );
    assert!(
        out.contains("measured 42.5 tok/s at or above floor 10 tok/s"),
        "{out}"
    );
    assert!(out.contains("serve-gate: PASS"), "{out}");
}

#[test]
fn boundary_values_exactly_on_floors_pass() {
    let (dir, _binary, verdict, _manifest) = setup("boundary");
    // Resident exactly on the MiB floor; probe exactly on the
    // throughput floor, written as 10.0 against a floor of 10 —
    // the comparison is exact-rational, not float.
    let text = fs::read_to_string(&verdict)
        .expect("verdict")
        .replace("\"resident_mib\": 8000", "\"resident_mib\": 7651")
        .replace(
            "\"measured_tok_per_s\": 42.5",
            "\"measured_tok_per_s\": 10.0",
        );
    fs::write(&verdict, text).expect("rewrite verdict");
    let manifest = write(
        &dir,
        "manifest.txt",
        &manifest_text(&dir.join("server-binary"), &verdict, 7651, "10"),
    );
    let output = run(&manifest, &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    let out = stdout(&output);
    assert!(
        out.contains("resident 7651 MiB at or above floor 7651 MiB"),
        "{out}"
    );
    assert!(
        out.contains("measured 10.0 tok/s at or above floor 10 tok/s"),
        "{out}"
    );
    assert!(out.contains("serve-gate: PASS"), "{out}");
}

#[test]
fn decimal_floor_boundary_passes() {
    let (dir, binary, verdict, _manifest) = setup("decimal-floor");
    let text = fs::read_to_string(&verdict).expect("verdict").replace(
        "\"measured_tok_per_s\": 42.5",
        "\"measured_tok_per_s\": 12.5",
    );
    fs::write(&verdict, text).expect("rewrite verdict");
    let manifest = write(
        &dir,
        "manifest.txt",
        &manifest_text(&binary, &verdict, 7651, "12.5"),
    );
    let output = run(&manifest, &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert!(stdout(&output).contains("serve-gate: PASS"));
}

#[test]
fn uppercase_manifest_sha_is_normalised() {
    let (dir, binary, verdict, _manifest) = setup("uppercase-sha");
    let manifest = write(
        &dir,
        "manifest.txt",
        &manifest_text(&binary, &verdict, 7651, "10")
            .replace(BINARY_SHA, &BINARY_SHA.to_uppercase()),
    );
    let output = run(&manifest, &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert!(stdout(&output).contains("check binary-sha: PASS"));
}

#[test]
fn out_file_matches_stdout() {
    let (dir, _binary, _verdict, manifest) = setup("outfile");
    let verdict_path = dir.join("gate-verdict.txt");
    let output = run(
        &manifest,
        &["--out", verdict_path.to_str().expect("utf8 path")],
    );
    assert_eq!(output.status.code(), Some(0));
    let filed = fs::read_to_string(&verdict_path).expect("verdict file");
    assert_eq!(filed, stdout(&output));
}

#[test]
fn defaults_flag_states_no_defaults() {
    let output = Command::new(env!("CARGO_BIN_EXE_serve_gate"))
        .arg("--defaults")
        .output()
        .expect("run serve_gate");
    assert_eq!(output.status.code(), Some(0));
    let out = stdout(&output);
    assert!(out.contains("serve-gate/1"), "{out}");
    assert!(out.contains("serve-verdict/1"), "{out}");
    assert!(out.contains("residency-floor: no default"), "{out}");
    assert!(out.contains("throughput-floor: no default"), "{out}");
}
