#![forbid(unsafe_code)]
//! design_drift_check — the design-drift checker.
//!
//! A UI surface is checked against *its own* declared system: its
//! design lock (`DESIGN.md`, per the local-design-lock skill) and its
//! token sources (CSS custom properties, Slint theme globals). Slop
//! is drift from that declared system toward generic defaults — a
//! value the lock declares is the product's own and is never a
//! finding; an undeclared one that matches a known default signature
//! is. Findings are tiered must / drift / taste and summed into a
//! triage score (must=5, drift=2, taste=1).
//!
//! The checker is a decide()-class estate checker in the schisma /
//! pool_gate idiom: zero-dependency Rust, deterministic (same tree +
//! same lock → byte-identical report), read-only, offline, and
//! explicitly NOT an MCP server. It reads code; it renders nothing,
//! and its report says so.
//!
//! Exit codes (the skill's checker contract):
//!   0 = no `must` finding; 1 = a `must` is present;
//!   2 = baseline or inputs missing/invalid (loud, never a silent pass).

pub mod lock;
pub mod registry;
pub mod report;
pub mod scan;
pub mod tokens;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// One input file to check: the path as given on the command line
/// (echoed verbatim in findings) plus its decoded text.
#[derive(Debug, Clone)]
pub struct InputFile {
    pub display: String,
    pub path: PathBuf,
    pub text: String,
}

/// Everything a run needs. Paths are carried as given so the report
/// is byte-stable for a given invocation shape.
#[derive(Debug, Clone)]
pub struct RunConfig {
    pub lock_path: String,
    pub token_files: Vec<String>,
    pub catalogue: Option<String>,
    pub files: Vec<InputFile>,
}

/// A run failure that maps to exit code 2: the baseline or the inputs
/// are missing/invalid. Always loud, never a silent pass.
#[derive(Debug)]
pub struct InputError(pub String);

impl std::fmt::Display for InputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for InputError {}

/// Run the full check battery and build the report.
pub fn run(cfg: &RunConfig) -> Result<report::Report, InputError> {
    let reg = registry::Registry::load()?;

    let lock_text = read_named(&cfg.lock_path, "design lock")?;
    let lock = lock::Lock::parse(&cfg.lock_path, &lock_text)?;

    // Token evidence: explicit token files first, then the lock's own
    // palette values, then definitions harvested from the checked
    // files themselves (:root blocks, Slint globals).
    let mut tokens = tokens::TokenSet::new();
    for tf in &cfg.token_files {
        let text = read_named(tf, "token source")?;
        tokens.harvest(tf, &text, tokens::HarvestMode::TokenFile);
    }
    tokens.harvest_lock(&lock);
    for f in &cfg.files {
        tokens.harvest(&f.display, &f.text, tokens::HarvestMode::CheckedFile);
    }

    let catalogue = match &cfg.catalogue {
        Some(path) => {
            let text = read_named(path, "component catalogue")?;
            Some(scan::Catalogue::parse(path, &text)?)
        }
        None => None,
    };

    let ctx = scan::Ctx {
        reg: &reg,
        lock: &lock,
        tokens: &tokens,
        catalogue: catalogue.as_ref(),
        token_files: cfg.token_files.iter().cloned().collect(),
    };

    let mut findings: Vec<report::Finding> = Vec::new();
    // Global checks (token-pair contrast, portal class) run once over
    // the whole input set, not per file.
    scan::check_contrast(&ctx, &mut findings);
    for f in &cfg.files {
        scan::scan_file(&ctx, f, &mut findings);
    }
    scan::check_portal(&ctx, &cfg.files, &mut findings);
    if let Some(cat) = &catalogue {
        scan::check_reimplemented(&ctx, cat, &cfg.files, &mut findings);
    }

    let kept = scan::kept_as_theirs(&lock, &cfg.files);
    let coverage = coverage_notes(&lock, catalogue.as_ref(), &cfg.files);

    // Deterministic order: tier (must, drift, taste), then path,
    // then line, then signature id. Duplicates (same file/line/id)
    // collapse — one line per finding.
    let mut seen = BTreeSet::new();
    findings.retain(|f| seen.insert((f.path.clone(), f.line, f.id.clone(), f.message.clone())));
    findings.sort_by(|a, b| {
        tier_rank(a.tier)
            .cmp(&tier_rank(b.tier))
            .then_with(|| a.path.cmp(&b.path))
            .then_with(|| a.line.cmp(&b.line))
            .then_with(|| a.id.cmp(&b.id))
            .then_with(|| a.message.cmp(&b.message))
    });

    Ok(report::Report {
        lock_path: cfg.lock_path.clone(),
        findings,
        kept,
        coverage,
    })
}

fn tier_rank(t: registry::Tier) -> u8 {
    match t {
        registry::Tier::Must => 0,
        registry::Tier::Drift => 1,
        registry::Tier::Taste => 2,
    }
}

fn read_named(path: &str, what: &str) -> Result<String, InputError> {
    std::fs::read_to_string(path)
        .map_err(|e| InputError(format!("cannot read {what} '{path}': {e}")))
}

fn coverage_notes(
    lock: &lock::Lock,
    catalogue: Option<&scan::Catalogue>,
    files: &[InputFile],
) -> Vec<String> {
    let mut notes = Vec::new();
    if lock.platform.is_none() {
        notes.push("portal rule class not run — the lock has no Platform section".to_string());
    }
    match catalogue {
        None => {
            notes.push("DD-08 not run — no component catalogue supplied (--catalogue)".to_string());
        }
        Some(cat) if !cat.structural => {
            notes.push(
                "DD-08 not run — the catalogue carries no component structure (names only)"
                    .to_string(),
            );
        }
        _ => {}
    }
    if lock.type_min_px.is_none() {
        notes.push("DD-12 not run — the lock's Type section declares no size scale".to_string());
    }
    if lock.space_steps.is_empty() && lock.space_base.is_none() {
        notes.push("DD-06 not run — the lock's Space section declares no scale".to_string());
    }
    if lock.shape_radii.is_empty() && !lock.shape_pill {
        notes.push("DD-07 not run — the lock's Shape section declares no radius scale".to_string());
    }
    if !files.iter().any(|f| is_style_file(&f.display)) {
        notes.push(
            "no style files in the input set — token/scale checks had nothing to scan".to_string(),
        );
    }
    notes
}

/// Style files carry the token/scale signatures (CSS + Slint).
pub fn is_style_file(display: &str) -> bool {
    let lower = display.to_ascii_lowercase();
    lower.ends_with(".css") || lower.ends_with(".slint")
}

/// Host-code files carry the portal rule class.
pub fn is_host_file(display: &str) -> bool {
    let lower = display.to_ascii_lowercase();
    lower.ends_with(".rs")
        || lower.ends_with(".ts")
        || lower.ends_with(".tsx")
        || lower.ends_with(".js")
        || lower.ends_with(".kt")
        || lower.ends_with(".swift")
}

/// File-kind dispatch used by the scanners.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Css,
    Slint,
    Html,
    Host,
    Other,
}

pub fn kind_of(display: &str) -> Kind {
    let lower = display.to_ascii_lowercase();
    if lower.ends_with(".css") {
        Kind::Css
    } else if lower.ends_with(".slint") {
        Kind::Slint
    } else if lower.ends_with(".html") || lower.ends_with(".htm") {
        Kind::Html
    } else if is_host_file(display) {
        Kind::Host
    } else {
        Kind::Other
    }
}

pub fn read_input_file(path: &Path) -> Result<InputFile, InputError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| InputError(format!("cannot read input file '{}': {e}", path.display())))?;
    Ok(InputFile {
        display: path.to_string_lossy().into_owned(),
        path: path.to_path_buf(),
        text,
    })
}
