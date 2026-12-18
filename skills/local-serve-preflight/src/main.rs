#![forbid(unsafe_code)]
//! serve_gate — the serve-preflight gate (prevention item P-7).
//!
//! A serve run's numbers are only worth trusting if the run was
//! the run it claimed to be: the binary that was declared is the
//! binary that ran, on the device that was declared, resident
//! above its memory floor, generating above its throughput floor,
//! with positive backend evidence in its log. The contract of
//! record (`sglang-fleet-20261208/VERDICT-FORMAT.md` §3) fixes
//! that adjudication: given a `serve-gate/1` manifest declaring
//! the incumbent identity and the floors, this checker decides
//! PASS/FAIL against the run's `serve-verdict/1` artefact,
//! deterministically, with the measured numbers on the record.
//! The rule of record: no verdict artefact = INVALID, never
//! "armed" or "pending" — a missing verdict file is a FAIL, not
//! a load error.
//!
//! It is a decide()-class checker in the estate idiom (cf.
//! `pool_gate`, `lane_record_check`): zero-dependency, no state,
//! no daemon, explicitly NOT an MCP server.
//!
//! Usage:
//!   serve_gate <MANIFEST> [--out <VERDICT_PATH>]
//!   serve_gate --defaults
//!
//! Exit codes: 0 = PASS, 1 = a check FAILed, 2 = usage error or a
//! manifest load refusal.

mod gate;
mod manifest;
mod sha256;
mod verdict;

use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use manifest::MANIFEST_BYTES_MAX;

const USAGE: &str = "\
usage: serve_gate <MANIFEST> [--out <VERDICT_PATH>]
       serve_gate --defaults

Adjudicates a serve-verdict/1 artefact against the identities and
floors declared in a serve-gate/1 manifest. Exit codes: 0 PASS,
1 FAIL, 2 usage/load error.";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("serve-gate: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
    }
    if args.iter().any(|a| a == "--defaults") {
        println!("manifest format: serve-gate/1");
        println!("verdict format: serve-verdict/1");
        println!("residency-floor: no default — declared in the manifest (residency-floor-mib)");
        println!(
            "throughput-floor: no default — declared in the manifest (throughput-floor-tok-per-s)"
        );
        return Ok(ExitCode::SUCCESS);
    }

    let manifest_path = PathBuf::from(&args[0]);
    let mut out_path: Option<PathBuf> = None;
    let mut index = 1;
    while index < args.len() {
        if args[index] == "--out" && index + 1 < args.len() {
            out_path = Some(PathBuf::from(&args[index + 1]));
            index += 2;
        } else {
            return Err(format!("unrecognised argument `{}`\n{USAGE}", args[index]));
        }
    }

    let text = read_manifest(&manifest_path)?;
    let parsed = manifest::parse(&text).map_err(|e| e.to_string())?;
    let verdict = gate::evaluate(&parsed);

    let rendered = render(&manifest_path, &parsed, &verdict);
    println!("{rendered}");
    if let Some(path) = out_path {
        fs::write(&path, format!("{rendered}\n"))
            .map_err(|e| format!("cannot write verdict to `{}`: {e}", path.display()))?;
    }
    if verdict.passed() {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::from(1))
    }
}

fn read_manifest(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path)
        .map_err(|e| format!("cannot open manifest `{}`: {e}", path.display()))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|e| format!("cannot read manifest `{}`: {e}", path.display()))?;
    if bytes.len() as u64 > MANIFEST_BYTES_MAX {
        return Err(format!(
            "manifest `{}` exceeds {MANIFEST_BYTES_MAX} bytes",
            path.display()
        ));
    }
    String::from_utf8(bytes)
        .map_err(|_| format!("manifest `{}` is not valid UTF-8", path.display()))
}

fn render(manifest_path: &Path, manifest: &manifest::Manifest, verdict: &gate::Verdict) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "serve-gate verdict — manifest: {}\n",
        manifest_path.display()
    ));
    out.push_str(&format!("engine: {}\n", manifest.engine));
    out.push_str(&format!(
        "device: {} ({})\n",
        manifest.device_name, manifest.device_uuid
    ));
    out.push_str(&format!(
        "floors: residency {} MiB, throughput {} tok/s\n",
        manifest.residency_floor_mib, manifest.throughput_floor.source
    ));
    for check in &verdict.checks {
        out.push_str(&format!(
            "check {}: {} — {}\n",
            check.name,
            if check.pass { "PASS" } else { "FAIL" },
            check.detail
        ));
    }
    out.push_str(&format!(
        "serve-gate: {}\n",
        if verdict.passed() { "PASS" } else { "FAIL" }
    ));
    out.trim_end().to_string()
}
