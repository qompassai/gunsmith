//! Adversarial: every drifted fixture variant fails by name, the
//! exit-code contract holds (a `must` blocks at any score; a missing
//! or invalid baseline is a loud exit 2, never a silent pass), and
//! the anti-fooling rules bite — a value hidden in a local variable
//! is still checked, by its resolved value.

use std::path::PathBuf;
use std::process::Command;

use design_drift_check::report::Report;
use design_drift_check::{InputFile, RunConfig, run};

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fx(rel: &str) -> InputFile {
    let path = manifest().join(rel);
    let text = std::fs::read_to_string(&path).expect("fixture readable");
    InputFile {
        display: rel.to_string(),
        path,
        text,
    }
}

fn run_fx(lock: &str, files: &[&str]) -> Report {
    run_fx_full(lock, files, &[], None)
}

fn run_fx_full(
    lock: &str,
    files: &[&str],
    token_files: &[&str],
    catalogue: Option<String>,
) -> Report {
    let cfg = RunConfig {
        lock_path: lock.to_string(),
        token_files: token_files.iter().map(|s| s.to_string()).collect(),
        catalogue,
        files: files.iter().map(|f| fx(f)).collect(),
    };
    run(&cfg).expect("run succeeds")
}

fn ids(report: &Report) -> Vec<&str> {
    report.findings.iter().map(|f| f.id.as_str()).collect()
}

fn assert_finding_at(report: &Report, id: &str, path: &str, line: usize) {
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.id == id && f.path == path && f.line == line),
        "expected [{id}] at {path}:{line}, got {:?}",
        report
            .findings
            .iter()
            .map(|f| format!("{} {}:{}", f.id, f.path, f.line))
            .collect::<Vec<_>>()
    );
}

#[test]
fn dd01_transition_all_is_a_must() {
    let r = run_fx(
        "fixture/fail/dd01/DESIGN.md",
        &["fixture/fail/dd01/app.css"],
    );
    assert_eq!(ids(&r), ["DD-01"]);
    assert_finding_at(&r, "DD-01", "fixture/fail/dd01/app.css", 2);
    assert_eq!(r.exit_code(), 1);
}

#[test]
fn dd02_focus_removed_is_a_must() {
    let r = run_fx(
        "fixture/fail/dd02/DESIGN.md",
        &["fixture/fail/dd02/app.css"],
    );
    assert_eq!(ids(&r), ["DD-02"]);
    assert_finding_at(&r, "DD-02", "fixture/fail/dd02/app.css", 1);
    assert_eq!(r.exit_code(), 1);
}

#[test]
fn dd03_zoom_disabled_is_a_must() {
    let r = run_fx(
        "fixture/fail/dd03/DESIGN.md",
        &["fixture/fail/dd03/index.html"],
    );
    assert_eq!(ids(&r), ["DD-03"]);
    assert_finding_at(&r, "DD-03", "fixture/fail/dd03/index.html", 4);
    assert_eq!(r.exit_code(), 1);
}

#[test]
fn dd04_low_contrast_is_a_must() {
    let r = run_fx(
        "fixture/fail/dd04/DESIGN.md",
        &["fixture/fail/dd04/tokens.css"],
    );
    assert_eq!(ids(&r), ["DD-04", "DD-04"]);
    assert_finding_at(&r, "DD-04", "fixture/fail/dd04/tokens.css", 3);
    assert_eq!(r.exit_code(), 1);
}

#[test]
fn dd05_raw_colour_literals_drift() {
    let r = run_fx(
        "fixture/fail/dd05/DESIGN.md",
        &["fixture/fail/dd05/tokens.css", "fixture/fail/dd05/app.css"],
    );
    assert_eq!(ids(&r), ["DD-05", "DD-05"]);
    assert_finding_at(&r, "DD-05", "fixture/fail/dd05/app.css", 2);
    assert_eq!(r.exit_code(), 0, "drift alone never blocks");
    assert_eq!(r.score(), 4);
}

#[test]
fn dd06_spacing_off_scale_drifts() {
    let r = run_fx(
        "fixture/fail/dd06/DESIGN.md",
        &["fixture/fail/dd06/app.css"],
    );
    assert_eq!(ids(&r), ["DD-06"]);
    assert_finding_at(&r, "DD-06", "fixture/fail/dd06/app.css", 2);
    assert_eq!(r.exit_code(), 0);
}

#[test]
fn dd07_radius_off_scale_drifts() {
    let r = run_fx(
        "fixture/fail/dd07/DESIGN.md",
        &["fixture/fail/dd07/app.css"],
    );
    assert_eq!(ids(&r), ["DD-07"]);
    assert_finding_at(&r, "DD-07", "fixture/fail/dd07/app.css", 2);
    assert_eq!(r.exit_code(), 0);
}

#[test]
fn dd08_slint_component_reimplemented_drifts() {
    let r = run_fx_full(
        "fixture/fail/dd08/DESIGN.md",
        &["fixture/fail/dd08/screen.slint"],
        &[],
        Some("fixture/fail/dd08/catalogue.slint".to_string()),
    );
    assert_eq!(ids(&r), ["DD-08"]);
    assert_finding_at(&r, "DD-08", "fixture/fail/dd08/screen.slint", 2);
    assert_eq!(r.exit_code(), 0);
}

#[test]
fn dd08_css_component_reimplemented_drifts() {
    let r = run_fx_full(
        "fixture/fail/dd08/DESIGN.md",
        &["fixture/fail/dd08/app.css"],
        &[],
        Some("fixture/fail/dd08/catalogue.css".to_string()),
    );
    assert_eq!(ids(&r), ["DD-08"]);
    assert_finding_at(&r, "DD-08", "fixture/fail/dd08/app.css", 1);
    assert_eq!(r.exit_code(), 0);
}

#[test]
fn dd09_entrance_from_hidden_is_taste() {
    let r = run_fx(
        "fixture/fail/dd09/DESIGN.md",
        &[
            "fixture/fail/dd09/app.css",
            "fixture/fail/dd09/screen.slint",
        ],
    );
    assert_eq!(ids(&r), ["DD-09", "DD-09"]);
    assert_finding_at(&r, "DD-09", "fixture/fail/dd09/app.css", 3);
    assert_finding_at(&r, "DD-09", "fixture/fail/dd09/screen.slint", 2);
    assert_eq!(r.exit_code(), 0);
}

#[test]
fn dd10_placeholder_copy_is_taste() {
    let r = run_fx(
        "fixture/fail/dd10/DESIGN.md",
        &["fixture/fail/dd10/screen.slint"],
    );
    assert_eq!(ids(&r), ["DD-10"]);
    assert_finding_at(&r, "DD-10", "fixture/fail/dd10/screen.slint", 3);
    assert_eq!(r.exit_code(), 0);
}

#[test]
fn dd11_repeated_card_grid_is_taste() {
    let r = run_fx(
        "fixture/fail/dd11/DESIGN.md",
        &[
            "fixture/fail/dd11/tokens.css",
            "fixture/fail/dd11/cards.css",
        ],
    );
    assert_eq!(ids(&r), ["DD-11"]);
    assert_finding_at(&r, "DD-11", "fixture/fail/dd11/cards.css", 1);
    assert_eq!(r.exit_code(), 0);
}

#[test]
fn dd12_type_below_minimum_is_taste() {
    let r = run_fx(
        "fixture/fail/dd12/DESIGN.md",
        &["fixture/fail/dd12/app.css"],
    );
    assert_eq!(ids(&r), ["DD-12"]);
    assert_finding_at(&r, "DD-12", "fixture/fail/dd12/app.css", 2);
    assert_eq!(r.exit_code(), 0);
}

#[test]
fn dd13_unresolvable_token_is_a_must() {
    let r = run_fx(
        "fixture/fail/dd13/DESIGN.md",
        &["fixture/fail/dd13/app.css"],
    );
    assert_eq!(ids(&r), ["DD-13"]);
    assert_finding_at(&r, "DD-13", "fixture/fail/dd13/app.css", 2);
    assert_eq!(r.exit_code(), 1);
}

#[test]
fn p01_x11_service_path_is_a_must() {
    let r = run_fx("fixture/fail/p01/DESIGN.md", &["fixture/fail/p01/host.rs"]);
    assert!(ids(&r).contains(&"P-01"), "ids: {:?}", ids(&r));
    assert_finding_at(&r, "P-01", "fixture/fail/p01/host.rs", 2);
    assert_eq!(r.exit_code(), 1);
}

#[test]
fn p02_unwired_portal_service_drifts() {
    let r = run_fx("fixture/fail/p02/DESIGN.md", &["fixture/fail/p02/host.rs"]);
    assert_eq!(ids(&r), ["P-02"]);
    assert_finding_at(&r, "P-02", "fixture/fail/p02/DESIGN.md", 26);
    assert_eq!(r.exit_code(), 0);
}

// ---------------------------------------------------------------------------
// Baseline discipline: exit 2, loud, never a silent pass
// ---------------------------------------------------------------------------

#[test]
fn missing_lock_file_is_exit_2() {
    let bin = env!("CARGO_BIN_EXE_design_drift_check");
    let out = Command::new(bin)
        .current_dir(manifest())
        .args(["--lock", "fixture/no-such-lock.md", "fixture/pass/app.css"])
        .output()
        .expect("cli runs");
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("cannot read design lock"),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn prose_file_is_not_a_lock() {
    let cfg = RunConfig {
        lock_path: "fixture/fail/dd01/app.css".to_string(),
        token_files: vec![],
        catalogue: None,
        files: vec![fx("fixture/pass/app.css")],
    };
    let err = run(&cfg).expect_err("a CSS file is not a lock");
    assert!(
        err.0.contains("no recognisable lock sections"),
        "error: {}",
        err.0
    );
}

#[test]
fn no_input_files_is_exit_2() {
    let bin = env!("CARGO_BIN_EXE_design_drift_check");
    let out = Command::new(bin)
        .current_dir(manifest())
        .args(["--lock", "fixture/pass/DESIGN.md"])
        .output()
        .expect("cli runs");
    assert_eq!(out.status.code(), Some(2));
}

// ---------------------------------------------------------------------------
// Anti-fooling: resolved values are what get checked
// ---------------------------------------------------------------------------

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("design-drift-check-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn write(path: &PathBuf, text: &str) -> InputFile {
    std::fs::write(path, text).expect("write temp file");
    InputFile {
        display: path.to_string_lossy().into_owned(),
        path: path.clone(),
        text: text.to_string(),
    }
}

fn lock_text() -> String {
    std::fs::read_to_string(manifest().join("fixture/fail/dd01/DESIGN.md")).unwrap()
}

#[test]
fn value_hidden_in_a_local_variable_is_still_checked() {
    let dir = temp_dir("localvar");
    let lock = write(&dir.join("DESIGN.md"), &lock_text());
    let css = write(
        &dir.join("app.css"),
        ".x {\n  --brand: #3b82f6;\n  color: var(--brand);\n}\n",
    );
    let cfg = RunConfig {
        lock_path: lock.display.clone(),
        token_files: vec![],
        catalogue: None,
        files: vec![css],
    };
    let r = run(&cfg).expect("run succeeds");
    // The literal in the local variable is a raw literal (DD-05);
    // the var() reference itself resolves, so no DD-13.
    assert_eq!(ids(&r), ["DD-05"], "findings: {:?}", r.findings);
    assert_eq!(r.findings[0].line, 2);
}

#[test]
fn resolved_spacing_value_is_checked_against_the_scale() {
    let dir = temp_dir("resolved");
    let lock = write(&dir.join("DESIGN.md"), &lock_text());
    let tokens = write(&dir.join("tokens.css"), ":root {\n  --gap: 13px;\n}\n");
    let css = write(&dir.join("app.css"), ".x {\n  margin: var(--gap);\n}\n");
    let cfg = RunConfig {
        lock_path: lock.display.clone(),
        token_files: vec![tokens.display.clone()],
        catalogue: None,
        files: vec![tokens, css],
    };
    let r = run(&cfg).expect("run succeeds");
    assert_eq!(ids(&r), ["DD-06"], "findings: {:?}", r.findings);
}

#[test]
fn hex_inside_a_comment_is_prose_not_a_value() {
    let dir = temp_dir("comment");
    let lock = write(&dir.join("DESIGN.md"), &lock_text());
    let tokens = write(
        &dir.join("tokens.css"),
        ":root {\n  --text-primary: #e8ecf1;\n}\n",
    );
    let css = write(
        &dir.join("app.css"),
        ".x {\n  /* retired: color: #334455; */\n  color: var(--text-primary);\n}\n",
    );
    let cfg = RunConfig {
        lock_path: lock.display.clone(),
        token_files: vec![tokens.display.clone()],
        catalogue: None,
        files: vec![tokens, css],
    };
    let r = run(&cfg).expect("run succeeds");
    assert!(
        r.findings.is_empty(),
        "comment prose must not produce findings: {:?}",
        r.findings
    );
}

#[test]
fn changed_mode_checks_the_working_tree_diff() {
    let dir = temp_dir("changed");
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(args)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(&["init", "-q"]);
    std::fs::write(dir.join("DESIGN.md"), lock_text()).unwrap();
    std::fs::write(dir.join("app.css"), ".x {\n  padding: 8px;\n}\n").unwrap();
    git(&["add", "."]);
    git(&[
        "-c",
        "user.email=fixture@example.invalid",
        "-c",
        "user.name=fixture",
        "commit",
        "-qm",
        "base",
    ]);
    // Now drift the working tree.
    std::fs::write(
        dir.join("app.css"),
        ".x {\n  transition: all 0.2s ease;\n}\n",
    )
    .unwrap();
    let bin = env!("CARGO_BIN_EXE_design_drift_check");
    let out = Command::new(bin)
        .args([
            "--lock",
            dir.join("DESIGN.md").to_str().unwrap(),
            "--changed",
            "--root",
            dir.to_str().unwrap(),
        ])
        .output()
        .expect("cli runs");
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("[DD-01]"), "stdout: {stdout}");
}
