#![forbid(unsafe_code)]
//! design_drift_check — CLI.
//!
//! Usage:
//!   design_drift_check --lock <DESIGN.md> [--tokens <file>]...
//!                      [--catalogue <file>] <file>...
//!   design_drift_check --lock <DESIGN.md> --changed [--root <dir>]
//!   design_drift_check --registry
//!
//! Exit codes: 0 = no `must` finding; 1 = a `must` is present;
//! 2 = baseline or inputs missing/invalid (loud, never a silent
//! pass). The checker is read-only and offline.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use design_drift_check::{InputError, RunConfig, read_input_file, registry, run};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match cli(&args) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

fn cli(args: &[String]) -> Result<u8, InputError> {
    let mut lock: Option<String> = None;
    let mut token_files: Vec<String> = Vec::new();
    let mut catalogue: Option<String> = None;
    let mut changed = false;
    let mut root = ".".to_string();
    let mut files: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "--lock" => {
                lock = Some(take_value(args, &mut i, "--lock")?);
            }
            "--tokens" => {
                token_files.push(take_value(args, &mut i, "--tokens")?);
            }
            "--catalogue" => {
                catalogue = Some(take_value(args, &mut i, "--catalogue")?);
            }
            "--root" => {
                root = take_value(args, &mut i, "--root")?;
            }
            "--changed" => {
                changed = true;
            }
            "--registry" => {
                print_registry()?;
                return Ok(0);
            }
            "--version" => {
                println!("design_drift_check {}", env!("CARGO_PKG_VERSION"));
                return Ok(0);
            }
            "--help" | "-h" => {
                print_usage();
                return Ok(0);
            }
            other if other.starts_with("--") => {
                return Err(InputError(format!("unknown option '{other}' (see --help)")));
            }
            other => {
                files.push(other.to_string());
            }
        }
        i += 1;
    }

    let lock = lock.ok_or_else(|| {
        InputError(
            "no design lock given — --lock <DESIGN.md> is required (no baseline, no check)"
                .to_string(),
        )
    })?;

    let mut inputs = Vec::new();
    for f in &files {
        inputs.push(read_input_file(Path::new(f))?);
    }
    if changed {
        for f in changed_files(&root)? {
            inputs.push(f);
        }
    }
    if inputs.is_empty() {
        return Err(InputError(
            "no input files — pass files to check or --changed".to_string(),
        ));
    }

    let cfg = RunConfig {
        lock_path: lock,
        token_files,
        catalogue,
        files: inputs,
    };
    let report = run(&cfg)?;
    print!("{}", report.render());
    Ok(report.exit_code() as u8)
}

fn take_value(args: &[String], i: &mut usize, flag: &str) -> Result<String, InputError> {
    if *i + 1 >= args.len() {
        return Err(InputError(format!("{flag} needs a value")));
    }
    *i += 1;
    Ok(args[*i].clone())
}

/// Files changed against git HEAD in `root` (staged + unstaged,
/// tracked). Display paths are the paths as git names them, joined
/// onto the root when the root is not the current directory.
fn changed_files(root: &str) -> Result<Vec<design_drift_check::InputFile>, InputError> {
    let output = std::process::Command::new("git")
        .args(["-C", root, "diff", "--name-only", "HEAD"])
        .output()
        .map_err(|e| InputError(format!("--changed: cannot run git: {e}")))?;
    if !output.status.success() {
        return Err(InputError(format!(
            "--changed: git diff failed in '{root}': {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut out = Vec::new();
    for rel in stdout.lines() {
        let rel = rel.trim();
        if rel.is_empty() {
            continue;
        }
        let path: PathBuf = if root == "." {
            PathBuf::from(rel)
        } else {
            Path::new(root).join(rel)
        };
        // A file deleted in the working tree has nothing to check.
        if path.exists() {
            out.push(read_input_file(&path)?);
        }
    }
    Ok(out)
}

fn print_registry() -> Result<(), InputError> {
    let reg = registry::Registry::load()?;
    for s in reg.all() {
        println!(
            "{}\t{}\t{}\t{}\t{}",
            s.id,
            s.tier.name(),
            s.applies,
            s.pattern_class,
            s.evidence
        );
    }
    Ok(())
}

fn print_usage() {
    println!(
        "design_drift_check — check a UI surface against its own design lock\n\
         \n\
         usage:\n\
         \x20 design_drift_check --lock <DESIGN.md> [--tokens <file>]... [--catalogue <file>] <file>...\n\
         \x20 design_drift_check --lock <DESIGN.md> --changed [--root <dir>]\n\
         \x20 design_drift_check --registry\n\
         \n\
         exit codes: 0 = no must finding · 1 = must present · 2 = baseline/inputs invalid"
    );
}
