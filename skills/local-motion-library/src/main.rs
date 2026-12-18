//! CLI for move-library-check. Usage:
//!   move-library-check check FILE
//! Exit codes: 0 = VALID, 1 = INVALID (defects printed, one per line),
//! 2 = usage / IO / parse error (no validation was possible).

use std::process::ExitCode;

use move_library_check::{FILE_BYTES_MAX, parse_json, validate};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 || args[0] != "check" {
        eprintln!("usage: move-library-check check FILE");
        return ExitCode::from(2);
    }
    let path = &args[1];
    let metadata = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("ERROR class=io detail={e}");
            return ExitCode::from(2);
        }
    };
    if metadata.len() > FILE_BYTES_MAX as u64 {
        eprintln!("ERROR class=io detail=file exceeds FILE_BYTES_MAX ({FILE_BYTES_MAX} bytes)");
        return ExitCode::from(2);
    }
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("ERROR class=io detail={e}");
            return ExitCode::from(2);
        }
    };
    let doc = match parse_json(&text) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("ERROR class=parse detail={e}");
            return ExitCode::from(2);
        }
    };
    let (move_count, defects) = validate(&doc);
    if defects.is_empty() {
        println!("verdict=VALID moves={move_count} file={path}");
        ExitCode::SUCCESS
    } else {
        for defect in &defects {
            println!("{defect}");
        }
        println!(
            "verdict=INVALID moves={move_count} defects={}",
            defects.len()
        );
        ExitCode::from(1)
    }
}
