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
//!
//! Advisory assess (SkillSlicer step 3B): when an assess model
//! is configured (env `GUNSMITH_SKILLSCAN_ASSESS_MODEL` >
//! gunsmith.toml key `skillscan_assess_model` > none; rose URL
//! env `GUNSMITH_SKILLSCAN_ROSE_URL` > key
//! `skillscan_assess_rose_url` > the checker's own default),
//! enrol/verify callers may run the checker's advisory `assess`
//! verb and stamp the summary on the skill's record. The stage
//! is capability-probed: a checker binary without an `assess`
//! verb (the deployed `~/.local/bin/skillscan` today) answers
//! with an error, the stamp is skipped, and behaviour is
//! exactly as before this wiring existed. The advisory level
//! NEVER changes an enrol, verify, or serve outcome — the
//! deterministic gate keeps sole refusal authority; a high or
//! critical level only appends one kind-tagged line to the
//! Owner hold queue (`skillscan-holds.jsonl`). No assess run
//! happens in any serve path.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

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

    /// Gunsmith's data dir, resolved the way
    /// [`crate::Config::from_env_with`] resolves it: the home
    /// of the record store, the retained advisory artefacts,
    /// and the Owner hold queue.
    pub fn data_dir() -> PathBuf {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        default_data_dir(&home)
    }

    /// The advisory assess settings, resolved env >
    /// gunsmith.toml > none, mirroring the skillscan settings
    /// pattern above. `None` (no model configured) leaves the
    /// advisory wiring inactive.
    pub fn assess_config() -> Option<AssessConfig> {
        let file = crate::fileconfig::load(None).unwrap_or_default();
        let model = std::env::var("GUNSMITH_SKILLSCAN_ASSESS_MODEL")
            .ok()
            .filter(|v| !v.is_empty())
            .or(file.skillscan_assess_model)
            .filter(|v| !v.is_empty())?;
        let rose_url = std::env::var("GUNSMITH_SKILLSCAN_ROSE_URL")
            .ok()
            .filter(|v| !v.is_empty())
            .or(file.skillscan_assess_rose_url)
            .filter(|v| !v.is_empty());
        Some(AssessConfig { model, rose_url })
    }

    /// Run the checker's advisory `assess` verb over one skill
    /// directory. `Err(detail)` is the not-performed case
    /// (binary without `assess`, spawn failure, non-zero exit,
    /// unparseable or malformed artefact) — never a level.
    /// The artefact is validated against the step-3A shape:
    /// `advisory: true`, a string `model`, a counted
    /// `dropped_nonverbatim`, and an aggregate
    /// `assessment.level` in the named vocabulary. A partial
    /// or malformed artefact is an error, not a stamp.
    pub fn assess(&self, dir: &Path, cfg: &AssessConfig) -> Result<Assessment, String> {
        let (bin, intel) = match self {
            Gate::On { bin, intel } => (bin, intel),
            Gate::Off => return Err("gate off".to_string()),
        };
        let mut cmd = Command::new(bin);
        if let Some(intel) = intel {
            cmd.arg("--intel").arg(intel);
        }
        cmd.arg("assess").arg(dir).arg("--model").arg(&cfg.model);
        if let Some(url) = &cfg.rose_url {
            cmd.arg("--rose-url").arg(url);
        }
        let out = cmd
            .output()
            .map_err(|e| format!("skillscan assess unavailable ({}): {e}", bin.display()))?;
        if !out.status.success() {
            return Err(format!(
                "skillscan assess failed ({}): exit {:?}: {}",
                bin.display(),
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        let artefact: Value = serde_json::from_slice(&out.stdout).map_err(|e| {
            format!(
                "skillscan assess unparseable artefact ({}): {e}",
                bin.display()
            )
        })?;
        if artefact["advisory"] != Value::Bool(true) {
            return Err(format!(
                "skillscan assess malformed artefact ({}): advisory is not true",
                bin.display()
            ));
        }
        let model = artefact["model"]
            .as_str()
            .ok_or_else(|| {
                format!(
                    "skillscan assess malformed artefact ({}): no model identity",
                    bin.display()
                )
            })?
            .to_string();
        let dropped_nonverbatim = artefact["dropped_nonverbatim"].as_u64().ok_or_else(|| {
            format!(
                "skillscan assess malformed artefact ({}): no dropped_nonverbatim count",
                bin.display()
            )
        })?;
        let level = artefact["assessment"]["level"]
            .as_str()
            .filter(|l| ASSESS_LEVELS.contains(l))
            .ok_or_else(|| {
                format!(
                    "skillscan assess malformed artefact ({}): level outside the vocabulary",
                    bin.display()
                )
            })?
            .to_string();
        let artefact_json = String::from_utf8(out.stdout).map_err(|e| {
            format!(
                "skillscan assess malformed artefact ({}): not UTF-8: {e}",
                bin.display()
            )
        })?;
        Ok(Assessment {
            level,
            model,
            dropped_nonverbatim,
            digest: format!(
                "sha256:{}",
                crate::hash::sha256_hex(artefact_json.as_bytes())
            ),
            artefact_json,
        })
    }

    /// The enrol/verify advisory stamp, all-or-nothing: run
    /// `assess`, retain the full artefact under
    /// `<data_dir>/slice-assessments/`, and return the minimal
    /// stamp for the skill's record. Any failure — no model
    /// configured, a checker without `assess`, a failed or
    /// malformed run, a retention write failure — is logged
    /// and stamps NOTHING (`None`). On level high/critical,
    /// one kind-tagged advisory line is appended to the Owner
    /// hold queue; nothing else happens to the skill, and no
    /// return value from this function can refuse anything.
    pub fn stamp_advisory(
        &self,
        dir: &Path,
        cfg: Option<&AssessConfig>,
        data_dir: &Path,
        skill_id: &str,
    ) -> Option<Value> {
        let cfg = cfg?;
        let assessment = match self.assess(dir, cfg) {
            Ok(a) => a,
            Err(detail) => {
                eprintln!("skillscan assess (advisory; no stamp): {detail}");
                return None;
            }
        };
        let out_dir = data_dir.join("slice-assessments");
        if let Err(e) = std::fs::create_dir_all(&out_dir) {
            eprintln!(
                "skillscan assess (advisory; no stamp): cannot create {}: {e}",
                out_dir.display()
            );
            return None;
        }
        let short = &assessment.digest["sha256:".len()..][..12];
        let file_name = format!("{}-{short}.json", stamp_file_stem(skill_id));
        if let Err(e) = std::fs::write(out_dir.join(&file_name), &assessment.artefact_json) {
            eprintln!("skillscan assess (advisory; no stamp): cannot retain artefact: {e}");
            return None;
        }
        if assessment.level == "high" || assessment.level == "critical" {
            append_advisory_hold(data_dir, skill_id, &assessment);
        }
        Some(json!({
            "level": assessment.level,
            "model": assessment.model,
            "dropped_nonverbatim": assessment.dropped_nonverbatim,
            "digest": assessment.digest,
            "artefact": format!("slice-assessments/{file_name}"),
        }))
    }
}

/// The advisory assess vocabulary (step 3A artefact shape).
pub const ASSESS_LEVELS: [&str; 5] = ["none", "low", "medium", "high", "critical"];

/// Advisory assess settings: the model identity is REQUIRED
/// for the wiring to be active at all; the rose URL falls
/// back to the checker's own default when unset.
#[derive(Debug, Clone)]
pub struct AssessConfig {
    pub model: String,
    pub rose_url: Option<String>,
}

/// One completed advisory assessment: the stamp fields plus
/// the artefact JSON exactly as the checker produced it
/// (stdout bytes; the digest is taken over those bytes).
#[derive(Debug, Clone)]
pub struct Assessment {
    pub level: String,
    pub model: String,
    pub dropped_nonverbatim: u64,
    pub digest: String,
    pub artefact_json: String,
}

/// A filesystem-safe stem for a retained artefact file name:
/// the skill id with every character outside
/// `[A-Za-z0-9._-]` folded to `-`, bounded to 64 chars.
fn stamp_file_stem(skill_id: &str) -> String {
    let mut stem: String = skill_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '-'
            }
        })
        .collect();
    stem.truncate(64);
    if stem.is_empty() {
        stem.push_str("skill");
    }
    stem
}

/// Append ONE advisory line to the Owner hold queue
/// (`<data_dir>/skillscan-holds.jsonl`), kind-tagged so it is
/// distinguishable from a deterministic BLOCK hold at a
/// glance. Surfacing only: nothing reads this file for any
/// serve or enrol decision. Write failures are best-effort,
/// exactly as in `skillserve::record_hold`.
fn append_advisory_hold(data_dir: &Path, skill_id: &str, assessment: &Assessment) {
    let line = json!({
        "kind": "advisory-assessment",
        "at": crate::now_utc(),
        "skill": skill_id,
        "level": assessment.level,
        "digest": assessment.digest,
    });
    let path = data_dir.join("skillscan-holds.jsonl");
    let _ = std::fs::create_dir_all(data_dir);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        use std::io::Write;
        let _ = writeln!(f, "{line}");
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

#[cfg(test)]
mod assess_tests {
    use super::*;

    /// The step-3B stub checker (the lane's shared fixture
    /// shape): `check` answers a canned verdict keyed on
    /// marker files (BLOCKME / WARNME, as in the gate tests
    /// above); `assess` answers a canned step-3A artefact
    /// whose level is keyed on ASSESS-<LEVEL> marker files,
    /// with ASSESS-FAIL (exit 1) and ASSESS-GARBAGE (non-JSON)
    /// failure markers and an ASSESS-DROPPED count marker.
    /// The legacy variant answers `assess` with exit 1, like
    /// a checker binary with no assess verb. All inert text.
    fn stub_script(legacy: bool) -> String {
        let assess_branch = if legacy {
            "echo 'error: unknown verb: assess' >&2; exit 1\n"
        } else {
            "if [ -e \"$target/ASSESS-FAIL\" ]; then echo 'stub assess boom' >&2; exit 1; fi\n\
             if [ -e \"$target/ASSESS-GARBAGE\" ]; then echo 'this is not json'; exit 0; fi\n\
             level=none\n\
             if [ -e \"$target/ASSESS-LOW\" ]; then level=low; fi\n\
             if [ -e \"$target/ASSESS-MEDIUM\" ]; then level=medium; fi\n\
             if [ -e \"$target/ASSESS-HIGH\" ]; then level=high; fi\n\
             if [ -e \"$target/ASSESS-CRITICAL\" ]; then level=critical; fi\n\
             dropped=0\n\
             if [ -e \"$target/ASSESS-DROPPED\" ]; then dropped=3; fi\n\
             printf '{\"target\":\"%s\",\"model\":\"%s\",\"advisory\":true,\"deterministic_reference\":{\"verdict\":\"FINDINGS\",\"score\":50,\"source\":\"check (stub)\"},\"dropped_nonverbatim\":%s,\"extractions\":[],\"assessment\":{\"findings\":[],\"level\":\"%s\"}}' \"$target\" \"$model\" \"$dropped\" \"$level\"\n\
             exit 0\n"
        };
        format!(
            "#!/bin/sh\n\
             verb=\"\"; target=\"\"; model=\"\"; prev=\"\"\n\
             for a in \"$@\"; do\n\
               if [ \"$prev\" = \"--model\" ]; then model=\"$a\"; fi\n\
               if [ -z \"$verb\" ] && {{ [ \"$a\" = \"check\" ] || [ \"$a\" = \"assess\" ]; }}; then verb=\"$a\"; prev=\"$a\"; continue; fi\n\
               if [ -n \"$verb\" ] && [ \"$prev\" = \"$verb\" ] && [ -z \"$target\" ]; then target=\"$a\"; fi\n\
               prev=\"$a\"\n\
             done\n\
             if [ \"$verb\" = \"assess\" ]; then {assess_branch} fi\n\
             if [ -e \"$target/BLOCKME\" ]; then echo '{{\"verdict\":\"BLOCK\",\"score\":999,\"findings\":[]}}'; exit 2; fi\n\
             if [ -e \"$target/WARNME\" ]; then echo '{{\"verdict\":\"FINDINGS\",\"score\":50,\"findings\":[]}}'; exit 1; fi\n\
             echo '{{\"verdict\":\"CLEAN\",\"score\":0,\"findings\":[]}}'; exit 0\n"
        )
    }

    fn stub_gate(tag: &str, legacy: bool) -> (PathBuf, Gate) {
        let dir = std::env::temp_dir().join(format!("gunsmith-s3b-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let script = dir.join("stub-skillscan.sh");
        std::fs::write(&script, stub_script(legacy)).unwrap();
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

    fn skill(base: &Path, name: &str, markers: &[&str]) -> PathBuf {
        let dir = base.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SKILL.md"), "---\nname: x\n---\nbody\n").unwrap();
        for m in markers {
            std::fs::write(dir.join(m), "inert\n").unwrap();
        }
        dir
    }

    fn cfg() -> AssessConfig {
        AssessConfig {
            model: "stub-model".to_string(),
            rose_url: None,
        }
    }

    #[test]
    fn assess_returns_validated_artefact_with_digest() {
        let (base, gate) = stub_gate("assess", false);
        let dir = skill(&base, "crit", &["ASSESS-CRITICAL", "ASSESS-DROPPED"]);
        let a = gate.assess(&dir, &cfg()).unwrap();
        assert_eq!(a.level, "critical");
        assert_eq!(a.model, "stub-model");
        assert_eq!(a.dropped_nonverbatim, 3);
        assert_eq!(
            a.digest,
            format!(
                "sha256:{}",
                crate::hash::sha256_hex(a.artefact_json.as_bytes())
            )
        );
        let parsed: Value = serde_json::from_str(&a.artefact_json).unwrap();
        assert_eq!(parsed["assessment"]["level"], "critical");
    }

    #[test]
    fn assess_legacy_binary_is_an_error_not_a_level() {
        let (base, gate) = stub_gate("legacy", true);
        let dir = skill(&base, "plain", &[]);
        let err = gate.assess(&dir, &cfg()).unwrap_err();
        assert!(err.contains("assess"), "{err}");
        // The capability probe failing stamps nothing.
        let data = base.join("data");
        assert!(
            gate.stamp_advisory(&dir, Some(&cfg()), &data, "plain")
                .is_none()
        );
        assert!(!data.join("skillscan-holds.jsonl").exists());
    }

    #[test]
    fn stamp_critical_retains_artefact_and_appends_one_advisory_hold() {
        let (base, gate) = stub_gate("stamp", false);
        let data = base.join("data");
        let dir = skill(&base, "crit", &["ASSESS-CRITICAL"]);
        let stamp = gate
            .stamp_advisory(&dir, Some(&cfg()), &data, "crit")
            .unwrap();
        assert_eq!(stamp["level"], "critical");
        assert_eq!(stamp["model"], "stub-model");
        assert_eq!(stamp["dropped_nonverbatim"], 0);
        let retained = data.join(stamp["artefact"].as_str().unwrap());
        let artefact: Value =
            serde_json::from_str(&std::fs::read_to_string(&retained).unwrap()).unwrap();
        assert_eq!(artefact["assessment"]["level"], "critical");
        let holds = std::fs::read_to_string(data.join("skillscan-holds.jsonl")).unwrap();
        let lines: Vec<&str> = holds.lines().collect();
        assert_eq!(lines.len(), 1, "{holds}");
        let line: Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(line["kind"], "advisory-assessment");
        assert_eq!(line["skill"], "crit");
        assert_eq!(line["level"], "critical");
        assert_eq!(line["digest"], stamp["digest"]);
        // A none-level stamp adds no hold line.
        let calm = skill(&base, "calm", &[]);
        let stamp = gate
            .stamp_advisory(&calm, Some(&cfg()), &data, "calm")
            .unwrap();
        assert_eq!(stamp["level"], "none");
        let holds = std::fs::read_to_string(data.join("skillscan-holds.jsonl")).unwrap();
        assert_eq!(holds.lines().count(), 1);
    }

    #[test]
    fn failed_or_garbage_assess_stamps_nothing() {
        let (base, gate) = stub_gate("fail", false);
        let data = base.join("data");
        for (name, marker) in [("boom", "ASSESS-FAIL"), ("junk", "ASSESS-GARBAGE")] {
            let dir = skill(&base, name, &[marker]);
            assert!(
                gate.stamp_advisory(&dir, Some(&cfg()), &data, name)
                    .is_none()
            );
        }
        assert!(!data.join("skillscan-holds.jsonl").exists());
        assert!(!data.join("slice-assessments").exists());
    }

    #[test]
    fn no_model_configured_stamps_nothing() {
        let (base, gate) = stub_gate("nomodel", false);
        let data = base.join("data");
        let dir = skill(&base, "crit", &["ASSESS-CRITICAL"]);
        assert!(gate.stamp_advisory(&dir, None, &data, "crit").is_none());
        assert!(!data.exists());
    }
}
