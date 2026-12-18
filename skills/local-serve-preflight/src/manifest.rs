//! The serve-gate/1 preflight manifest and its parser.
//!
//! Line format (contract of record:
//! `sglang-fleet-20261208/VERDICT-FORMAT.md` §3): `#` comments and
//! blank lines are ignored, one statement per line:
//!
//! ```text
//! serve-gate/1
//! engine llama
//! binary path /abs/path/to/server-binary
//! binary sha256 <64-hex>
//! device name NVIDIA RTX A6000
//! device uuid GPU-<uuid>
//! residency-floor-mib 7651
//! throughput-floor-tok-per-s 10
//! verdict file /abs/path/to/verdict-llama.json
//! ```
//!
//! Every statement is required exactly once (the contract lists no
//! defaults and no optional lines); statements may appear in any
//! order after the header. `binary path` and `verdict file` values
//! are the rest of the line, so paths containing spaces survive;
//! both must be absolute, as the contract's examples are. `device
//! name` is likewise the rest of its line.
//!
//! The throughput floor is kept as an exact rational parsed from
//! its decimal source text, so a probe measurement sitting exactly
//! on the floor is decided exactly, never by floating-point
//! rounding (the pool-gate Floor idiom).
//!
//! All parse failures are typed `LoadError`s carrying the line
//! number; nothing in this module panics on external data.

use std::fmt;
use std::path::PathBuf;

/// Manifest file size bound.
pub const MANIFEST_BYTES_MAX: u64 = 4 * 1024 * 1024;
/// Single-line length bound.
pub const LINE_BYTES_MAX: usize = 4096;
/// Throughput-floor magnitude bound (tok/s); far above any real
/// probe, small enough that exact cross-multiplication cannot
/// overflow (see `verdict::Decimal` bounds).
pub const THROUGHPUT_FLOOR_MAX: u64 = 1_000_000_000;

/// A throughput floor as an exact rational, parsed from its
/// decimal source text (value = num / den).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThroughputFloor {
    /// Numerator.
    pub num: u128,
    /// Denominator (a power of ten).
    pub den: u128,
    /// The decimal text the value was parsed from (for reporting).
    pub source: String,
}

impl ThroughputFloor {
    /// Parse a positive decimal floor: digits with an optional
    /// fractional part of at most 6 digits, whole part at most
    /// `THROUGHPUT_FLOOR_MAX`.
    pub fn parse(text: &str) -> Result<ThroughputFloor, String> {
        let (whole, frac) = match text.split_once('.') {
            Some((w, f)) => (w, f),
            None => (text, ""),
        };
        if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("throughput floor `{text}` is not a decimal number"));
        }
        if frac.len() > 6 || !frac.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!(
                "throughput floor `{text}` must have at most 6 fractional digits"
            ));
        }
        let whole_val: u64 = whole
            .parse()
            .map_err(|_| format!("throughput floor `{text}` is out of range"))?;
        if whole_val > THROUGHPUT_FLOOR_MAX {
            return Err(format!(
                "throughput floor `{text}` exceeds the {THROUGHPUT_FLOOR_MAX} tok/s bound"
            ));
        }
        let mut den: u128 = 1;
        let mut frac_val: u128 = 0;
        for digit in frac.bytes() {
            den *= 10;
            frac_val = frac_val * 10 + u128::from(digit - b'0');
        }
        let num = u128::from(whole_val) * den + frac_val;
        if num == 0 {
            return Err(format!("throughput floor `{text}` must be greater than 0"));
        }
        Ok(ThroughputFloor {
            num,
            den,
            source: text.to_string(),
        })
    }
}

/// A parsed serve-gate/1 manifest: the declared incumbent identity
/// and the floors the verdict artefact is adjudicated against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// Engine arm name (`engine`).
    pub engine: String,
    /// Absolute path of the declared server binary.
    pub binary_path: PathBuf,
    /// Declared SHA-256 of the server binary, lowercase hex.
    pub binary_sha256: String,
    /// Declared device name (`device name`, rest of line).
    pub device_name: String,
    /// Declared device UUID (`device uuid`).
    pub device_uuid: String,
    /// Residency floor in MiB.
    pub residency_floor_mib: u64,
    /// Throughput floor in tok/s (exact rational).
    pub throughput_floor: ThroughputFloor,
    /// Absolute path of the verdict artefact to adjudicate.
    pub verdict_path: PathBuf,
}

/// A manifest load failure: a named refusal, never a panic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    /// 1-based line number, or 0 for a file-level failure.
    pub line: usize,
    /// What is wrong, in one line.
    pub message: String,
}

impl LoadError {
    fn at(line: usize, message: impl Into<String>) -> LoadError {
        LoadError {
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line > 0 {
            write!(f, "manifest error at line {}: {}", self.line, self.message)
        } else {
            write!(f, "manifest error: {}", self.message)
        }
    }
}

impl std::error::Error for LoadError {}

/// Parse manifest text. `text` is the whole file, already read and
/// size-bounded by the caller.
pub fn parse(text: &str) -> Result<Manifest, LoadError> {
    let mut engine: Option<String> = None;
    let mut binary_path: Option<PathBuf> = None;
    let mut binary_sha256: Option<String> = None;
    let mut device_name: Option<String> = None;
    let mut device_uuid: Option<String> = None;
    let mut residency_floor_mib: Option<u64> = None;
    let mut throughput_floor: Option<ThroughputFloor> = None;
    let mut verdict_path: Option<PathBuf> = None;
    let mut saw_header = false;

    for (index, raw_line) in text.lines().enumerate() {
        let line_no = index + 1;
        if raw_line.len() > LINE_BYTES_MAX {
            return Err(LoadError::at(
                line_no,
                format!("line exceeds {LINE_BYTES_MAX} bytes"),
            ));
        }
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if !saw_header {
            if line != "serve-gate/1" {
                return Err(LoadError::at(
                    line_no,
                    "first directive must be `serve-gate/1`",
                ));
            }
            saw_header = true;
            continue;
        }

        let (directive, rest) = split_token(line);
        match directive {
            "engine" => {
                let value = single_arg(rest, line_no, directive)?;
                set_once(&mut engine, value.to_string(), line_no, directive)?;
            }
            "binary" => {
                let (sub, sub_rest) = split_token(rest);
                match sub {
                    "path" => {
                        let value = rest_of_line(sub_rest, line_no, "binary path")?;
                        let path = PathBuf::from(value);
                        if !path.is_absolute() {
                            return Err(LoadError::at(
                                line_no,
                                format!("`binary path` must be absolute, not `{value}`"),
                            ));
                        }
                        set_once(&mut binary_path, path, line_no, "binary path")?;
                    }
                    "sha256" => {
                        let value = single_arg(sub_rest, line_no, "binary sha256")?;
                        set_once(
                            &mut binary_sha256,
                            parse_sha256(value, line_no)?,
                            line_no,
                            "binary sha256",
                        )?;
                    }
                    other => {
                        return Err(LoadError::at(
                            line_no,
                            format!("`binary` must be `path` or `sha256`, not `{other}`"),
                        ));
                    }
                }
            }
            "device" => {
                let (sub, sub_rest) = split_token(rest);
                match sub {
                    "name" => {
                        let value = rest_of_line(sub_rest, line_no, "device name")?;
                        set_once(&mut device_name, value.to_string(), line_no, "device name")?;
                    }
                    "uuid" => {
                        let value = single_arg(sub_rest, line_no, "device uuid")?;
                        set_once(&mut device_uuid, value.to_string(), line_no, "device uuid")?;
                    }
                    other => {
                        return Err(LoadError::at(
                            line_no,
                            format!("`device` must be `name` or `uuid`, not `{other}`"),
                        ));
                    }
                }
            }
            "residency-floor-mib" => {
                let value = single_arg(rest, line_no, directive)?;
                let floor = value.parse::<u64>().map_err(|_| {
                    LoadError::at(
                        line_no,
                        format!(
                            "`residency-floor-mib` value `{value}` is not a non-negative integer"
                        ),
                    )
                })?;
                set_once(&mut residency_floor_mib, floor, line_no, directive)?;
            }
            "throughput-floor-tok-per-s" => {
                let value = single_arg(rest, line_no, directive)?;
                let floor = ThroughputFloor::parse(value).map_err(|e| LoadError::at(line_no, e))?;
                set_once(&mut throughput_floor, floor, line_no, directive)?;
            }
            "verdict" => {
                let (sub, sub_rest) = split_token(rest);
                if sub != "file" {
                    return Err(LoadError::at(
                        line_no,
                        format!("`verdict` must be `file`, not `{sub}`"),
                    ));
                }
                let value = rest_of_line(sub_rest, line_no, "verdict file")?;
                let path = PathBuf::from(value);
                if !path.is_absolute() {
                    return Err(LoadError::at(
                        line_no,
                        format!("`verdict file` must be absolute, not `{value}`"),
                    ));
                }
                set_once(&mut verdict_path, path, line_no, "verdict file")?;
            }
            other => {
                return Err(LoadError::at(
                    line_no,
                    format!("unknown directive `{other}`"),
                ));
            }
        }
    }

    if !saw_header {
        return Err(LoadError::at(0, "empty manifest: no `serve-gate/1` header"));
    }
    Ok(Manifest {
        engine: required(engine, "engine")?,
        binary_path: required(binary_path, "binary path")?,
        binary_sha256: required(binary_sha256, "binary sha256")?,
        device_name: required(device_name, "device name")?,
        device_uuid: required(device_uuid, "device uuid")?,
        residency_floor_mib: required(residency_floor_mib, "residency-floor-mib")?,
        throughput_floor: required(throughput_floor, "throughput-floor-tok-per-s")?,
        verdict_path: required(verdict_path, "verdict file")?,
    })
}

/// Split a line into its first whitespace-delimited token and the
/// trimmed remainder.
fn split_token(line: &str) -> (&str, &str) {
    match line.find(char::is_whitespace) {
        Some(index) => (&line[..index], line[index..].trim_start()),
        None => (line, ""),
    }
}

/// The single argument of a directive: exactly one token.
fn single_arg<'a>(rest: &'a str, line_no: usize, directive: &str) -> Result<&'a str, LoadError> {
    let (value, tail) = split_token(rest);
    if value.is_empty() {
        return Err(LoadError::at(
            line_no,
            format!("`{directive}` needs one argument"),
        ));
    }
    if !tail.is_empty() {
        return Err(LoadError::at(
            line_no,
            format!("`{directive}` takes exactly one argument"),
        ));
    }
    Ok(value)
}

/// The rest-of-line value of a directive: non-empty after trimming.
fn rest_of_line<'a>(rest: &'a str, line_no: usize, directive: &str) -> Result<&'a str, LoadError> {
    let value = rest.trim();
    if value.is_empty() {
        return Err(LoadError::at(
            line_no,
            format!("`{directive}` needs a value"),
        ));
    }
    Ok(value)
}

fn set_once<T>(
    slot: &mut Option<T>,
    value: T,
    line_no: usize,
    directive: &str,
) -> Result<(), LoadError> {
    if slot.is_some() {
        return Err(LoadError::at(line_no, format!("duplicate `{directive}`")));
    }
    *slot = Some(value);
    Ok(())
}

fn required<T>(slot: Option<T>, directive: &str) -> Result<T, LoadError> {
    slot.ok_or_else(|| LoadError::at(0, format!("manifest is missing `{directive}`")))
}

fn parse_sha256(value: &str, line_no: usize) -> Result<String, LoadError> {
    let valid = value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit());
    if !valid {
        return Err(LoadError::at(
            line_no,
            "`binary sha256` must be 64 hex characters (a SHA-256)",
        ));
    }
    Ok(value.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn throughput_floor_is_exact() {
        let floor = ThroughputFloor::parse("12.5").expect("floor");
        assert_eq!(floor.num, 125);
        assert_eq!(floor.den, 10);
        let floor = ThroughputFloor::parse("10").expect("floor");
        assert_eq!(floor.num, 10);
        assert_eq!(floor.den, 1);
    }

    #[test]
    fn throughput_floor_rejects_zero_and_junk() {
        assert!(ThroughputFloor::parse("0").is_err());
        assert!(ThroughputFloor::parse("0.0").is_err());
        assert!(ThroughputFloor::parse("1.0000001").is_err());
        assert!(ThroughputFloor::parse("fast").is_err());
    }
}
