//! mesh3mf-gen — deterministic generator for the estate 3MF
//! component fixture family.
//!
//! The fixtures are the validation ground truth for the recursive
//! component parser in `scripts/meshcheck.py` (skill
//! local-mesh-trial-repair-qa): until this generator existed, no
//! estate 3MF carried component-object nesting, so that parser path
//! was HELD-UNTESTED. Each fixture's expected census and verdict
//! live in `expectations.json` beside this crate and were derived
//! by hand from the constructions in `fixtures.rs`.
//!
//! Zero dependencies, std only: the ZIP container is hand-rolled
//! (STORE entries, own CRC32, fixed 1980-01-01 DOS timestamps) so
//! the same fixture set always hashes identically. The container,
//! package layout, and XML formatting live in the shared library
//! (`mesh3mf_gen`), which the sibling binary `mesh3mf-emit` also
//! builds on.
//!
//! Usage: mesh3mf-gen OUTDIR

#![forbid(unsafe_code)]

mod fixtures;
mod model;

use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use fixtures::Fixture;
use mesh3mf_gen::package::build_package;
use mesh3mf_gen::zip::ZipError;

/// Failures the generator can report. All are contract violations
/// or I/O errors; none are expected on the fixed fixture table.
#[derive(Debug)]
pub(crate) enum GenError {
    /// Wrong command line.
    Usage,
    /// ZIP serialization failed (entry name or archive size).
    Zip(ZipError),
    /// Filesystem failure while writing a fixture.
    Io(std::io::Error),
}

impl fmt::Display for GenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage => write!(f, "usage: mesh3mf-gen OUTDIR"),
            Self::Zip(err) => write!(f, "zip error: {err}"),
            Self::Io(err) => write!(f, "i/o error: {err}"),
        }
    }
}

impl std::error::Error for GenError {}

impl From<std::io::Error> for GenError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<ZipError> for GenError {
    fn from(err: ZipError) -> Self {
        Self::Zip(err)
    }
}

/// Assemble one fixture's complete .3mf bytes.
fn build_3mf(fixture: &Fixture) -> Result<Vec<u8>, GenError> {
    let model_xml = model::render_model(fixture);
    Ok(build_package(&model_xml)?)
}

fn run() -> Result<(), GenError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 1 {
        return Err(GenError::Usage);
    }
    let outdir = PathBuf::from(&args[0]);
    fs::create_dir_all(&outdir)?;
    for fixture in fixtures::fixture_set() {
        let bytes = build_3mf(&fixture)?;
        let path = outdir.join(fixture.file_name);
        fs::write(&path, &bytes)?;
        println!("{}: {} bytes", fixture.file_name, bytes.len());
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("mesh3mf-gen: {err}");
            ExitCode::from(2)
        }
    }
}
