//! gunsmith — the fleet skill/agent-card manager.
//!
//! Three surfaces over one library (dual-usability):
//! - bare `gunsmith` (or `gunsmith serve`): the rmcp MCP
//!   server on stdio, modern era only (2026-07-28); sessions
//!   open with `server/discover`, legacy `initialize` contact
//!   refused. Its skills surface serves a digest-checked
//!   snapshot, exactly as the remote face does:
//!   `--skills-snapshot <dir>` (or $GUNSMITH_SKILLS_SNAPSHOT_DIR)
//!   names the snapshot to serve; with neither, one is built
//!   from the census under the data dir at first use.
//!   is refused at the era guard with `-32022`.
//! - `gunsmith census | member <member> | verify <member> |
//!   regenerate <member> [--profiles <file.json>] [--source-commit <sha>] | skills | skill-verify <skill> |
//!   adapt-verify <skill> [--record FILE --source-key KEY] | artifact-register <card.json> | artifact-verify <id> | artifact-gates <id> [--receipt FILE] | artifact-reconcile [ROOT ...] |
//!   task-contract <contract.json> | task-run <task-id> |
//!   skills-list [--cursor C] | skills-get <uri> |
//!   drift [--live] | surface <member> | fetch <member> <tool> |
//!   events | events-poll <event-name> [--member M] [--cursor C]
//!   [--max-events N] [--max-age-ms N] |
//!   catalogue | catalogue-queue <cell> <kind> <evidence>
//!   [--summary TEXT] [--proposed-ref SHA] |
//!   catalogue-enrol <queue-id> <new-ref> --gate <gate>=<evidence>... |
//!   census-export [--out FILE] [--generated-at TS] |
//!   task-census-export [--cron-dir DIR] --out FILE [--generated-at TS]`:
//!   the CLI, printing the same JSON the tools return.
//! - `gunsmith tui`: the ratatui roll-call.
//! - `gunsmith serve-remote [--remote-config F]`: the bearer
//!   remote mode — SEP-2640 skills over Streamable HTTP + TLS
//!   from a digest-checked snapshot, for enrolled off-box
//!   consumers; `gunsmith remote snapshot|enrol|revoke|clients`
//!   is its operator CLI (see docs/remote-serving.md).
//!
//! Fleet roots resolve from flags, the environment, or the XDG
//! config file `$XDG_CONFIG_HOME/gunsmith/gunsmith.toml` (see
//! `gunsmith::Config`), in that precedence. Flags: `--config`,
//! `--opt-root`, `--manifest`,
//! `--skills-root` (repeatable), `--mirror-root` (repeatable),
//! `--catalogue-root`, `--data-dir`.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use rmcp::ServiceExt;
use rmcp::transport::async_rw::AsyncRwTransport;
use tokio::sync::Mutex;

use gunsmith::Config;
use gunsmith::events;
use gunsmith::guard;
use gunsmith::ops;
use gunsmith::server;
use gunsmith::skillserve;

const DUPLEX_BUFFER_BYTES: usize = 1024 * 1024;

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    // `--config <file>` names the config file instead of the XDG
    // path; it is consumed here, before Config resolution, and is
    // not a command argument.
    let mut argv: Vec<String> = argv;
    let mut config_path: Option<std::path::PathBuf> = None;
    if let Some(pos) = argv.iter().position(|a| a == "--config") {
        let Some(v) = argv.get(pos + 1).cloned() else {
            return usage_fail("--config needs a value");
        };
        config_path = Some(v.into());
        argv.drain(pos..=pos + 1);
    }
    let argv = argv;
    let mut cfg = Config::from_env_with(config_path.as_deref());
    let mut skills_snapshot: Option<std::path::PathBuf> = None;
    let mut rest: Vec<String> = Vec::new();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--opt-root" => {
                i += 1;
                let Some(v) = argv.get(i) else {
                    return usage_fail("--opt-root needs a value");
                };
                cfg.opt_root = v.into();
            }
            "--manifest" => {
                i += 1;
                let Some(v) = argv.get(i) else {
                    return usage_fail("--manifest needs a value");
                };
                cfg.manifest_path = v.into();
            }
            "--skills-root" => {
                i += 1;
                let Some(v) = argv.get(i) else {
                    return usage_fail("--skills-root needs a value");
                };
                cfg.skills_roots.push(v.into());
            }
            "--mirror-root" => {
                i += 1;
                let Some(v) = argv.get(i) else {
                    return usage_fail("--mirror-root needs a value");
                };
                cfg.mirror_roots.push(v.into());
            }
            "--catalogue-root" => {
                i += 1;
                let Some(v) = argv.get(i) else {
                    return usage_fail("--catalogue-root needs a value");
                };
                cfg.catalogue_root = v.into();
            }
            "--data-dir" => {
                i += 1;
                let Some(v) = argv.get(i) else {
                    return usage_fail("--data-dir needs a value");
                };
                cfg.data_dir = v.into();
            }
            "--skills-snapshot" => {
                i += 1;
                let Some(v) = argv.get(i) else {
                    return usage_fail("--skills-snapshot needs a value");
                };
                skills_snapshot = Some(v.into());
            }
            other => rest.push(other.to_string()),
        }
        i += 1;
    }

    match rest.first().map(String::as_str) {
        None | Some("serve") => serve(cfg, skills_snapshot),
        Some("tui") => match gunsmith::tui::run(cfg) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("gunsmith tui: {e}");
                ExitCode::FAILURE
            }
        },
        Some("cardgen") => cardgen_main(cfg, &rest[1..]),
        Some("serve-remote") => serve_remote_main(&rest[1..]),
        Some("remote") => remote_main(cfg, &rest[1..]),
        Some(cmd) => cli(cfg, cmd, &rest[1..]),
    }
}

fn usage_fail(message: &str) -> ExitCode {
    eprintln!("gunsmith: {message}");
    if message.contains("artifact-gates") || message.contains("receipt") {
        // The receipt envelope, stated at the point of
        // failure (bespoke-twin-cure-20261217 sub-defect
        // 5, ported by gunsmith-scan-port-20261217): a
        // gates or receipt usage error prints the shape
        // it failed to use, so the correction needs no
        // folklore.
        eprintln!(
            "receipt envelope: {}",
            gunsmith::registry::receipt_envelope_help()
        );
    }
    eprintln!(
        "usage: gunsmith [--config F] [--opt-root D] [--manifest F] [--skills-root D] [--mirror-root D] \
         [--catalogue-root D] [--data-dir D] \
         [serve | tui | census | member <member> | verify <member> | regenerate <member> [--profiles FILE] [--source-commit SHA] | skills | \
         skill-verify <skill> | adapt-verify <skill> [--record FILE --source-key KEY] | artifact-register <card.json> | artifact-verify <id> | artifact-gates <id> [--receipt FILE] | artifact-reconcile [ROOT ...] | \
         task-contract <contract.json> | task-run <task-id> [--peer-store-dir D] | \
         skills-list [--cursor C] | skills-get <uri> | \
         drift [--live] | surface <member> | fetch <member> <tool> | \
         events | events-poll <event-name> [--member M] [--cursor C] [--max-events N] \
         [--max-age-ms N] | \
         catalogue | catalogue-queue <cell> <kind> <evidence> [--summary TEXT] \
         [--proposed-ref SHA] | catalogue-enrol <queue-id> <new-ref> \
         [--gate <gate>=<evidence>]... | census-export [--out FILE] [--generated-at TS] | \
         task-census-export [--cron-dir DIR] --out FILE [--generated-at TS] | \
         skill-ingest (--source K --root D | --registry-snapshot F) | \
         skill-reconcile --hatch-root D --primo-root D --registry-snapshot F | \
         skill-eval <skill> | skill-validate <skill> [--scan-report F] | \
         skill-benchmark record <skill> <report.json> | \
         skill-sign <skill> <published-dir> | skill-verify-signature <skill> <published-dir> | \
         skill-export [--export-dir D] | skill-transition <skill> <state> [--reason T] | \
         registry-verify [--export-dir D] | skill-access-bundles [--export-dir D] | \
         plugin-scaffold --target T --name N --out D]"
    );
    ExitCode::from(2)
}

fn cli(cfg: Config, cmd: &str, args: &[String]) -> ExitCode {
    let result = match cmd {
        "census" => ops::fleet_census(&cfg),
        "member" => match args.first() {
            Some(member) => ops::fleet_member(&cfg, &serde_json::json!({"member": member})),
            None => return usage_fail("member needs a member name"),
        },
        "verify" => match args.first() {
            Some(member) => ops::card_verify(&cfg, &serde_json::json!({"member": member})),
            None => return usage_fail("verify needs a member name"),
        },
        "regenerate" => match args.first() {
            Some(member) => {
                let mut payload = serde_json::json!({"member": member});
                // Optional `--profiles <file.json>`: a JSON array
                // of {"name", "args", "env"?} launch profiles, for a
                // member's first profiled regeneration (after
                // that, the card carries its profiles forward).
                let mut j = 1;
                let mut bad = false;
                while j < args.len() {
                    if args[j] == "--source-commit" {
                        // Deploy-carried provenance: the commit
                        // the deployed binary was built from.
                        match args.get(j + 1) {
                            Some(sha) => payload["source_commit"] = serde_json::json!(sha),
                            None => {
                                return usage_fail("regenerate --source-commit needs a commit sha");
                            }
                        }
                        j += 2;
                    } else if args[j] == "--profiles" {
                        match args.get(j + 1).and_then(|path| {
                            std::fs::read_to_string(path).ok().and_then(|text| {
                                serde_json::from_str::<serde_json::Value>(&text).ok()
                            })
                        }) {
                            Some(v) => payload["profiles"] = v,
                            None => {
                                return usage_fail(
                                    "regenerate --profiles needs a readable JSON file",
                                );
                            }
                        }
                        j += 2;
                    } else {
                        eprintln!("gunsmith: regenerate: unknown argument {}", args[j]);
                        bad = true;
                        break;
                    }
                }
                if bad {
                    return usage_fail(
                        "regenerate takes [--profiles <file.json>] [--source-commit <sha>]",
                    );
                }
                ops::card_regenerate(&cfg, &payload)
            }
            None => return usage_fail("regenerate needs a member name"),
        },
        "skills" => ops::skill_census(&cfg),
        "skill-verify" => match args.first() {
            Some(skill) => ops::skill_verify(&cfg, &serde_json::json!({"skill": skill})),
            None => return usage_fail("skill-verify needs a skill name"),
        },
        "adapt-verify" => match args.first() {
            Some(skill) => {
                let mut payload = serde_json::json!({"skill": skill});
                let mut j = 1;
                while j < args.len() {
                    let Some(v) = args.get(j + 1) else {
                        return usage_fail(&format!("{} needs a value", args[j]));
                    };
                    match args[j].as_str() {
                        "--record" => payload["record"] = serde_json::json!(v),
                        "--source-key" => payload["source_key"] = serde_json::json!(v),
                        other => {
                            return usage_fail(&format!("unknown adapt-verify flag: {other}"));
                        }
                    }
                    j += 2;
                }
                ops::adapt_verify(&cfg, &payload)
            }
            None => return usage_fail("adapt-verify needs a skill name"),
        },
        "artifact-register" => match args.first() {
            Some(file) => match std::fs::read_to_string(file) {
                Ok(text) => match serde_json::from_str::<serde_json::Value>(&text) {
                    Ok(payload) => ops::artifact_register(&cfg, &payload),
                    Err(e) => {
                        return usage_fail(&format!(
                            "artifact-register: {file} is not valid JSON: {e}"
                        ));
                    }
                },
                Err(e) => {
                    return usage_fail(&format!("artifact-register: cannot read {file}: {e}"));
                }
            },
            None => return usage_fail("artifact-register needs a card JSON file"),
        },
        "artifact-verify" => match args.first() {
            Some(id) => ops::artifact_card_verify(&cfg, &serde_json::json!({"id": id})),
            None => return usage_fail("artifact-verify needs an artefact id"),
        },
        "artifact-gates" => match args.first() {
            Some(id) => {
                let mut payload = serde_json::json!({"id": id});
                let mut j = 1;
                while j < args.len() {
                    let Some(v) = args.get(j + 1) else {
                        return usage_fail(&format!("{} needs a value", args[j]));
                    };
                    match args[j].as_str() {
                        "--receipt" => match std::fs::read_to_string(v) {
                            Ok(text) => {
                                match serde_json::from_str::<serde_json::Value>(&text) {
                                    Ok(receipt) => payload["submit"] = receipt,
                                    Err(e) => {
                                        return usage_fail(&format!(
                                            "artifact-gates: {v} is not valid JSON: {e}"
                                        ));
                                    }
                                }
                            }
                            Err(e) => {
                                return usage_fail(&format!(
                                    "artifact-gates: cannot read {v}: {e}"
                                ));
                            }
                        },
                        other => {
                            return usage_fail(&format!(
                                "unknown artifact-gates flag: {other}"
                            ));
                        }
                    }
                    j += 2;
                }
                ops::artifact_gate_status(&cfg, &payload)
            }
            None => return usage_fail("artifact-gates needs an artefact id"),
        },
        "artifact-reconcile" => {
            let roots: Vec<serde_json::Value> =
                args.iter().map(|a| serde_json::json!(a)).collect();
            ops::artifact_reconcile(&cfg, &serde_json::json!({"roots": roots}))
        }
        "task-contract" => match args.first() {
            Some(file) => match std::fs::read_to_string(file) {
                Ok(text) => match serde_json::from_str::<serde_json::Value>(&text) {
                    Ok(contract) => {
                        ops::task_contract_check(&cfg, &serde_json::json!({"contract": contract}))
                    }
                    Err(e) => {
                        return usage_fail(&format!(
                            "task-contract: {file} is not valid JSON: {e}"
                        ));
                    }
                },
                Err(e) => {
                    return usage_fail(&format!("task-contract: cannot read {file}: {e}"));
                }
            },
            None => return usage_fail("task-contract needs a contract JSON file"),
        },
        "task-run" => match args.first() {
            Some(id) => {
                let mut payload = serde_json::json!({"task_id": id});
                let mut j = 1;
                while j < args.len() {
                    let Some(v) = args.get(j + 1) else {
                        return usage_fail(&format!("{} needs a value", args[j]));
                    };
                    match args[j].as_str() {
                        "--peer-store-dir" => payload["peer_store_dir"] = serde_json::json!(v),
                        other => {
                            return usage_fail(&format!("unknown task-run flag: {other}"));
                        }
                    }
                    j += 2;
                }
                ops::task_run_check(&cfg, &payload)
            }
            None => return usage_fail("task-run needs a task id"),
        },
        "skills-list" => {
            let mut payload = serde_json::json!({});
            let mut j = 0;
            while j < args.len() {
                let Some(v) = args.get(j + 1) else {
                    return usage_fail(&format!("{} needs a value", args[j]));
                };
                match args[j].as_str() {
                    "--cursor" => payload["cursor"] = serde_json::json!(v),
                    other => return usage_fail(&format!("unknown skills-list flag: {other}")),
                }
                j += 2;
            }
            skillserve::list_cli(&cfg, &payload)
        }
        "skills-get" => match args.first() {
            Some(uri) => skillserve::get_cli(&cfg, &serde_json::json!({"uri": uri})),
            None => return usage_fail("skills-get needs a skill://<name>/SKILL.md uri"),
        },
        "surface" => match args.first() {
            Some(member) => ops::surface_index(&cfg, &serde_json::json!({"member": member})),
            None => return usage_fail("surface needs a member name"),
        },
        "fetch" => match (args.first(), args.get(1)) {
            (Some(member), Some(tool)) => {
                ops::surface_fetch(&cfg, &serde_json::json!({"member": member, "tool": tool}))
            }
            _ => return usage_fail("fetch needs a member name and a tool name"),
        },
        "drift" => {
            let live = args.iter().any(|a| a == "--live");
            ops::drift_report(&cfg, &serde_json::json!({"live": live}))
        }
        "events" => events::list_cli(&cfg, &serde_json::json!({})),
        "events-poll" => {
            let Some(name) = args.first() else {
                return usage_fail("events-poll needs an event name (see: gunsmith events)");
            };
            let mut payload = serde_json::json!({"name": name});
            let mut j = 1;
            while j < args.len() {
                let Some(v) = args.get(j + 1) else {
                    return usage_fail(&format!("{} needs a value", args[j]));
                };
                match args[j].as_str() {
                    "--member" => {
                        payload["arguments"] = serde_json::json!({"member": v});
                    }
                    "--cursor" => payload["cursor"] = serde_json::json!(v),
                    "--max-events" => {
                        let Ok(n) = v.parse::<u64>() else {
                            return usage_fail("--max-events must be a positive integer");
                        };
                        payload["maxEvents"] = serde_json::json!(n);
                    }
                    "--max-age-ms" => {
                        let Ok(n) = v.parse::<u64>() else {
                            return usage_fail("--max-age-ms must be a non-negative integer");
                        };
                        payload["maxAgeMs"] = serde_json::json!(n);
                    }
                    other => return usage_fail(&format!("unknown events-poll flag: {other}")),
                }
                j += 2;
            }
            events::poll_cli(&cfg, &payload)
        }
        "census-export" => {
            let mut out: Option<String> = None;
            let mut generated_at: Option<String> = None;
            let mut j = 0;
            while j < args.len() {
                match args[j].as_str() {
                    "--out" => {
                        let Some(v) = args.get(j + 1) else {
                            return usage_fail("--out needs a value");
                        };
                        out = Some(v.clone());
                        j += 2;
                    }
                    "--generated-at" => {
                        let Some(v) = args.get(j + 1) else {
                            return usage_fail("--generated-at needs a value");
                        };
                        generated_at = Some(v.clone());
                        j += 2;
                    }
                    other => return usage_fail(&format!("unknown census-export flag: {other}")),
                }
            }
            let mut payload = serde_json::json!({});
            if let Some(ts) = &generated_at {
                payload["generated_at"] = serde_json::json!(ts);
            }
            match gunsmith::export::census_export(&cfg, &payload) {
                Ok(document) => match &out {
                    Some(path) => {
                        let text = serde_json::to_string_pretty(&document).unwrap_or_default();
                        match std::fs::write(path, format!("{text}\n")) {
                            Ok(()) => Ok(serde_json::json!({
                                "written": path,
                                "format": document["format"],
                                "source_snapshot_id": document["snapshot"]["source_snapshot_id"],
                            })),
                            Err(e) => Err(gunsmith::ops::Failure {
                                code: "GUN-IO",
                                message: format!("write {path}: {e}"),
                                is_params: false,
                            }),
                        }
                    }
                    None => Ok(document),
                },
                Err(e) => Err(e),
            }
        }
        "task-census-export" => {
            // The folded cron-task census export keeps the
            // Python exporter's own interface and voice: --out
            // is required, the document lands byte-identical,
            // the summary line and the FAIL shape are the
            // original's — a drop-in replacement, so this arm
            // returns its ExitCode directly rather than riding
            // the JSON payload path.
            let mut cron_dir: Option<String> = None;
            let mut out: Option<String> = None;
            let mut generated_at: Option<String> = None;
            let mut j = 0;
            while j < args.len() {
                match args[j].as_str() {
                    "--cron-dir" => {
                        let Some(v) = args.get(j + 1) else {
                            return usage_fail("--cron-dir needs a value");
                        };
                        cron_dir = Some(v.clone());
                        j += 2;
                    }
                    "--out" => {
                        let Some(v) = args.get(j + 1) else {
                            return usage_fail("--out needs a value");
                        };
                        out = Some(v.clone());
                        j += 2;
                    }
                    "--generated-at" => {
                        let Some(v) = args.get(j + 1) else {
                            return usage_fail("--generated-at needs a value");
                        };
                        generated_at = Some(v.clone());
                        j += 2;
                    }
                    other => {
                        return usage_fail(&format!("unknown task-census-export flag: {other}"));
                    }
                }
            }
            let Some(out) = out else {
                return usage_fail("task-census-export needs an --out FILE");
            };
            let cron_dir = cron_dir
                .map(PathBuf::from)
                .unwrap_or_else(|| cfg.home.join("workspace").join("cron.d"));
            let generated_at = generated_at.unwrap_or_else(gunsmith::now_utc);
            return match gunsmith::taskexport::task_census_export(
                &cron_dir,
                &PathBuf::from(&out),
                &generated_at,
            ) {
                Ok(outcome) => {
                    println!("{}", outcome.summary_line);
                    ExitCode::SUCCESS
                }
                Err(failure) => {
                    eprintln!("export-cron-tasks: FAIL: {}", failure.message);
                    ExitCode::FAILURE
                }
            };
        }
        "catalogue" => ops::catalogue_status(&cfg),
        "catalogue-queue" => {
            let (Some(cell), Some(kind), Some(evidence)) = (args.first(), args.get(1), args.get(2))
            else {
                return usage_fail("catalogue-queue needs a cell, a change kind, and evidence");
            };
            let mut payload = serde_json::json!({
                "cell": cell, "kind": kind, "evidence": evidence,
            });
            let mut j = 3;
            while j < args.len() {
                match args[j].as_str() {
                    "--summary" => {
                        let Some(v) = args.get(j + 1) else {
                            return usage_fail("--summary needs a value");
                        };
                        payload["summary"] = serde_json::json!(v);
                        j += 2;
                    }
                    "--proposed-ref" => {
                        let Some(v) = args.get(j + 1) else {
                            return usage_fail("--proposed-ref needs a value");
                        };
                        payload["proposed_ref"] = serde_json::json!(v);
                        j += 2;
                    }
                    other => return usage_fail(&format!("unknown catalogue-queue flag: {other}")),
                }
            }
            ops::catalogue_queue(&cfg, &payload)
        }
        "catalogue-enrol" => {
            let (Some(queue_id), Some(new_ref)) = (args.first(), args.get(1)) else {
                return usage_fail("catalogue-enrol needs a queue id and a new ref");
            };
            let mut evidence = serde_json::Map::new();
            let mut j = 2;
            while j < args.len() {
                if args[j] != "--gate" {
                    return usage_fail("catalogue-enrol accepts only --gate <gate>=<evidence>");
                }
                let Some(pair) = args.get(j + 1) else {
                    return usage_fail("--gate needs a <gate>=<evidence> value");
                };
                let Some((gate, text)) = pair.split_once('=') else {
                    return usage_fail("--gate value must be <gate>=<evidence>");
                };
                evidence.insert(gate.to_string(), serde_json::json!(text));
                j += 2;
            }
            ops::catalogue_enrol(
                &cfg,
                &serde_json::json!({
                    "queue_id": queue_id, "new_ref": new_ref,
                    "gate_evidence": evidence,
                }),
            )
        }
        "skill-ingest" => {
            // skill-ingest --source hatch|primo-home <root> |
            // skill-ingest --registry-snapshot <file>
            let mut payload = serde_json::json!({});
            let mut j = 0;
            while j < args.len() {
                let Some(v) = args.get(j + 1) else {
                    return usage_fail(&format!("{} needs a value", args[j]));
                };
                match args[j].as_str() {
                    "--source" => payload["source_key"] = serde_json::json!(v),
                    "--root" => payload["root"] = serde_json::json!(v),
                    "--registry-snapshot" => {
                        payload["registry_snapshot"] = serde_json::json!(v)
                    }
                    other => {
                        return usage_fail(&format!("unknown skill-ingest flag: {other}"))
                    }
                }
                j += 2;
            }
            if payload.get("registry_snapshot").is_none()
                && (payload.get("source_key").is_none() || payload.get("root").is_none())
            {
                return usage_fail(
                    "skill-ingest needs --source <key> --root <dir>, or --registry-snapshot <file>",
                );
            }
            ops::skill_ingest(&cfg, &payload)
        }
        "skill-reconcile" => {
            let mut payload = serde_json::json!({});
            let mut j = 0;
            while j < args.len() {
                let Some(v) = args.get(j + 1) else {
                    return usage_fail(&format!("{} needs a value", args[j]));
                };
                match args[j].as_str() {
                    "--hatch-root" => payload["hatch_root"] = serde_json::json!(v),
                    "--primo-root" => payload["primo_root"] = serde_json::json!(v),
                    "--registry-snapshot" => {
                        payload["registry_snapshot"] = serde_json::json!(v)
                    }
                    other => {
                        return usage_fail(&format!("unknown skill-reconcile flag: {other}"))
                    }
                }
                j += 2;
            }
            ops::skill_reconcile(&cfg, &payload)
        }
        "skill-eval" => match args.first() {
            Some(skill) => ops::skill_eval(&cfg, &serde_json::json!({"skill": skill})),
            None => return usage_fail("skill-eval needs a skill name"),
        },
        "skill-validate" => match args.first() {
            Some(skill) => {
                let mut payload = serde_json::json!({"skill": skill});
                let mut j = 1;
                while j < args.len() {
                    let Some(v) = args.get(j + 1) else {
                        return usage_fail(&format!("{} needs a value", args[j]));
                    };
                    match args[j].as_str() {
                        "--scan-report" => match std::fs::read_to_string(v) {
                            Ok(text) => match serde_json::from_str::<serde_json::Value>(&text) {
                                Ok(report) => payload["scan_report"] = report,
                                Err(e) => {
                                    return usage_fail(&format!(
                                        "skill-validate: {v} is not valid JSON: {e}"
                                    ));
                                }
                            },
                            Err(e) => {
                                return usage_fail(&format!(
                                    "skill-validate: cannot read {v}: {e}"
                                ));
                            }
                        },
                        other => {
                            return usage_fail(&format!(
                                "unknown skill-validate flag: {other}"
                            ));
                        }
                    }
                    j += 2;
                }
                ops::skill_validate(&cfg, &payload)
            }
            None => return usage_fail("skill-validate needs a skill name"),
        },
        "skill-benchmark" => {
            let (Some("record"), Some(skill), Some(file)) = (
                args.first().map(String::as_str),
                args.get(1),
                args.get(2),
            ) else {
                return usage_fail("skill-benchmark needs: record <skill> <report.json>");
            };
            let text = match std::fs::read_to_string(file) {
                Ok(text) => text,
                Err(e) => {
                    return usage_fail(&format!("skill-benchmark: cannot read {file}: {e}"));
                }
            };
            match serde_json::from_str::<serde_json::Value>(&text) {
                Ok(report) => ops::skill_benchmark_record(
                    &cfg,
                    &serde_json::json!({"skill": skill, "report": report}),
                ),
                Err(e) => {
                    return usage_fail(&format!(
                        "skill-benchmark: {file} is not valid JSON: {e}"
                    ));
                }
            }
        }
        "skill-sign" => match (args.first(), args.get(1)) {
            (Some(skill), Some(dir)) => ops::skill_sign(
                &cfg,
                &serde_json::json!({"skill": skill, "published_dir": dir}),
            ),
            _ => return usage_fail("skill-sign needs a skill name and a published dir"),
        },
        "skill-verify-signature" => match (args.first(), args.get(1)) {
            (Some(skill), Some(dir)) => ops::skill_verify_signature(
                &cfg,
                &serde_json::json!({"skill": skill, "published_dir": dir}),
            ),
            _ => {
                return usage_fail(
                    "skill-verify-signature needs a skill name and a published dir",
                );
            }
        },
        "skill-export" => {
            let mut payload = serde_json::json!({});
            let mut j = 0;
            while j < args.len() {
                let Some(v) = args.get(j + 1) else {
                    return usage_fail(&format!("{} needs a value", args[j]));
                };
                match args[j].as_str() {
                    "--export-dir" => payload["export_dir"] = serde_json::json!(v),
                    other => {
                        return usage_fail(&format!("unknown skill-export flag: {other}"))
                    }
                }
                j += 2;
            }
            ops::skill_export(&cfg, &payload)
        }
        "skill-transition" => match (args.first(), args.get(1)) {
            (Some(skill), Some(to)) => {
                let mut payload = serde_json::json!({"skill": skill, "to": to});
                let mut j = 2;
                while j < args.len() {
                    let Some(v) = args.get(j + 1) else {
                        return usage_fail(&format!("{} needs a value", args[j]));
                    };
                    match args[j].as_str() {
                        "--reason" => payload["reason"] = serde_json::json!(v),
                        other => {
                            return usage_fail(&format!(
                                "unknown skill-transition flag: {other}"
                            ));
                        }
                    }
                    j += 2;
                }
                ops::skill_transition(&cfg, &payload)
            }
            _ => return usage_fail("skill-transition needs a skill name and a target state"),
        },
        "registry-verify" => {
            let mut payload = serde_json::json!({});
            let mut j = 0;
            while j < args.len() {
                let Some(v) = args.get(j + 1) else {
                    return usage_fail(&format!("{} needs a value", args[j]));
                };
                match args[j].as_str() {
                    "--export-dir" => payload["export_dir"] = serde_json::json!(v),
                    other => {
                        return usage_fail(&format!(
                            "unknown registry-verify flag: {other}"
                        ));
                    }
                }
                j += 2;
            }
            ops::registry_verify(&cfg, &payload)
        }
        "skill-access-bundles" => {
            let mut payload = serde_json::json!({});
            let mut j = 0;
            while j < args.len() {
                let Some(v) = args.get(j + 1) else {
                    return usage_fail(&format!("{} needs a value", args[j]));
                };
                match args[j].as_str() {
                    "--export-dir" => payload["export_dir"] = serde_json::json!(v),
                    other => {
                        return usage_fail(&format!(
                            "unknown skill-access-bundles flag: {other}"
                        ));
                    }
                }
                j += 2;
            }
            ops::skill_access_bundles(&cfg, &payload)
        }
        "plugin-scaffold" => {
            let mut payload = serde_json::json!({});
            let mut j = 0;
            while j < args.len() {
                let Some(v) = args.get(j + 1) else {
                    return usage_fail(&format!("{} needs a value", args[j]));
                };
                match args[j].as_str() {
                    "--target" => payload["target"] = serde_json::json!(v),
                    "--name" => payload["name"] = serde_json::json!(v),
                    "--out" => payload["out_dir"] = serde_json::json!(v),
                    other => {
                        return usage_fail(&format!(
                            "unknown plugin-scaffold flag: {other}"
                        ));
                    }
                }
                j += 2;
            }
            if payload.get("target").is_none()
                || payload.get("name").is_none()
                || payload.get("out_dir").is_none()
            {
                return usage_fail(
                    "plugin-scaffold needs --target <surface> --name <name> --out <dir>",
                );
            }
            ops::plugin_scaffold(&cfg, &payload)
        }
        other => return usage_fail(&format!("unknown command: {other}")),
    };
    match result {
        Ok(payload) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&payload).unwrap_or_default()
            );
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!(
                "{}",
                serde_json::json!({"error": {"code": failure.code, "message": failure.message}})
            );
            ExitCode::FAILURE
        }
    }
}

/// The `serve-remote` face: the bearer remote mode
/// (remote-consumers step 1) — Streamable HTTP + TLS over a
/// digest-checked snapshot. The remote config comes from
/// `--remote-config <file>` or `GUNSMITH_REMOTE_CONFIG`.
fn serve_remote_main(args: &[String]) -> ExitCode {
    let from_flag = args
        .iter()
        .position(|a| a == "--remote-config")
        .and_then(|i| args.get(i + 1).cloned());
    let path = from_flag
        .or_else(|| std::env::var("GUNSMITH_REMOTE_CONFIG").ok())
        .map(PathBuf::from);
    let Some(path) = path else {
        return usage_fail("serve-remote needs --remote-config <file> (or GUNSMITH_REMOTE_CONFIG)");
    };
    let cfg = match gunsmith::remote::RemoteConfig::load(&path) {
        Ok(cfg) => cfg,
        Err(f) => {
            eprintln!(
                "{}",
                serde_json::json!({"error": {"code": f.code, "message": f.message}})
            );
            return ExitCode::FAILURE;
        }
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("gunsmith: cannot start runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(gunsmith::remote::serve(cfg)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(f) => {
            eprintln!(
                "{}",
                serde_json::json!({"error": {"code": f.code, "message": f.message}})
            );
            ExitCode::FAILURE
        }
    }
}

/// The `remote` verb family: snapshot building and the
/// enrolment mechanism. These are operator acts over files —
/// enrolment mints a credential into a config file; nothing
/// here starts a server, and the build's gates perform no
/// live enrolment.
fn remote_main(cfg: Config, args: &[String]) -> ExitCode {
    let flag = |name: &str| -> Option<String> {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1).cloned())
    };
    let result = match args.first().map(String::as_str) {
        Some("snapshot") => {
            let out = flag("--out")
                .map(PathBuf::from)
                .unwrap_or_else(|| cfg.data_dir.join("snapshots"));
            gunsmith::snapshot::build(&cfg, &out)
        }
        Some("enrol") => {
            let (Some(path), Some(id)) = (flag("--remote-config"), flag("--id")) else {
                return usage_fail(
                    "remote enrol needs --remote-config <file> --id <id> [--skills a,b,c]",
                );
            };
            let skills = flag("--skills").map(|s| {
                s.split(',')
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty())
                    .collect::<Vec<_>>()
            });
            gunsmith::remote::enrol(std::path::Path::new(&path), &id, skills)
        }
        Some("revoke") => {
            let (Some(path), Some(id)) = (flag("--remote-config"), flag("--id")) else {
                return usage_fail("remote revoke needs --remote-config <file> --id <id>");
            };
            gunsmith::remote::revoke(std::path::Path::new(&path), &id)
        }
        Some("clients") => {
            let Some(path) = flag("--remote-config") else {
                return usage_fail("remote clients needs --remote-config <file>");
            };
            gunsmith::remote::clients(std::path::Path::new(&path))
        }
        _ => {
            return usage_fail(
                "remote takes: snapshot [--out DIR] | enrol --remote-config F --id ID [--skills a,b] | revoke --remote-config F --id ID | clients --remote-config F",
            );
        }
    };
    match result {
        Ok(payload) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&payload).unwrap_or_default()
            );
            ExitCode::SUCCESS
        }
        Err(f) => {
            eprintln!(
                "{}",
                serde_json::json!({"error": {"code": f.code, "message": f.message}})
            );
            ExitCode::FAILURE
        }
    }
}

/// Wire the serve loop: the era guard owns stdio, the SDK
/// service sits behind an in-process duplex, and a pump copies
/// its responses back to stdout (the fleet pattern, as in
/// boudoir's main).
fn serve(cfg: Config, skills_snapshot: Option<std::path::PathBuf>) -> ExitCode {
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("gunsmith: cannot start runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run(cfg, skills_snapshot)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("gunsmith: serve loop ended: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn run(
    cfg: Config,
    skills_snapshot: Option<std::path::PathBuf>,
) -> std::io::Result<()> {
    let (client_side, server_side) = tokio::io::duplex(DUPLEX_BUFFER_BYTES);
    let (server_read, server_write) = tokio::io::split(server_side);
    let (client_read, client_write) = tokio::io::split(client_side);
    let stdout: guard::SharedStdout = Arc::new(Mutex::new(tokio::io::stdout()));

    let ordering = guard::Ordering::new();
    let handler = match skills_snapshot {
        Some(dir) => server::GunsmithServer::with_skills_snapshot_dir(cfg, dir),
        None => server::GunsmithServer::new(cfg),
    };
    let serve = tokio::spawn(async move {
        let transport = AsyncRwTransport::new_server(server_read, server_write);
        match handler.serve(transport).await {
            Ok(running) => running
                .waiting()
                .await
                .map(|_| ())
                .map_err(|e| std::io::Error::other(e.to_string())),
            Err(rmcp::service::ServerInitializeError::ConnectionClosed(_)) => Ok(()),
            Err(e) => Err(std::io::Error::other(e.to_string())),
        }
    });
    let mut pump = tokio::spawn(guard::pump(
        client_read,
        Arc::clone(&stdout),
        Arc::clone(&ordering),
    ));

    let guard_result = guard::run(tokio::io::stdin(), client_write, stdout, ordering).await;
    let serve_result = match serve.await {
        Ok(result) => result,
        Err(e) => Err(std::io::Error::other(e.to_string())),
    };
    if tokio::time::timeout(std::time::Duration::from_secs(2), &mut pump)
        .await
        .is_err()
    {
        pump.abort();
    }
    guard_result.and(serve_result)
}

/// The `cardgen` CLI: non-interactive workflow actions plus
/// the interactive wizard (the TUI surface — a terminal flow
/// over stdin/stdout; see cardgen::run_wizard).
fn cardgen_main(cfg: Config, args: &[String]) -> ExitCode {
    use std::io::Write;
    let sub = args.first().map(String::as_str).unwrap_or("catalog");
    let mut kv: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut i = 1usize;
    while i < args.len() {
        if args[i].starts_with("--") && i + 1 < args.len() {
            kv.insert(args[i][2..].to_string(), args[i + 1].clone());
            i += 2;
        } else {
            i += 1;
        }
    }
    if sub == "wizard" {
        let draft = kv
            .get("draft")
            .cloned()
            .unwrap_or_else(|| "wizard".to_string());
        let out = kv
            .get("out")
            .cloned()
            .unwrap_or_else(|| "agent-card.json".to_string());
        let date = kv
            .get("date")
            .cloned()
            .unwrap_or_else(|| "2026-12-12".to_string());
        let stdin = std::io::stdin();
        let mut input = stdin.lock();
        let stdout = std::io::stdout();
        let mut output = stdout.lock();
        let result = gunsmith::cardgen::run_wizard(
            &cfg,
            kv.get("path").map(String::as_str).unwrap_or("blank"),
            kv.get("arg").map(String::as_str).unwrap_or(""),
            &draft,
            std::path::Path::new(&out),
            &date,
            &mut input,
            &mut output,
        );
        let _ = output.flush();
        return match result {
            Ok(report) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).unwrap_or_default()
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("gunsmith cardgen wizard: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let mut payload = serde_json::json!({"action": sub});
    for key in [
        "path", "template", "category", "draft", "field", "value", "out", "date",
    ] {
        if let Some(v) = kv.get(key) {
            payload[key] = serde_json::json!(v);
        }
    }
    match ops::card_workflow(&cfg, &payload) {
        Ok(report) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&report).unwrap_or_default()
            );
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!(
                "{}",
                serde_json::json!({"error": {"code": failure.code, "message": failure.message}})
            );
            ExitCode::FAILURE
        }
    }
}
