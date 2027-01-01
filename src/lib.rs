//! gunsmith — the fleet skill/agent-card manager.
//!
//! Gunsmith's domain is the fleet itself: the /opt installs on
//! primo, their agent cards and server manifests, and the skills
//! that document them. It holds no member state of its own. Its
//! sources of record are the fleet MANIFEST, each member's
//! `specs/server.json` + `specs/agent-card.json`, each repo's
//! layout under the estate repo standard, and the live members
//! spoken to over MCP with the fleet session discipline.
//!
//! Surfaces (dual-usability): an rmcp MCP server (modern era
//! only, 2026-07-28), a CLI, and a ratatui TUI — all three over
//! the same library operations in [`ops`].

#![forbid(unsafe_code)]

pub mod adapt;
pub mod app;
pub mod card;
pub mod cardgen;
pub mod catalogue;
pub mod client;
pub mod evals;
pub mod events;
pub mod export;
pub mod extconf;
pub mod fileconfig;
pub mod fleet;
pub mod guard;
pub mod hash;
pub mod journal;
pub mod ops;
pub mod registry;
pub mod remote;
pub mod seal;
pub mod server;
pub mod skillcard;
pub mod skillcompat;
pub mod skills;
pub mod skillscan;
pub mod skillserve;
pub mod skillstore;
pub mod slotsync;
pub mod snapshot;
pub mod taskexport;
pub mod taskgate;
pub mod tui;
pub mod view;

use std::path::PathBuf;

/// Runtime configuration: where the fleet lives. Every root is
/// overridable by flag or environment so the same binary runs
/// against fixture fleets in tests and the real fleet in
/// production.
#[derive(Debug, Clone)]
pub struct Config {
    /// The /opt root holding one directory per fleet member.
    pub opt_root: PathBuf,
    /// The fleet manifest of record (MANIFEST.md).
    pub manifest_path: PathBuf,
    /// Mirror roots holding member repos (`~/.GH/Qompass`,
    /// `~/.GH/NTRanch`).
    pub mirror_roots: Vec<PathBuf>,
    /// Skill corpus roots (dirs whose subdirectories are skills).
    pub skills_roots: Vec<PathBuf>,
    /// The wannier checkout whose `catalogue.yml` the template
    /// write path governs (gunsmith ↔ wannier; EVALUATION §4).
    pub catalogue_root: PathBuf,
    /// Gunsmith's own state dir (XDG data home): the catalogue
    /// queue, the enrolment ledger, the writer lock.
    pub data_dir: PathBuf,
    /// Operator home, for default resolution.
    pub home: PathBuf,
}

impl Config {
    /// Resolve from environment + defaults. Flags are applied by
    /// the caller after this.
    pub fn from_env() -> Config {
        Self::from_env_with(None)
    }

    /// Resolve with the XDG config file layer (see
    /// [`fileconfig`]): environment > config file > compiled-in
    /// default, per setting. `explicit` names a `--config` file
    /// instead of the XDG path. A malformed config file panics
    /// with the loader's message — the process refuses to start
    /// rather than silently ignore an operator-written config.
    pub fn from_env_with(explicit: Option<&std::path::Path>) -> Config {
        let file = match fileconfig::load(explicit) {
            Ok(file) => file,
            Err(message) => panic!("{message}"),
        };
        let home = std::env::var("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."));
        let opt_root = std::env::var("GUNSMITH_OPT_ROOT")
            .map(PathBuf::from)
            .ok()
            .or(file.opt_root)
            .unwrap_or_else(|| PathBuf::from("/opt"));
        let manifest_path = match std::env::var("GUNSMITH_MANIFEST") {
            Ok(p) if !p.is_empty() => PathBuf::from(p),
            _ => file
                .manifest_path
                .unwrap_or_else(|| resolve_manifest(&home, &opt_root)),
        };
        let mirror_roots = file.mirror_roots.unwrap_or_else(|| {
            vec![
                home.join(".GH").join("Qompass"),
                home.join(".GH").join("NTRanch"),
            ]
        });
        let skills_roots = file
            .skills_roots
            .unwrap_or_else(|| vec![home.join("workspace").join("custom-skills")]);
        let catalogue_root = std::env::var("GUNSMITH_CATALOGUE_ROOT")
            .map(PathBuf::from)
            .ok()
            .or(file.catalogue_root)
            .unwrap_or_else(|| home.join(".GH").join("Qompass").join("wannier"));
        let data_dir = std::env::var("GUNSMITH_DATA_DIR")
            .map(PathBuf::from)
            .ok()
            .or(file.data_dir)
            .unwrap_or_else(|| {
                std::env::var("XDG_DATA_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| home.join(".local").join("share"))
                    .join("gunsmith")
            });
        Config {
            opt_root,
            manifest_path,
            mirror_roots,
            skills_roots,
            catalogue_root,
            data_dir,
            home,
        }
    }
}

/// Manifest resolution order: `$GUNSMITH_MANIFEST`, the installed
/// copy under the caller's own /opt specs, the estate workspace
/// of record, a seat copy. First existing path wins; if none
/// exists the last candidate is returned so the census can
/// report the manifest as missing rather than guess.
fn resolve_manifest(home: &std::path::Path, opt_root: &std::path::Path) -> PathBuf {
    if let Ok(p) = std::env::var("GUNSMITH_MANIFEST")
        && !p.is_empty()
    {
        return PathBuf::from(p);
    }
    let candidates = [
        opt_root
            .join("gunsmith")
            .join("specs")
            .join("fleet-manifest.md"),
        home.join("workspace")
            .join("opt-fleet-install-20261208")
            .join("MANIFEST.md"),
        home.join(".local")
            .join("share")
            .join("pax")
            .join("gunsmith")
            .join("fleet-manifest.md"),
    ];
    for c in &candidates {
        if c.exists() {
            return c.clone();
        }
    }
    candidates[1].clone()
}

/// Current UTC time as RFC 3339 (`YYYY-MM-DDTHH:MM:SSZ`),
/// for snapshot envelope stamps.
pub fn now_utc() -> String {
    std::process::Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

/// Today's date as `YYYY-MM-DD` (for generatedFrom stamps).
pub fn today() -> String {
    std::process::Command::new("date")
        .arg("+%F")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}
