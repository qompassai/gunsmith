//! The skillscan gate: gunsmith's enrol-time and serve-time
//! check against the estate malicious-skill checker
//! (`skillscan`, hatch `~/workspace/malicious-skill-checker-20261230`,
//! DESIGN.md/BUILD.md there). Skill content is untrusted data:
//! the gate only ever *invokes the checker binary* over a skill
//! directory; it never executes, sources, or installs anything
//! the checker scanned.
//!
//! Verdict mapping (the checker's exit codes, BUILD.md):
//! - `2` BLOCK — enrol refuses the skill (`GUN-SKILLSCAN-BLOCK`);
//!   serve withholds it and records the hold in
//!   `<data_dir>/skillscan-holds.jsonl` for an Owner ruling.
//! - `1` FINDINGS — below block: the scan report is recorded on
//!   the skill's record at enrol and the skill is served; the
//!   findings are surfaced, never hidden.
//! - `0` CLEAN — no record beyond the recorded verdict.
//! - checker unavailable (binary missing, spawn failure, or no
//!   parseable verdict) — enrol/intake of a NEW skill fails
//!   closed (`GUN-SKILLSCAN-UNAVAILABLE`); a re-ingest of an
//!   already-enrolled skill records `unavailable` and proceeds,
//!   and serving already-enrolled skills continues (the serve
//!   path's existing posture is to serve the census's verified
//!   set; a missing checker must not take the whole corpus
//!   down, and enrolment is the gate that keeps new skills out).
//!
//! Settings, in precedence order: env `GUNSMITH_SKILLSCAN_BIN` /
//! `GUNSMITH_SKILLSCAN_INTEL` > gunsmith.toml keys `skillscan_bin`
//! / `skillscan_intel` > defaults (binary
//! `$HOME/.local/bin/skillscan`; intel
//! `<data_dir>/skillscan-intel.json`, passed only when the file
//! exists — the checker otherwise falls back to its own
//! resolution). Each server keeps its OWN intel cache; refresh
//! it with `skillscan --intel <cache> refresh`.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// The checker's verdict for one skill directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Clean,
    Findings,
    Block,
}

/// One completed scan: the verdict plus the checker's `--json`
/// report, recorded verbatim wherever the gate records it.
#[derive(Debug, Clone)]
pub struct Scan {
    pub verdict: Verdict,
    pub report: Value,
}

/// The gate: checker binary + optional intel bundle override.
/// `Gate::off()` is the explicit no-gate value (tests and any
/// caller that has not commissioned the gate); production
/// callers use [`Gate::from_env`].
#[derive(Debug, Clone)]
pub enum Gate {
    On {
        bin: PathBuf,
        intel: Option<PathBuf>,
    },
    Off,
}

impl Gate {
    /// Resolve the production gate: env > gunsmith.toml >
    /// defaults, per the module docs.
    pub fn from_env() -> Gate {
        let file = crate::fileconfig::load(None).unwrap_or_default();
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let bin = std::env::var_os("GUNSMITH_SKILLSCAN_BIN")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or(file.skillscan_bin)
            .unwrap_or_else(|| home.join(".local").join("bin").join("skillscan"));
        let intel = std::env::var_os("GUNSMITH_SKILLSCAN_INTEL")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or(file.skillscan_intel)
            .unwrap_or_else(|| default_data_dir(&home).join("skillscan-intel.json"));
        Gate::On {
            bin,
            intel: intel.is_file().then_some(intel),
        }
    }

    /// The gate disabled: scans report `unavailable` with the
    /// detail `gate off`, so callers apply their unavailable
    /// posture rather than silently skipping the check.
    pub fn off() -> Gate {
        Gate::Off
    }

    /// Run the checker over one skill directory. `Err(detail)`
    /// is the unavailable case (binary missing, spawn failure,
    /// non-verdict output) — never a verdict.
    pub fn scan(&self, dir: &Path) -> Result<Scan, String> {
        let (bin, intel) = match self {
            Gate::On { bin, intel } => (bin, intel),
            Gate::Off => return Err("gate off".to_string()),
        };
        let mut cmd = Command::new(bin);
        if let Some(intel) = intel {
            cmd.arg("--intel").arg(intel);
        }
        cmd.arg("check").arg(dir).arg("--json");
        let out = cmd
            .output()
            .map_err(|e| format!("skillscan unavailable ({}): {e}", bin.display()))?;
        let report: Value = serde_json::from_slice(&out.stdout).map_err(|_| {
            format!(
                "skillscan unavailable ({}): exit {:?}, no verdict: {}",
                bin.display(),
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            )
        })?;
        let verdict = match report["verdict"].as_str() {
            Some("BLOCK") => Verdict::Block,
            Some("FINDINGS") => Verdict::Findings,
            Some("CLEAN") => Verdict::Clean,
            other => {
                return Err(format!(
                    "skillscan unavailable ({}): unexpected verdict {other:?}",
                    bin.display()
                ));
            }
        };
        Ok(Scan { verdict, report })
    }
}

/// Gunsmith's data dir, resolved the same way
/// [`crate::Config::from_env_with`] resolves it, for the default
/// intel cache home.
fn default_data_dir(home: &Path) -> PathBuf {
    if let Ok(p) = std::env::var("GUNSMITH_DATA_DIR")
        && !p.is_empty()
    {
        return PathBuf::from(p);
    }
    std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home.join(".local").join("share"))
        .join("gunsmith")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An inert test double for the checker binary: verdicts are
    /// keyed on marker FILES in the scanned dir (BLOCKME /
    /// WARNME), never on executing anything in it.
    fn fake_gate(tag: &str) -> (PathBuf, Gate) {
        let dir =
            std::env::temp_dir().join(format!("gunsmith-skillscan-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let script = dir.join("fake-skillscan.sh");
        std::fs::write(
            &script,
            "#!/bin/sh\n\
             target=\"\"\n\
             prev=\"\"\n\
             for a in \"$@\"; do if [ \"$prev\" = \"check\" ]; then target=\"$a\"; fi; prev=\"$a\"; done\n\
             if [ -e \"$target/BLOCKME\" ]; then echo '{\"verdict\":\"BLOCK\",\"score\":999,\"findings\":[{\"layer\":\"CONTENT\",\"rule\":\"CNT-TEST\",\"file\":\"SKILL.md\",\"evidence\":\"inert fixture\",\"weight\":999,\"block\":true}]}'; exit 2; fi\n\
             if [ -e \"$target/WARNME\" ]; then echo '{\"verdict\":\"FINDINGS\",\"score\":50,\"findings\":[{\"layer\":\"CONTENT\",\"rule\":\"CNT-TEST-WARN\",\"file\":\"SKILL.md\",\"evidence\":\"inert fixture\",\"weight\":50,\"block\":false}]}'; exit 1; fi\n\
             echo '{\"verdict\":\"CLEAN\",\"score\":0,\"findings\":[]}'; exit 0\n",
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        (
            dir,
            Gate::On {
                bin: script,
                intel: None,
            },
        )
    }

    fn skill_dir(base: &Path, name: &str, marker: Option<&str>) -> PathBuf {
        let dir = base.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SKILL.md"), "---\nname: x\n---\nbody\n").unwrap();
        if let Some(marker) = marker {
            std::fs::write(dir.join(marker), "inert\n").unwrap();
        }
        dir
    }

    #[test]
    fn verdicts_map_from_exit_and_json() {
        let (base, gate) = fake_gate("verdicts");
        let blocked = skill_dir(&base, "blocked", Some("BLOCKME"));
        let warned = skill_dir(&base, "warned", Some("WARNME"));
        let clean = skill_dir(&base, "clean", None);
        assert_eq!(gate.scan(&blocked).unwrap().verdict, Verdict::Block);
        assert_eq!(gate.scan(&warned).unwrap().verdict, Verdict::Findings);
        assert_eq!(gate.scan(&clean).unwrap().verdict, Verdict::Clean);
    }

    #[test]
    fn missing_binary_is_unavailable_not_a_verdict() {
        let gate = Gate::On {
            bin: PathBuf::from("/nonexistent/skillscan"),
            intel: None,
        };
        let err = gate.scan(Path::new("/tmp")).unwrap_err();
        assert!(err.contains("unavailable"), "{err}");
        assert!(Gate::off().scan(Path::new("/tmp")).is_err());
    }
}
