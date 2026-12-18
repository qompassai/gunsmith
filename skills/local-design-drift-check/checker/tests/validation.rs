//! Validation: the conforming surface passes, the report contract
//! holds (grouping, score line last, byte-identical twin runs), and
//! the registry is internally consistent.

use std::path::{Path, PathBuf};
use std::process::Command;

use design_drift_check::registry::{Registry, Tier};
use design_drift_check::tokens::contrast_ratio;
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

fn run_fx(lock: &str, files: &[&str]) -> design_drift_check::report::Report {
    run_fx_full(lock, files, &[], None)
}

fn run_fx_full(
    lock: &str,
    files: &[&str],
    token_files: &[&str],
    catalogue: Option<&str>,
) -> design_drift_check::report::Report {
    let cfg = RunConfig {
        lock_path: lock.to_string(),
        token_files: token_files.iter().map(|s| s.to_string()).collect(),
        catalogue: catalogue.map(|s| s.to_string()),
        files: files.iter().map(|f| fx(f)).collect(),
    };
    run(&cfg).expect("run succeeds")
}

#[test]
fn pass_surface_is_clean() {
    let report = run_fx(
        "fixture/pass/DESIGN.md",
        &[
            "fixture/pass/tokens.css",
            "fixture/pass/app.css",
            "fixture/pass/theme.slint",
            "fixture/pass/screen.slint",
            "fixture/pass/host.rs",
        ],
    );
    assert_eq!(report.exit_code(), 0);
    assert_eq!(report.score(), 0);
    assert!(
        report.findings.is_empty(),
        "conforming surface produced findings: {:?}",
        report.findings
    );
    // The portal class ran (lock declares a file chooser and host.rs
    // wires it) — no portal coverage note.
    assert!(
        !report
            .coverage
            .iter()
            .any(|n| n.contains("portal rule class not run")),
        "portal class should have run: {:?}",
        report.coverage
    );
}

#[test]
fn kept_as_theirs_is_listed_not_flagged() {
    let report = run_fx(
        "fixture/kept/DESIGN.md",
        &["fixture/kept/tokens.css", "fixture/kept/app.css"],
    );
    assert_eq!(report.exit_code(), 0);
    assert_eq!(report.score(), 0);
    assert_eq!(report.kept.len(), 2, "kept lines: {:?}", report.kept);
    let rendered = report.render();
    assert!(rendered.contains("[kept as theirs]"));
    assert!(rendered.contains("gradient wash"));
    assert!(rendered.contains("blur backdrop"));
}

#[test]
fn lock_without_platform_names_the_gap() {
    let report = run_fx(
        "fixture/noplatform/DESIGN.md",
        &["fixture/noplatform/app.css"],
    );
    assert_eq!(report.exit_code(), 0);
    assert_eq!(report.score(), 0);
    assert!(
        report
            .coverage
            .iter()
            .any(|n| n.contains("portal rule class not run")),
        "missing Platform section must be named: {:?}",
        report.coverage
    );
}

#[test]
fn report_ends_with_score_line() {
    let report = run_fx(
        "fixture/fail/dd05/DESIGN.md",
        &["fixture/fail/dd05/tokens.css", "fixture/fail/dd05/app.css"],
    );
    let rendered = report.render();
    let last = rendered.lines().last().unwrap();
    assert!(
        last.starts_with("score: 4 (light) — must 0, drift 2, taste 0"),
        "score line: {last}"
    );
    assert!(rendered.contains("baseline: fixture/fail/dd05/DESIGN.md"));
    assert!(rendered.contains("renders nothing"));
}

#[test]
fn cli_twin_run_is_byte_identical() {
    let bin = env!("CARGO_BIN_EXE_design_drift_check");
    let run_once = || {
        Command::new(bin)
            .current_dir(manifest())
            .args([
                "--lock",
                "fixture/fail/dd05/DESIGN.md",
                "fixture/fail/dd05/tokens.css",
                "fixture/fail/dd05/app.css",
            ])
            .output()
            .expect("cli runs")
    };
    let a = run_once();
    let b = run_once();
    assert_eq!(a.status.code(), Some(0));
    assert_eq!(a.stdout, b.stdout, "twin runs must be byte-identical");
}

#[test]
fn cli_pass_surface_exits_zero() {
    let bin = env!("CARGO_BIN_EXE_design_drift_check");
    let out = Command::new(bin)
        .current_dir(manifest())
        .args([
            "--lock",
            "fixture/pass/DESIGN.md",
            "fixture/pass/tokens.css",
            "fixture/pass/app.css",
            "fixture/pass/theme.slint",
            "fixture/pass/screen.slint",
            "fixture/pass/host.rs",
        ])
        .output()
        .expect("cli runs");
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("score: 0 (clean)"));
}

#[test]
fn registry_is_internally_consistent() {
    let reg = Registry::load().expect("registry loads");
    let implemented = Registry::implemented_classes();
    for sig in reg.all() {
        assert!(
            implemented.contains(&sig.pattern_class.as_str()),
            "registry signature {} names pattern class '{}' with no matcher",
            sig.id,
            sig.pattern_class
        );
        assert!(
            !sig.instance.is_empty(),
            "signature {} has no recorded observed instance",
            sig.id
        );
    }
    for class in implemented {
        assert!(
            reg.all().iter().any(|s| s.pattern_class == *class),
            "matcher class '{class}' has no registry signature"
        );
    }
    // Tier spot-checks against the skill's starter set.
    assert_eq!(reg.tier_of("DD-01"), Tier::Must);
    assert_eq!(reg.tier_of("DD-04"), Tier::Must);
    assert_eq!(reg.tier_of("DD-05"), Tier::Drift);
    assert_eq!(reg.tier_of("DD-09"), Tier::Taste);
    assert_eq!(reg.tier_of("P-01"), Tier::Must);
    assert_eq!(reg.tier_of("P-02"), Tier::Drift);
}

#[test]
fn contrast_matches_wcag_reference_values() {
    let bw = contrast_ratio("#000000", "#ffffff").unwrap();
    assert!((bw - 21.0).abs() < 0.01, "black/white ratio {bw}");
    let same = contrast_ratio("#101418", "#101418").unwrap();
    assert!((same - 1.0).abs() < 0.001);
    // The fixture's failing pair, computed independently.
    let pair = contrast_ratio("#9aa7b4", "#ffffff").unwrap();
    assert!(pair < 4.5 && pair > 2.0, "muted-on-white ratio {pair}");
    // The pass fixture's text pair clears AA comfortably.
    let good = contrast_ratio("#e8ecf1", "#101418").unwrap();
    assert!(good > 10.0, "pass pair ratio {good}");
}

#[test]
fn score_bands_match_the_skill() {
    use design_drift_check::report::Report;
    assert_eq!(Report::band(0), "clean");
    assert_eq!(Report::band(1), "light");
    assert_eq!(Report::band(10), "light");
    assert_eq!(Report::band(11), "noticeable");
    assert_eq!(Report::band(25), "noticeable");
    assert_eq!(Report::band(26), "heavy");
}

#[test]
fn lock_scales_parse_from_the_pass_fixture() {
    let text = std::fs::read_to_string(manifest().join("fixture/pass/DESIGN.md")).unwrap();
    let lock = design_drift_check::lock::Lock::parse("fixture/pass/DESIGN.md", &text).unwrap();
    assert!(lock.space_on_scale(16.0));
    assert!(!lock.space_on_scale(13.0));
    assert!(lock.space_on_scale(0.0));
    assert!(lock.radius_on_scale(8.0));
    assert!(!lock.radius_on_scale(10.0));
    assert_eq!(lock.type_min_px, Some(14.0));
    let platform = lock.platform.expect("platform section parsed");
    assert!(platform.portal);
    assert_eq!(platform.services.len(), 1);
    assert_eq!(platform.services[0].0, "file chooser");
    let _ = Path::new("");
}
