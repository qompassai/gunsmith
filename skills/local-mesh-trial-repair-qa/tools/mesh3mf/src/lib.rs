//! Shared core of the mesh3mf tools (skill
//! local-mesh-trial-repair-qa): the deterministic ZIP writer, the
//! CRC-32 it carries, the 3MF package layout, and the XML text
//! formatting both binaries emit through.
//!
//! Two binaries build on this core: `mesh3mf-gen` (the component
//! fixture generator; its modules live beside `src/main.rs`) and
//! `mesh3mf-emit` (the assembly emitter; `src/bin/mesh3mf-emit/`).
//! Zero dependencies, std only — the determinism contract (same
//! input bytes, same output bytes, on any machine) is kept by hand:
//! STORE ZIP entries, own CRC-32, fixed 1980-01-01 DOS timestamps,
//! shortest-round-trip number formatting.

pub mod crc32;
pub mod package;
pub mod xmlfmt;
pub mod zip;
