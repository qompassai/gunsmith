//! census-reconcile CLI: count / reconcile / make-fixture.
//!
//! Exit codes mirror the Python original: 0 AGREE (or count
//! printed), 1 DISAGREE, 2 usage or I/O error. The external command
//! in `--cmd` mode runs as an argv list with NO shell.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use census_reconcile::json::{Json, PrintOptions, to_pretty};
use census_reconcile::{enumerate_count, make_fixture, parse_last_int, parse_py_int, py_repr};

fn fail(message: &str) -> i32 {
    eprintln!("census_reconcile: {message}");
    2
}

fn main() -> ExitCode {
    let argv: Vec<OsString> = std::env::args_os().skip(1).collect();
    ExitCode::from(run(&argv) as u8)
}

fn run(argv: &[OsString]) -> i32 {
    if argv.len() < 2 {
        eprintln!("Reconcile an external file count against an independent enumeration.");
        eprintln!("usage: census-reconcile {{count|reconcile|make-fixture}} ...");
        return 2;
    }
    let mode = argv[0].to_string_lossy().into_owned();
    let root_text = argv[1].to_string_lossy().into_owned();
    let root = PathBuf::from(&argv[1]);

    if mode == "make-fixture" {
        return match make_fixture(&root) {
            Ok(manifest) => {
                let doc = Json::Object(vec![
                    ("root".to_string(), Json::Str(manifest.root)),
                    (
                        "expected_count".to_string(),
                        Json::Int(manifest.expected_count as i64),
                    ),
                    (
                        "files".to_string(),
                        Json::Array(manifest.files.into_iter().map(Json::Str).collect()),
                    ),
                ]);
                let text = to_pretty(
                    &doc,
                    PrintOptions {
                        sort_keys: false,
                        ensure_ascii: false,
                    },
                );
                println!("{text}");
                0
            }
            Err(message) => fail(&message),
        };
    }

    if !root.is_dir() {
        return fail(&format!("root {} is not a directory", py_repr(&root_text)));
    }

    let (own, errors) = enumerate_count(&root);
    if !errors.is_empty() {
        for error in &errors {
            eprintln!("census_reconcile: enumeration error: {error}");
        }
        return 2;
    }

    match mode.as_str() {
        "count" => {
            println!("{own}");
            0
        }
        "reconcile" => reconcile(&root, own, &argv[2..]),
        _ => fail(&format!("unknown mode {}", py_repr(&mode))),
    }
}

fn reconcile(_root: &Path, own: u64, rest: &[OsString]) -> i32 {
    let external: i64 = if rest.len() == 2 && rest[0].to_string_lossy() == "--count" {
        let text = rest[1].to_string_lossy();
        match parse_py_int(&text) {
            Some(value) => value,
            None => {
                return fail(&format!("--count needs an integer, got {}", py_repr(&text)));
            }
        }
    } else if rest.len() >= 2 && rest[0].to_string_lossy() == "--cmd" {
        match external_count_from_cmd(&rest[1..]) {
            Ok(value) => value,
            Err(message) => return fail(&message),
        }
    } else {
        return fail("reconcile needs --count N or --cmd CMD [ARG ...]");
    };
    let verdict = if external == own as i64 {
        "AGREE"
    } else {
        "DISAGREE"
    };
    println!("external={external} independent={own} verdict={verdict}");
    if external == own as i64 { 0 } else { 1 }
}

/// Run `argv` with no shell; take the last integer of its stdout.
fn external_count_from_cmd(argv: &[OsString]) -> Result<i64, String> {
    let output = Command::new(&argv[0])
        .args(&argv[1..])
        .output()
        .map_err(|error| {
            format!(
                "could not run external command {}: {error}",
                py_repr(&argv[0].to_string_lossy())
            )
        })?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    parse_last_int(&text).ok_or_else(|| {
        let rc = match output.status.code() {
            Some(code) => code,
            None => {
                #[cfg(unix)]
                {
                    use std::os::unix::process::ExitStatusExt;
                    -output.status.signal().unwrap_or(0)
                }
                #[cfg(not(unix))]
                {
                    -1
                }
            }
        };
        format!("external command printed no integer count (rc={rc})")
    })
}
