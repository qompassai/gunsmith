//! Integration tests for the `lane_record_check` binary.
//!
//! Half validation (records that must classify PRESENT), half
//! adversarial (the silent-completion shapes that must not). The
//! incident reproduction mirrors the TSYOFT schema hunt seat of
//! 2026-12-08: artefacts present, record never written.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

const PRESENT_RECORD: &str = "\
# Lane record — example build

## What was done
Built the thing and ran its gates.

## Gates
- G1 positive control — PASS
- G2 census — 249/253, AGREE

## Verdict
Complete; nothing held.
";

fn fixture_dir(test_name: &str) -> PathBuf {
    let serial = FIXTURE_COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "lane-record-gate-{test_name}-{}-{serial}",
        std::process::id()
    ));
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("stale fixture dir must be removable");
    }
    fs::create_dir_all(&dir).expect("fixture dir must be creatable");
    dir
}

fn write_file(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("fixture parent must be creatable");
    }
    fs::write(path, contents).expect("fixture file must be writable");
}

fn run_checker(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lane_record_check"))
        .args(args)
        .output()
        .expect("checker binary must run")
}

fn stdout_text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn path_arg(path: &Path) -> &str {
    path.to_str().expect("fixture paths are UTF-8")
}

// ---------- validation ----------

#[test]
fn present_record_with_gates_section_passes() {
    let dir = fixture_dir("present");
    let record = dir.join("RECORD.md");
    write_file(&record, PRESENT_RECORD);
    let output = run_checker(&[path_arg(&record)]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout_text(&output));
    assert!(stdout_text(&output).contains("PRESENT"));
}

#[test]
fn record_with_not_run_verdicts_is_present() {
    // PRESENT means the record carries its verdicts — including
    // honest negative ones. The gate checks the record exists and
    // speaks, not that the lane's gates passed.
    let dir = fixture_dir("not-run");
    let record = dir.join("RECORD.md");
    write_file(
        &record,
        "# Lane record — held lane\n\n## Gates\n\
         - G1 — NOT RUN (environmental: no GPU seat)\n\
         - G2 — HELD-UNTESTED\n",
    );
    let output = run_checker(&[path_arg(&record)]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout_text(&output));
    assert!(stdout_text(&output).contains("PRESENT"));
}

#[test]
fn manifest_of_present_records_passes() {
    let dir = fixture_dir("manifest-ok");
    let first = dir.join("a/RECORD.md");
    let second = dir.join("b/RECORD.md");
    write_file(&first, PRESENT_RECORD);
    write_file(&second, PRESENT_RECORD);
    let manifest = dir.join("expected.txt");
    write_file(&manifest, "a/RECORD.md\nb/RECORD.md\n");
    let output = run_checker(&["--manifest", path_arg(&manifest)]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout_text(&output));
    assert!(stdout_text(&output).contains("COMPLETE"));
}

#[test]
fn required_section_via_flag_passes() {
    let dir = fixture_dir("require-flag");
    let record = dir.join("RECORD.md");
    write_file(
        &record,
        "# Record\n\n## Coverage\nMeasured per class.\n\n## Gates\n- G1 — PASS\n",
    );
    let output = run_checker(&[path_arg(&record), "--require", "Coverage"]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout_text(&output));
    assert!(stdout_text(&output).contains("PRESENT"));
}

#[test]
fn required_sections_via_manifest_line_pass() {
    let dir = fixture_dir("require-line");
    let record = dir.join("RECORD.md");
    write_file(
        &record,
        "# Record\n\n## Gates\n- G1 — PASS\n\n## Coverage\nFull census.\n",
    );
    let manifest = dir.join("expected.txt");
    write_file(&manifest, "RECORD.md :: Gates, Coverage\n");
    let output = run_checker(&["--manifest", path_arg(&manifest)]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout_text(&output));
    assert!(stdout_text(&output).contains("PRESENT"));
}

#[test]
fn estate_shaped_record_passes() {
    let dir = fixture_dir("estate-shape");
    let record = dir.join("RECORD.md");
    write_file(
        &record,
        "# Build record\n\n## Commission\nDo the thing.\n\n## Canon pin\n\
         `abc123`.\n\n## Gates\n\n| Gate | Result |\n|---|---|\n\
         | G1 | PASS |\n| G2 | FAIL — cured, see below |\n\n\
         ## Hand-off\nLanded: the tool. Not landed: the docs.\n",
    );
    let output = run_checker(&[path_arg(&record)]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout_text(&output));
    assert!(stdout_text(&output).contains("PRESENT"));
}

// ---------- adversarial ----------

#[test]
fn incident_reproduction_artefacts_present_record_absent() {
    // The TSYOFT schema hunt, 2026-12-08: the lane finished, its
    // artefacts survive in the seat, its record was never written.
    let dir = fixture_dir("incident");
    let seat = dir.join("tsyoft-schema-hunt-20261208");
    write_file(&seat.join("usmap.py"), "# parser, 153 lines\n");
    write_file(&seat.join("schemasrc/eriksholm-5.4.4.usmap"), "binary-ish");
    write_file(
        &seat.join("schemasrc/abiotic-Mappings_v1.0.0.usmap"),
        "binary-ish",
    );
    let record = seat.join("RECORD.md");
    let output = run_checker(&[path_arg(&record)]);
    assert_eq!(output.status.code(), Some(1), "{}", stdout_text(&output));
    let text = stdout_text(&output);
    assert!(text.contains("MISSING"), "{text}");
    assert!(text.contains("INCOMPLETE"), "{text}");
}

#[test]
fn stub_record_is_hollow() {
    let dir = fixture_dir("stub");
    let record = dir.join("RECORD.md");
    write_file(&record, "# Record\n\nTODO: write this up.\n");
    let output = run_checker(&[path_arg(&record)]);
    assert_eq!(output.status.code(), Some(1), "{}", stdout_text(&output));
    assert!(stdout_text(&output).contains("HOLLOW"));
}

#[test]
fn empty_record_is_hollow() {
    let dir = fixture_dir("empty");
    let record = dir.join("RECORD.md");
    write_file(&record, "");
    let output = run_checker(&[path_arg(&record)]);
    assert_eq!(output.status.code(), Some(1), "{}", stdout_text(&output));
    let text = stdout_text(&output);
    assert!(text.contains("HOLLOW"), "{text}");
    assert!(text.contains("empty"), "{text}");
}

#[test]
fn prose_without_gate_section_is_hollow() {
    // Verdict-shaped words in prose are not a gate section: nothing
    // was recorded as a gate, so nothing can be claimed.
    let dir = fixture_dir("prose");
    let record = dir.join("RECORD.md");
    write_file(
        &record,
        "# Close-out notes\n\nThe lane ran all afternoon. Several \
         attempts passed the time while two scripts failed to \
         converge. The artefacts are in the seat.\n",
    );
    let output = run_checker(&[path_arg(&record)]);
    assert_eq!(output.status.code(), Some(1), "{}", stdout_text(&output));
    assert!(stdout_text(&output).contains("HOLLOW"));
}

#[test]
fn missing_required_section_is_hollow_and_named() {
    let dir = fixture_dir("missing-section");
    let record = dir.join("RECORD.md");
    write_file(&record, PRESENT_RECORD);
    let manifest = dir.join("expected.txt");
    write_file(&manifest, "RECORD.md :: Gates, Coverage\n");
    let output = run_checker(&["--manifest", path_arg(&manifest)]);
    assert_eq!(output.status.code(), Some(1), "{}", stdout_text(&output));
    let text = stdout_text(&output);
    assert!(text.contains("HOLLOW"), "{text}");
    assert!(text.contains("Coverage"), "{text}");
}

#[test]
fn directory_in_place_of_record_is_missing() {
    let dir = fixture_dir("dir-record");
    let record = dir.join("RECORD.md");
    fs::create_dir_all(&record).expect("fixture dir must be creatable");
    let output = run_checker(&[path_arg(&record)]);
    assert_eq!(output.status.code(), Some(1), "{}", stdout_text(&output));
    assert!(stdout_text(&output).contains("MISSING"));
}

#[test]
fn substring_tokens_do_not_count() {
    // "passage" and "failure" contain verdict substrings but are not
    // verdicts; a gates heading over prose alone is still hollow.
    let dir = fixture_dir("substrings");
    let record = dir.join("RECORD.md");
    write_file(
        &record,
        "# Record\n\n## Gates\nThe passage describes the failure \
         mode in prose only; no gate was run.\n",
    );
    let output = run_checker(&[path_arg(&record)]);
    assert_eq!(output.status.code(), Some(1), "{}", stdout_text(&output));
    let text = stdout_text(&output);
    assert!(text.contains("HOLLOW"), "{text}");
    assert!(text.contains("no verdict token"), "{text}");
}
