//! skill-bench-pilot — the bounded pilot runner of the
//! twin registry workflow (DESIGN §5.2): paired
//! with-skill / without-skill arms over a skill's
//! `evals/evals.json` cases that carry deterministic
//! `checks[]` (command checks in argv-array form).
//!
//! The without arm runs each check in an empty scratch
//! directory; the with arm runs it in the skill's own
//! directory (the skill on the working path). A case passes
//! an arm when every check exits 0 within
//! `CHECK_TIMEOUT_SECS`. Cases without deterministic checks
//! are reported as unmeasured, never scored by assertion.
//!
//! Output: the runner report JSON that
//! `gunsmith skill-benchmark record` consumes (its Wilson
//! arithmetic is recomputed there, never trusted from
//! here), plus a BENCHMARK.md in the plan's shape —
//! per-dimension lines for the dimensions the deterministic
//! arms can honestly score (correctness, efficiency from
//! wall-time data); security / discoverability /
//! effectiveness are recorded UNMEASURED.
//!
//! An agent-driving (Tier-3) runner is the P4 remainder and
//! is NOT this tool.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use serde_json::{Value, json};

/// Bound, in seconds, on one deterministic check.
const CHECK_TIMEOUT_SECS: &str = "15";
/// Hard bound on cases the pilot will run.
const CASES_MAX: usize = 10_000;

fn is_negative(case: &Value) -> bool {
    matches!(case.get("expected_skill"), Some(Value::Null))
        || matches!(case.get("should_trigger"), Some(Value::Bool(false)))
}

/// Run one check (argv array) in `cwd`; true iff exit 0.
fn run_check(argv: &[Value], cwd: &Path) -> bool {
    let Some(prog) = argv.first().and_then(Value::as_str) else {
        return false;
    };
    let rest: Vec<&str> = argv.iter().skip(1).filter_map(Value::as_str).collect();
    let mut full: Vec<&str> = vec![CHECK_TIMEOUT_SECS, prog];
    full.extend(rest);
    Command::new("timeout")
        .args(&full)
        .current_dir(cwd)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Score one arm: (pass, total, wall_ms) over the cases
/// that carry deterministic checks.
fn run_arm(cases: &[Value], cwd: &Path) -> (u64, u64, u128) {
    let started = Instant::now();
    let mut pass = 0u64;
    let mut total = 0u64;
    for case in cases {
        let Some(checks) = case.get("checks").and_then(Value::as_array) else {
            continue;
        };
        if checks.is_empty() {
            continue;
        }
        total += 1;
        let ok = checks.iter().all(|check| {
            check
                .get("command")
                .and_then(Value::as_array)
                .is_some_and(|argv| run_check(argv, cwd))
        });
        if ok {
            pass += 1;
        }
    }
    (pass, total, started.elapsed().as_millis())
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let Some(skill_dir) = argv.first().map(PathBuf::from) else {
        eprintln!("usage: skill-bench-pilot <skill-dir> [--out REPORT.json] [--benchmark-md FILE]");
        return ExitCode::from(2);
    };
    let mut out_path: Option<PathBuf> = None;
    let mut md_path: Option<PathBuf> = None;
    let mut i = 1;
    while i < argv.len() {
        match argv[i].as_str() {
            "--out" => {
                out_path = argv.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            "--benchmark-md" => {
                md_path = argv.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            other => {
                eprintln!("skill-bench-pilot: unknown argument {other}");
                return ExitCode::from(2);
            }
        }
    }
    let dataset_path = skill_dir.join("evals").join("evals.json");
    let Ok(bytes) = std::fs::read(&dataset_path) else {
        eprintln!(
            "skill-bench-pilot: no readable evals/evals.json under {}",
            skill_dir.display()
        );
        return ExitCode::FAILURE;
    };
    let Ok(doc) = serde_json::from_slice::<Value>(&bytes) else {
        eprintln!("skill-bench-pilot: evals.json does not parse");
        return ExitCode::FAILURE;
    };
    let name = doc
        .get("skill_name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let cases: Vec<Value> = doc
        .get("evals")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .take(CASES_MAX)
        .collect();
    let negatives = cases.iter().filter(|c| is_negative(c)).count() as u64;
    let scratch = std::env::temp_dir().join(format!("skill-bench-pilot-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    if std::fs::create_dir_all(&scratch).is_err() {
        eprintln!("skill-bench-pilot: cannot create scratch dir");
        return ExitCode::FAILURE;
    }
    let (without_pass, without_total, without_ms) = run_arm(&cases, &scratch);
    let (with_pass, with_total, with_ms) = run_arm(&cases, &skill_dir);
    let _ = std::fs::remove_dir_all(&scratch);
    let paired = with_total.min(without_total);
    let unmeasured: Vec<Value> = cases
        .iter()
        .filter(|c| {
            c.get("checks")
                .and_then(Value::as_array)
                .is_none_or(|checks| checks.is_empty())
        })
        .map(|c| c.get("id").cloned().unwrap_or(Value::Null))
        .collect();
    let verdict = match with_pass.cmp(&without_pass) {
        std::cmp::Ordering::Greater => "lift-positive",
        std::cmp::Ordering::Equal => "no-lift",
        std::cmp::Ordering::Less => "lift-negative",
    };
    let date = gunsmith::today();
    let report = json!({
        "skill": name,
        "date": date,
        "runner": "skill-bench-pilot (bounded deterministic pilot, DESIGN §5.2)",
        "cases": cases.len(),
        "negatives": negatives,
        "paired_cases": paired,
        "arms": {
            "with_skill": {"pass": with_pass, "total": with_total, "wall_ms": with_ms},
            "without_skill": {"pass": without_pass, "total": without_total, "wall_ms": without_ms},
        },
        "unmeasured_cases": unmeasured,
        "verdict": verdict,
    });
    let report_text = format!(
        "{}\n",
        serde_json::to_string_pretty(&report).unwrap_or_default()
    );
    match &out_path {
        Some(path) => {
            if std::fs::write(path, &report_text).is_err() {
                eprintln!("skill-bench-pilot: cannot write {}", path.display());
                return ExitCode::FAILURE;
            }
        }
        None => print!("{report_text}"),
    }
    if let Some(path) = &md_path {
        let md = format!(
            "# BENCHMARK: {name}\n\n- date: {date}\n- runner: skill-bench-pilot (bounded deterministic pilot)\n- correctness: with-skill {with_pass}/{with_total} vs without-skill {without_pass}/{without_total} (paired {paired})\n- efficiency: wall-time with-skill {with_ms} ms vs without-skill {without_ms} ms over the deterministic checks\n- security: UNMEASURED\n- discoverability: UNMEASURED\n- effectiveness: UNMEASURED\n- verdict: {verdict}\n"
        );
        if std::fs::write(path, md).is_err() {
            eprintln!("skill-bench-pilot: cannot write {}", path.display());
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
