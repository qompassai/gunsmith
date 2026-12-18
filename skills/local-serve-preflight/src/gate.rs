//! The serve-gate adjudication (contract §3).
//!
//! `serve_gate` PASSes only when every one of these checks passes:
//!
//! - **binary-sha** — the binary file exists and hashes to the
//!   manifest's declared sha256;
//! - **verdict-format** — the verdict file exists and parses as
//!   `serve-verdict/1`;
//! - **verdict-valid** — the artefact's `verdict` is `VALID`;
//! - **verdict-binary-sha** — the artefact's binary sha256 equals
//!   the manifest's;
//! - **resident-device** — the artefact's `device.resident_uuid`
//!   equals the manifest's device uuid;
//! - **residency** — the artefact's `residency.resident_mib` is at
//!   or above the manifest floor;
//! - **throughput** — the artefact's `probe.measured_tok_per_s` is
//!   at or above the manifest floor;
//! - **log-scan** — the artefact's `log_scan.pass` is true.
//!
//! A missing verdict file is a FAIL (`no verdict artefact =
//! INVALID`, per the contract's rule of record), never a load
//! error; likewise an unparseable verdict artefact or an
//! unreadable binary is a failed check, not a refusal — the
//! manifest is the only input whose failure to load is a load
//! error (exit 2, handled in `main`). Every verdict-dependent
//! check is reported FAIL with `not evaluable` when the artefact
//! is absent or unparseable, so the record always names all
//! eight checks. Residency compares integers exactly; throughput
//! compares exact rationals (see `verdict::Decimal`).

use std::fs;
use std::io::Read;
use std::path::Path;

use crate::manifest::Manifest;
use crate::sha256;
use crate::verdict::{self, VERDICT_BYTES_MAX, VerdictFile};

/// Server-binary size bound for hashing.
pub const BINARY_BYTES_MAX: u64 = 1024 * 1024 * 1024;
/// Chunk size for streaming the binary through the hasher.
const HASH_CHUNK_BYTES: usize = 64 * 1024;

/// One named check: its outcome and the measured numbers behind it.
#[derive(Debug)]
pub struct Check {
    /// Check name (stable, machine-greppable).
    pub name: &'static str,
    /// Outcome.
    pub pass: bool,
    /// One line of measured detail.
    pub detail: String,
}

/// The full gate verdict: every check, in contract order.
#[derive(Debug)]
pub struct Verdict {
    /// The eight checks.
    pub checks: Vec<Check>,
}

impl Verdict {
    /// Overall pass: every check passed.
    #[must_use]
    pub fn passed(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

/// How the verdict artefact loaded; every non-`Present` outcome is
/// a failed check, never a load error.
enum VerdictLoad {
    Present(Box<VerdictFile>),
    Missing,
    Invalid(String),
}

/// Adjudicate the manifest: hash the binary and evaluate the
/// verdict artefact it names. All failures are checks; this
/// function does not refuse.
#[must_use]
pub fn evaluate(manifest: &Manifest) -> Verdict {
    let mut checks = Vec::with_capacity(8);
    checks.push(check_binary_sha(manifest));
    let loaded = load_verdict(manifest);
    checks.push(check_verdict_format(manifest, &loaded));
    let artefact: Option<&VerdictFile> = match &loaded {
        VerdictLoad::Present(parsed) => Some(parsed.as_ref()),
        _ => None,
    };
    let absent_reason = match &loaded {
        VerdictLoad::Missing => "no verdict artefact",
        VerdictLoad::Invalid(_) => "verdict artefact did not parse",
        VerdictLoad::Present(_) => "",
    };
    checks.push(check_verdict_valid(artefact, absent_reason));
    checks.push(check_verdict_binary_sha(manifest, artefact, absent_reason));
    checks.push(check_resident_device(manifest, artefact, absent_reason));
    checks.push(check_residency(manifest, artefact, absent_reason));
    checks.push(check_throughput(manifest, artefact, absent_reason));
    checks.push(check_log_scan(artefact, absent_reason));
    Verdict { checks }
}

fn check(name: &'static str, pass: bool, detail: String) -> Check {
    Check { name, pass, detail }
}

fn check_binary_sha(manifest: &Manifest) -> Check {
    match hash_binary(&manifest.binary_path) {
        Ok(measured) => {
            if measured == manifest.binary_sha256 {
                check(
                    "binary-sha",
                    true,
                    format!(
                        "binary {} sha256 {measured} matches manifest",
                        manifest.binary_path.display()
                    ),
                )
            } else {
                check(
                    "binary-sha",
                    false,
                    format!(
                        "binary {} sha256 {measured} != manifest {}",
                        manifest.binary_path.display(),
                        manifest.binary_sha256
                    ),
                )
            }
        }
        Err(detail) => check("binary-sha", false, detail),
    }
}

/// Stream the binary through SHA-256 in fixed-size chunks. Any
/// failure is a check detail, not an error: a binary that cannot
/// be read cannot match its declared hash.
fn hash_binary(path: &Path) -> Result<String, String> {
    let metadata =
        fs::metadata(path).map_err(|e| format!("binary {} cannot be read: {e}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("binary {} is not a regular file", path.display()));
    }
    if metadata.len() > BINARY_BYTES_MAX {
        return Err(format!(
            "binary {} exceeds the {BINARY_BYTES_MAX}-byte hashing bound",
            path.display()
        ));
    }
    let mut file = fs::File::open(path).map_err(|e| format!("binary {}: {e}", path.display()))?;
    let mut hasher = sha256::Sha256::new();
    let mut buffer = [0u8; HASH_CHUNK_BYTES];
    let mut total: u64 = 0;
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|e| format!("binary {}: {e}", path.display()))?;
        if read == 0 {
            break;
        }
        total += read as u64;
        if total > BINARY_BYTES_MAX {
            return Err(format!(
                "binary {} exceeds the {BINARY_BYTES_MAX}-byte hashing bound",
                path.display()
            ));
        }
        hasher.update(&buffer[..read]);
    }
    Ok(sha256::hex(&hasher.finalize()))
}

fn load_verdict(manifest: &Manifest) -> VerdictLoad {
    let path = &manifest.verdict_path;
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return VerdictLoad::Missing,
        Err(e) => return VerdictLoad::Invalid(format!("cannot read verdict file: {e}")),
    };
    if bytes.len() as u64 > VERDICT_BYTES_MAX {
        return VerdictLoad::Invalid(format!(
            "verdict file exceeds {VERDICT_BYTES_MAX} bytes ({} bytes)",
            bytes.len()
        ));
    }
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => return VerdictLoad::Invalid("verdict file is not valid UTF-8".to_string()),
    };
    match verdict::parse_verdict(&text) {
        Ok(parsed) => VerdictLoad::Present(Box::new(parsed)),
        Err(e) => VerdictLoad::Invalid(e.message),
    }
}

fn check_verdict_format(manifest: &Manifest, loaded: &VerdictLoad) -> Check {
    let path = manifest.verdict_path.display();
    match loaded {
        VerdictLoad::Present(_) => check(
            "verdict-format",
            true,
            format!("verdict file {path} parses as serve-verdict/1"),
        ),
        VerdictLoad::Missing => check(
            "verdict-format",
            false,
            format!("no verdict artefact = INVALID: verdict file {path} not found"),
        ),
        VerdictLoad::Invalid(message) => check(
            "verdict-format",
            false,
            format!("verdict file {path} does not parse as serve-verdict/1: {message}"),
        ),
    }
}

fn not_evaluable(name: &'static str, reason: &str) -> Check {
    check(name, false, format!("not evaluable: {reason}"))
}

fn check_verdict_valid(artefact: Option<&VerdictFile>, absent_reason: &str) -> Check {
    let Some(artefact) = artefact else {
        return not_evaluable("verdict-valid", absent_reason);
    };
    if artefact.verdict == "VALID" {
        check(
            "verdict-valid",
            true,
            format!(
                "verdict is VALID (classification {}, run {})",
                artefact.classification, artefact.run_id
            ),
        )
    } else {
        check(
            "verdict-valid",
            false,
            format!(
                "verdict is INVALID (classification {}: {})",
                artefact.classification, artefact.reason
            ),
        )
    }
}

fn check_verdict_binary_sha(
    manifest: &Manifest,
    artefact: Option<&VerdictFile>,
    absent_reason: &str,
) -> Check {
    let Some(artefact) = artefact else {
        return not_evaluable("verdict-binary-sha", absent_reason);
    };
    if artefact.binary_sha256 == manifest.binary_sha256 {
        check(
            "verdict-binary-sha",
            true,
            format!(
                "verdict binary sha256 {} matches manifest",
                artefact.binary_sha256
            ),
        )
    } else {
        check(
            "verdict-binary-sha",
            false,
            format!(
                "verdict binary sha256 {} != manifest {}",
                artefact.binary_sha256, manifest.binary_sha256
            ),
        )
    }
}

fn check_resident_device(
    manifest: &Manifest,
    artefact: Option<&VerdictFile>,
    absent_reason: &str,
) -> Check {
    let Some(artefact) = artefact else {
        return not_evaluable("resident-device", absent_reason);
    };
    match &artefact.resident_uuid {
        Some(uuid) if *uuid == manifest.device_uuid => check(
            "resident-device",
            true,
            format!("resident_uuid {uuid} matches manifest device uuid"),
        ),
        Some(uuid) => check(
            "resident-device",
            false,
            format!(
                "resident_uuid {uuid} != manifest device uuid {}",
                manifest.device_uuid
            ),
        ),
        None => check(
            "resident-device",
            false,
            format!(
                "resident_uuid is null, manifest device uuid is {}",
                manifest.device_uuid
            ),
        ),
    }
}

fn check_residency(
    manifest: &Manifest,
    artefact: Option<&VerdictFile>,
    absent_reason: &str,
) -> Check {
    let Some(artefact) = artefact else {
        return not_evaluable("residency", absent_reason);
    };
    let floor = manifest.residency_floor_mib;
    match artefact.resident_mib {
        Some(resident) if resident >= floor => check(
            "residency",
            true,
            format!("resident {resident} MiB at or above floor {floor} MiB"),
        ),
        Some(resident) => check(
            "residency",
            false,
            format!("resident {resident} MiB below floor {floor} MiB"),
        ),
        None => check(
            "residency",
            false,
            format!("resident_mib is null (no residency measured), floor {floor} MiB"),
        ),
    }
}

fn check_throughput(
    manifest: &Manifest,
    artefact: Option<&VerdictFile>,
    absent_reason: &str,
) -> Check {
    let Some(artefact) = artefact else {
        return not_evaluable("throughput", absent_reason);
    };
    let floor = &manifest.throughput_floor;
    match &artefact.probe_measured {
        Some(measured) if measured.at_or_above(floor.num, floor.den) => check(
            "throughput",
            true,
            format!(
                "measured {} tok/s at or above floor {} tok/s",
                measured.source, floor.source
            ),
        ),
        Some(measured) => check(
            "throughput",
            false,
            format!(
                "measured {} tok/s below floor {} tok/s",
                measured.source, floor.source
            ),
        ),
        None => check(
            "throughput",
            false,
            format!(
                "measured_tok_per_s is null (no probe measured), floor {} tok/s",
                floor.source
            ),
        ),
    }
}

fn check_log_scan(artefact: Option<&VerdictFile>, absent_reason: &str) -> Check {
    let Some(artefact) = artefact else {
        return not_evaluable("log-scan", absent_reason);
    };
    if artefact.log_scan_pass {
        check(
            "log-scan",
            true,
            format!(
                "log_scan.pass is true (pattern-set {}, {} matched, {} fallback hits)",
                artefact.log_pattern_set,
                artefact.log_matched.len(),
                artefact.log_fallback_hits.len()
            ),
        )
    } else {
        check(
            "log-scan",
            false,
            format!(
                "log_scan.pass is false (pattern-set {}, matched [{}], fallback hits [{}])",
                artefact.log_pattern_set,
                artefact.log_matched.join(", "),
                artefact.log_fallback_hits.join(", ")
            ),
        )
    }
}
