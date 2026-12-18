//! mesh3mf-emit — emit a real, spec-conformant 3MF assembly from
//! estate STL sources and a JSON assembly manifest.
//!
//! Sibling of `mesh3mf-gen` (the component fixture generator) in
//! the mesh3mf crate, commissioned 2026-11-27. Where the generator
//! authors fixed ground-truth fixtures, the emitter takes real
//! material: source meshes in STL (binary or ASCII — the estate
//! checker's reader is the behavioural reference), and a manifest
//! naming objects, component instances (nested included), and
//! build items.
//!
//! Emission rules, all fail-closed:
//! - repeated instances are components referencing one mesh
//!   object — geometry is stored once, never duplicated;
//! - transforms ride on component/item elements per the 3MF core
//!   spec (12 numbers, row-major 4x3, row-vector convention), so
//!   negative-determinant (mirror) instances stay spec-correct:
//!   the shared mesh keeps its authored winding, the transform
//!   carries the mirror;
//! - anything the emitter cannot represent faithfully is refused
//!   with a typed error and no output file: unparseable or
//!   non-finite source geometry, dangling mesh/object references,
//!   a cyclic component graph, nesting beyond the estate
//!   checker's depth cap, or a flattened assembly beyond its
//!   triangle limit.
//!
//! Output is byte-deterministic — same inputs, identical bytes —
//! through the shared package core (STORE ZIP entries, own CRC32,
//! fixed 1980-01-01 DOS timestamps, shortest-round-trip numbers).
//!
//! Usage: mesh3mf-emit MANIFEST.json OUT.3mf

#![forbid(unsafe_code)]

mod assembly;
mod emit;
mod errors;
mod json;
mod manifest;
mod stl;

use errors::EmitError;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn run() -> Result<(), EmitError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        return Err(EmitError::Usage);
    }
    let manifest_path = PathBuf::from(&args[0]);
    let out_path = PathBuf::from(&args[1]);

    let raw = std::fs::read(&manifest_path).map_err(|source| EmitError::Io {
        path: manifest_path.clone(),
        source,
    })?;
    let text = String::from_utf8(raw).map_err(|err| EmitError::JsonSyntax {
        offset: err.utf8_error().valid_up_to(),
        message: "manifest is not valid UTF-8".to_string(),
    })?;
    let parsed = manifest::parse_manifest(&text)?;
    // Mesh paths resolve relative to the manifest's directory.
    let base_dir: &Path = manifest_path.parent().unwrap_or_else(|| Path::new("."));
    let resolved = assembly::resolve(&parsed, base_dir)?;
    let model_xml = emit::render_model(&resolved);
    let bytes = mesh3mf_gen::package::build_package(&model_xml)?;
    std::fs::write(&out_path, &bytes).map_err(|source| EmitError::Io {
        path: out_path.clone(),
        source,
    })?;
    println!(
        "mesh3mf-emit: {} — {} bytes, {} mesh(es), {} object(s), {} build item(s), {} flattened triangles",
        out_path.display(),
        bytes.len(),
        resolved.meshes.len(),
        resolved.objects.len(),
        resolved.build.len(),
        resolved.flattened_triangles,
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("mesh3mf-emit: {}: {err}", err.code());
            ExitCode::from(2)
        }
    }
}
