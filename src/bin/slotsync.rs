//! slotsync — keep `.claude/skills` a generated, hash-gated
//! copy of the canonical `.agents/skills` (Owner ruling,
//! 2027-01-01).
//!
//! usage:
//!   slotsync sync <repo>   rebuild .claude/skills from .agents/skills
//!   slotsync check <repo>  exit 0 iff the two trees agree
//!                          byte-exact (each slot's own README.md
//!                          excluded from the gate)
//!
//! `check` prints one line per divergence, naming the path, and
//! exits 1 when any exist. The library surface is
//! `gunsmith::slotsync`.

use std::path::PathBuf;
use std::process::ExitCode;

use gunsmith::slotsync;

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, repo) = match (argv.first().map(String::as_str), argv.get(1)) {
        (Some(cmd @ ("sync" | "check")), Some(repo)) if argv.len() == 2 => {
            (cmd, PathBuf::from(repo))
        }
        _ => {
            eprintln!("usage: slotsync <sync|check> <repo>");
            return ExitCode::from(2);
        }
    };
    match cmd {
        "sync" => match slotsync::sync(&repo) {
            Ok(report) => {
                println!(
                    "slotsync: {} rebuilt from {} ({} copied, {} removed)",
                    slotsync::GENERATED_SLOT,
                    slotsync::CANONICAL_SLOT,
                    report.copied,
                    report.removed
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("slotsync: {e}");
                ExitCode::FAILURE
            }
        },
        _ => match slotsync::check(&repo) {
            Ok(divergences) if divergences.is_empty() => {
                println!("slotsync: slots in agreement under {}", repo.display());
                ExitCode::SUCCESS
            }
            Ok(divergences) => {
                for d in &divergences {
                    println!("slotsync: DIVERGENT {d}");
                }
                ExitCode::FAILURE
            }
            Err(e) => {
                eprintln!("slotsync: {e}");
                ExitCode::FAILURE
            }
        },
    }
}
