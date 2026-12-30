//! The skillcompat gate: gunsmith's enrol-time check against
//! the estate skill × agent compatibility checker
//! (`skillcompat`, primo seat
//! `~/.local/share/pax/skillcompat-20261230`; design record
//! hatch `~/workspace/skill-agent-compat-20261230/VALIDATOR.md`).
//! Skill content is untrusted data: the gate only ever
//! *invokes the checker binary* over a skill directory; it
//! never executes, sources, or installs anything the checker
//! scanned.
//!
//! Verdict mapping (the checker's exit codes, VALIDATOR.md):
//! - `2` INCOMPATIBLE for at least one listed agent — enrol
//!   refuses the skill (`GUN-SKILLCOMPAT-BLOCK`) unless a
//!   recorded disposition covers every blocking
//!   (agent, rule) pair for that skill.
//! - `1` COMPATIBLE with warnings (soft findings: documented
//!   limits with documented graceful handling) — enrolled;
//!   the warnings are recorded on the record.
//! - `0` COMPATIBLE everywhere, no warnings.
//! - checker unavailable (binary missing, spawn failure, or
//!   no parseable verdict) — enrol of a NEW skill fails
//!   closed (`GUN-SKILLCOMPAT-UNAVAILABLE`); a re-ingest of an
//!   already-enrolled skill records `unavailable` and
//!   proceeds (the skillscan gate's posture).
//!
//! Dispositions live in a JSON file: an array of
//! `{"skill": <name>, "agents": [<agent id>, ...],
//! "rules": [<rule id>, ...]}` entries. A hard finding
//! (agent, rule) for a skill is covered when some entry for
//! that skill names both the agent and the rule. Covered
//! incompatibilities are stamped on the record with
//! `covered_by_disposition: true`; the dispositions file is
//! the Owner-visible record of accepted divergences.
//!
//! Settings, in precedence order: env
//! `GUNSMITH_SKILLCOMPAT_BIN` /
//! `GUNSMITH_SKILLCOMPAT_DISPOSITIONS` > gunsmith.toml keys
//! `skillcompat_bin` / `skillcompat_dispositions` > defaults
//! (binary `$HOME/.local/bin/skillcompat`; dispositions
//! `<data_dir>/skillcompat-dispositions.json`, used only when
//! the file exists).

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// The checker's verdict for one skill directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Compatible,
    Warnings,
    Incompatible,
}

/// One completed check: the verdict, the hard (agent, rule)
/// pairs behind an Incompatible verdict, the soft-findings
/// count, whether a disposition covers every hard pair, and
/// the checker's `--json` report.
#[derive(Debug, Clone)]
pub struct Check {
    pub verdict: Verdict,
    pub hard: Vec<(String, String)>,
    pub warnings: usize,
    pub covered: bool,
    pub report: Value,
}

impl Check {
    /// Enrol refuses exactly when incompatible and not covered.
    pub fn blocked(&self) -> bool {
        self.verdict == Verdict::Incompatible && !self.covered
    }
}

/// The gate: checker binary + optional dispositions file.
/// `Gate::off()` is the explicit no-gate value (tests and any
/// caller that has not commissioned the gate); production
/// callers use [`Gate::from_env`].
#[derive(Debug, Clone)]
pub enum Gate {
    On {
        bin: PathBuf,
        dispositions: Option<PathBuf>,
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
        let bin = std::env::var_os("GUNSMITH_SKILLCOMPAT_BIN")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or(file.skillcompat_bin)
            .unwrap_or_else(|| home.join(".local").join("bin").join("skillcompat"));
        let dispositions = std::env::var_os("GUNSMITH_SKILLCOMPAT_DISPOSITIONS")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or(file.skillcompat_dispositions)
            .unwrap_or_else(|| default_data_dir(&home).join("skillcompat-dispositions.json"));
        Gate::On {
            bin,
            dispositions: dispositions.is_file().then_some(dispositions),
        }
    }

    /// The gate disabled: checks report `unavailable` with the
    /// detail `gate off`, so callers apply their unavailable
    /// posture rather than silently skipping the check.
    pub fn off() -> Gate {
        Gate::Off
    }

    /// Run the checker over one skill directory and apply the
    /// dispositions file. `Err(detail)` is the unavailable
    /// case — never a verdict.
    pub fn check(&self, dir: &Path, skill_name: &str) -> Result<Check, String> {
        let (bin, dispositions) = match self {
            Gate::On { bin, dispositions } => (bin, dispositions),
            Gate::Off => return Err("gate off".to_string()),
        };
        let out = Command::new(bin)
            .arg("check")
            .arg(dir)
            .arg("--json")
            .output()
            .map_err(|e| format!("skillcompat unavailable ({}): {e}", bin.display()))?;
        let report: Value = serde_json::from_slice(&out.stdout).map_err(|_| {
            format!(
                "skillcompat unavailable ({}): exit {:?}, no verdict: {}",
                bin.display(),
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            )
        })?;
        let mut hard: Vec<(String, String)> = Vec::new();
        let mut warnings = 0usize;
        let mut collect = |owner: &str, findings: &Value| {
            if let Some(findings) = findings.as_array() {
                for f in findings {
                    let rule = f["rule"].as_str().unwrap_or("").to_string();
                    if f["severity"].as_str() == Some("hard") {
                        hard.push((owner.to_string(), rule));
                    } else {
                        warnings += 1;
                    }
                }
            }
        };
        if let Some(agents) = report["agents"].as_object() {
            for (agent, av) in agents {
                collect(agent, &av["findings"]);
            }
        }
        collect("intersection", &report["intersection"]["findings"]);
        hard.sort();
        hard.dedup();
        let verdict = match report["verdict"].as_str() {
            Some("INCOMPATIBLE") => Verdict::Incompatible,
            Some("COMPATIBLE") if warnings > 0 => Verdict::Warnings,
            Some("COMPATIBLE") => Verdict::Compatible,
            other => {
                return Err(format!(
                    "skillcompat unavailable ({}): unexpected verdict {other:?}",
                    bin.display()
                ));
            }
        };
        let covered = verdict == Verdict::Incompatible
            && !hard.is_empty()
            && hard.iter().all(|(agent, rule)| {
                disposition_covers(dispositions.as_deref(), skill_name, agent, rule)
            });
        Ok(Check {
            verdict,
            hard,
            warnings,
            covered,
            report,
        })
    }
}

/// One disposition lookup: does any entry for `skill` name
/// both `agent` and `rule`? A missing or malformed
/// dispositions file covers nothing (fail closed).
fn disposition_covers(path: Option<&Path>, skill: &str, agent: &str, rule: &str) -> bool {
    let Some(path) = path else {
        return false;
    };
    let Ok(bytes) = std::fs::read(path) else {
        return false;
    };
    let Ok(doc) = serde_json::from_slice::<Value>(&bytes) else {
        return false;
    };
    let Some(entries) = doc.as_array() else {
        return false;
    };
    entries.iter().any(|e| {
        e["skill"].as_str() == Some(skill)
            && e["agents"]
                .as_array()
                .is_some_and(|a| a.iter().any(|x| x.as_str() == Some(agent)))
            && e["rules"]
                .as_array()
                .is_some_and(|r| r.iter().any(|x| x.as_str() == Some(rule)))
    })
}

/// Gunsmith's data dir, resolved the same way the skillscan
/// gate resolves it, for the default dispositions home.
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

    /// An inert test double for the checker binary: verdicts
    /// are keyed on marker FILES in the scanned dir
    /// (INCOMPATME / WARNME), never on executing anything in
    /// it. Emits the real checker's `--json` shape.
    fn fake_gate(tag: &str) -> (PathBuf, PathBuf, Gate) {
        let dir =
            std::env::temp_dir().join(format!("gunsmith-skillcompat-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let script = dir.join("fake-skillcompat.sh");
        std::fs::write(
            &script,
            "#!/bin/sh\n\
             target=\"\"\n\
             prev=\"\"\n\
             for a in \"$@\"; do if [ \"$prev\" = \"check\" ]; then target=\"$a\"; fi; prev=\"$a\"; done\n\
             if [ -e \"$target/INCOMPATME\" ]; then echo '{\"verdict\":\"INCOMPATIBLE\",\"agents\":{\"roo\":{\"verdict\":\"INCOMPATIBLE\",\"findings\":[{\"rule\":\"NAME-FORM\",\"severity\":\"hard\",\"evidence\":\"inert fixture\"}]}},\"intersection\":{\"verdict\":\"COMPATIBLE\",\"findings\":[]}}'; exit 2; fi\n\
             if [ -e \"$target/WARNME\" ]; then echo '{\"verdict\":\"COMPATIBLE\",\"agents\":{\"openclaw\":{\"verdict\":\"COMPATIBLE\",\"findings\":[{\"rule\":\"DESC-FORMAT\",\"severity\":\"soft\",\"evidence\":\"inert fixture\"}]}},\"intersection\":{\"verdict\":\"COMPATIBLE\",\"findings\":[]}}'; exit 1; fi\n\
             echo '{\"verdict\":\"COMPATIBLE\",\"agents\":{},\"intersection\":{\"verdict\":\"COMPATIBLE\",\"findings\":[]}}'; exit 0\n",
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let dispositions = dir.join("dispositions.json");
        (
            dir.clone(),
            dispositions,
            Gate::On {
                bin: script,
                dispositions: None,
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
    fn verdicts_map_from_the_double() {
        let (base, _disp, gate) = fake_gate("verdicts");
        let bad = skill_dir(&base, "bad", Some("INCOMPATME"));
        let warned = skill_dir(&base, "warned", Some("WARNME"));
        let clean = skill_dir(&base, "clean", None);
        let check = gate.check(&bad, "bad").unwrap();
        assert_eq!(check.verdict, Verdict::Incompatible);
        assert_eq!(
            check.hard,
            vec![("roo".to_string(), "NAME-FORM".to_string())]
        );
        assert!(check.blocked());
        assert_eq!(
            gate.check(&warned, "warned").unwrap().verdict,
            Verdict::Warnings
        );
        assert_eq!(
            gate.check(&clean, "clean").unwrap().verdict,
            Verdict::Compatible
        );
    }

    #[test]
    fn disposition_covers_only_the_named_pair() {
        let (base, disp_path, gate) = fake_gate("disp");
        let bad = skill_dir(&base, "bad", Some("INCOMPATME"));
        std::fs::write(
            &disp_path,
            "[{\"skill\":\"bad\",\"agents\":[\"roo\"],\"rules\":[\"NAME-FORM\"]}]",
        )
        .unwrap();
        let gate = match gate {
            Gate::On { bin, .. } => Gate::On {
                bin,
                dispositions: Some(disp_path),
            },
            Gate::Off => unreachable!(),
        };
        let check = gate.check(&bad, "bad").unwrap();
        assert!(check.covered, "{check:?}");
        assert!(!check.blocked());
        // A disposition for a different skill covers nothing.
        let other = gate.check(&bad, "other-skill").unwrap();
        assert!(!other.covered);
        assert!(other.blocked());
    }

    #[test]
    fn missing_binary_is_unavailable_not_a_verdict() {
        let gate = Gate::On {
            bin: PathBuf::from("/nonexistent/skillcompat"),
            dispositions: None,
        };
        let err = gate.check(Path::new("/tmp"), "x").unwrap_err();
        assert!(err.contains("unavailable"), "{err}");
        assert!(Gate::off().check(Path::new("/tmp"), "x").is_err());
    }
}
