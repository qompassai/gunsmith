//! `lane_record_check` — the record-gate checker.
//!
//! Usage:
//!   lane_record_check <RECORD_PATH> [--require SECTION]...
//!   lane_record_check --manifest <MANIFEST_PATH> [--require SECTION]...
//!
//! Prints one verdict line per expected record (PRESENT / MISSING /
//! HOLLOW) and a summary. Exit codes: 0 when every record is PRESENT,
//! 1 when any record is MISSING or HOLLOW (the set is INCOMPLETE),
//! 2 on usage or manifest-load errors.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use lane_record_check::{ManifestEntry, Verdict, check_record, load_manifest};

const USAGE: &str = "\
usage:
  lane_record_check <RECORD_PATH> [--require SECTION]...
  lane_record_check --manifest <MANIFEST_PATH> [--require SECTION]...";

/// What the command line asked for, after validation.
enum Request {
    Single {
        record_path: PathBuf,
        required_sections: Vec<String>,
    },
    Manifest {
        manifest_path: PathBuf,
        required_sections: Vec<String>,
    },
}

/// Why the command line could not be carried out.
enum CliError {
    Usage(String),
    ManifestLoad(String),
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(all_present) => {
            if all_present {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(CliError::Usage(message)) => {
            eprintln!("error: {message}\n{USAGE}");
            ExitCode::from(2)
        }
        Err(CliError::ManifestLoad(message)) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<bool, CliError> {
    let entries = collect_entries(args)?;
    let mut present_count: usize = 0;
    let mut missing_count: usize = 0;
    let mut hollow_count: usize = 0;
    for entry in &entries {
        let check = check_record(&entry.record_path, &entry.required_sections);
        match check.verdict {
            Verdict::Present => present_count += 1,
            Verdict::Missing => missing_count += 1,
            Verdict::Hollow => hollow_count += 1,
        }
        print_check(&check.path, check.verdict, &check.detail);
    }
    let total = entries.len();
    let complete = missing_count == 0 && hollow_count == 0;
    let state = if complete { "COMPLETE" } else { "INCOMPLETE" };
    println!(
        "record-gate: {present_count} present, {missing_count} missing, \
         {hollow_count} hollow of {total} — {state}"
    );
    Ok(complete)
}

fn print_check(path: &std::path::Path, verdict: Verdict, detail: &str) {
    if detail.is_empty() {
        println!("{} {}", verdict.as_str(), path.display());
    } else {
        println!("{} {} — {}", verdict.as_str(), path.display(), detail);
    }
}

fn collect_entries(args: &[String]) -> Result<Vec<ManifestEntry>, CliError> {
    let request = parse_args(args)?;
    match request {
        Request::Single {
            record_path,
            required_sections,
        } => Ok(vec![ManifestEntry {
            record_path,
            required_sections,
        }]),
        Request::Manifest {
            manifest_path,
            required_sections,
        } => {
            let mut entries = load_manifest(&manifest_path)
                .map_err(|error| CliError::ManifestLoad(error.to_string()))?;
            for entry in &mut entries {
                for section in &required_sections {
                    if !entry.required_sections.contains(section) {
                        entry.required_sections.push(section.clone());
                    }
                }
            }
            Ok(entries)
        }
    }
}

fn parse_args(args: &[String]) -> Result<Request, CliError> {
    let mut positional: Vec<PathBuf> = Vec::new();
    let mut manifest_path: Option<PathBuf> = None;
    let mut required_sections: Vec<String> = Vec::new();
    let mut index: usize = 0;
    while index < args.len() {
        let arg = &args[index];
        match arg.as_str() {
            "--manifest" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| CliError::Usage(String::from("--manifest needs a path")))?;
                manifest_path = Some(PathBuf::from(value));
            }
            "--require" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| CliError::Usage(String::from("--require needs a section")))?;
                required_sections.push(value.clone());
            }
            "--help" | "-h" => {
                return Err(CliError::Usage(String::from("help requested")));
            }
            _ if arg.starts_with("--") => {
                return Err(CliError::Usage(format!("unknown flag: {arg}")));
            }
            _ => positional.push(PathBuf::from(arg)),
        }
        index += 1;
    }
    match (manifest_path, positional.len()) {
        (Some(path), 0) => Ok(Request::Manifest {
            manifest_path: path,
            required_sections,
        }),
        (None, 1) => Ok(Request::Single {
            record_path: positional[0].clone(),
            required_sections,
        }),
        (Some(_), _) => Err(CliError::Usage(String::from(
            "--manifest cannot be combined with a record path",
        ))),
        (None, _) => Err(CliError::Usage(String::from(
            "give exactly one record path, or --manifest",
        ))),
    }
}
