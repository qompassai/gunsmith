//! skill-catalog — derived sharded skill-search catalog tool.
//!
//! Subcommands:
//!   generate --manifest <census.json> --out <dir> [--date <iso>]
//!   search   --catalog <dir> --scope <sfw|nsfw> [--top N] -- <task text>
//!   head     --catalog <dir> [--scope <sfw|nsfw>] --name <skill>
//!   gates    --catalog <dir> --manifest <census.json> --battery <battery.json>
//!
//! Zero dependencies (stdlib only): the JSON parser, SHA-256, and
//! frontmatter reader are in-tree. The catalog this tool emits is a
//! derived artefact of a skill census; search only NOMINATES skills
//! and never loads, executes, or edits them.

#![forbid(unsafe_code)]

mod gates;
mod generate;
mod json;
mod search;
mod sha256;
mod text;

use std::path::Path;
use std::process::ExitCode;

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

/// Print one skill's head artefact (T2.1 part 1): the default
/// load of a found skill. Resolves the skill through the scope
/// sidecars (the given scope, or both in sfw→nsfw order); an
/// unknown name is an error, never an empty success.
fn head(catalog: &str, scope: Option<&str>, name: &str) -> Result<String, String> {
    let scopes: Vec<&str> = match scope {
        Some(s) => vec![s],
        None => vec!["sfw", "nsfw"],
    };
    for sc in scopes {
        let sdir = Path::new(catalog).join(sc);
        let Ok(raw) = crate::text::read_text(&sdir.join("catalog.json")) else {
            continue;
        };
        let Ok(v) = json::parse(&raw) else {
            continue;
        };
        let Some(entries) = v.get("entries").and_then(|x| x.as_arr()) else {
            continue;
        };
        for e in entries {
            if e.str_or("name").as_deref() == Some(name)
                && let Some(rel) = e.str_or("head_path")
            {
                return crate::text::read_text(&sdir.join(rel));
            }
        }
    }
    Err(format!(
        "no head artefact for skill {name:?} in catalog {catalog}"
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    let rest = &args[1.min(args.len())..];
    let result: Result<String, String> = match cmd {
        "generate" => {
            let manifest = arg_value(rest, "--manifest");
            let out = arg_value(rest, "--out");
            let date = arg_value(rest, "--date").unwrap_or_default();
            match (manifest, out) {
                (Some(m), Some(o)) => generate::run(&m, &o, &date),
                _ => Err(
                    "usage: generate --manifest <census.json> --out <dir> [--date <iso>]".into(),
                ),
            }
        }
        "search" => {
            let catalog = arg_value(rest, "--catalog").unwrap_or_else(|| "catalog".into());
            let scope = arg_value(rest, "--scope").unwrap_or_else(|| "sfw".into());
            let top: usize = arg_value(rest, "--top")
                .and_then(|v| v.parse().ok())
                .unwrap_or(5);
            let task = rest
                .iter()
                .skip_while(|a| a.as_str() != "--")
                .skip(1)
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
            if task.is_empty() {
                Err(
                    "usage: search --catalog <dir> --scope <sfw|nsfw> [--top N] -- <task text>"
                        .into(),
                )
            } else {
                search::search(Path::new(&catalog), &scope, &task, top)
                    .map(|r| json::write(&search::result_json(&r), 0))
            }
        }
        "head" => {
            let catalog = arg_value(rest, "--catalog").unwrap_or_else(|| "catalog".into());
            let scope = arg_value(rest, "--scope");
            let name = arg_value(rest, "--name");
            match name {
                Some(n) => head(&catalog, scope.as_deref(), &n),
                None => {
                    Err("usage: head --catalog <dir> [--scope <sfw|nsfw>] --name <skill>".into())
                }
            }
        }
        "gates" => {
            let catalog = arg_value(rest, "--catalog").unwrap_or_else(|| "catalog".into());
            let manifest = arg_value(rest, "--manifest");
            let battery = arg_value(rest, "--battery");
            match (manifest, battery) {
                (Some(m), Some(b)) => match gates::run(Path::new(&catalog), Path::new(&m), Path::new(&b)) {
                    Ok((report, true)) => {
                        println!("{report}");
                        return ExitCode::SUCCESS;
                    }
                    Ok((report, false)) => {
                        println!("{report}");
                        return ExitCode::FAILURE;
                    }
                    Err(e) => Err(e),
                },
                _ => Err("usage: gates --catalog <dir> --manifest <census.json> --battery <battery.json>".into()),
            }
        }
        _ => Err("usage: skill-catalog <generate|search|head|gates> [args]".into()),
    };
    match result {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
