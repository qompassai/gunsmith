#![forbid(unsafe_code)]
//! catb — the constructed-adapter toolbench (library root).
//!
//! Closed-form adapters, built the way the census's most reproducible
//! artefacts were built: no gradient steps, no training runs. Capture
//! final hidden states from a locally served model, solve the
//! construction in closed form, bank the artefact with its
//! construction record, and let the rebuild gate re-derive it
//! byte-for-byte before anyone trusts it.

pub mod build;
pub mod gguf;
pub mod json;
pub mod linalg;
pub mod probe;
pub mod server;
pub mod sha256;
pub mod store;

/// One error type for the whole toolbench. Variants are the named
/// failure classes the builders and gates report; messages carry the
/// specifics. Expected failures are values of this type, never panics.
#[derive(Debug)]
pub enum Error {
    Io(String),
    Json(String),
    Gguf(String),
    Server(String),
    BadInput(String),
    BadParam(String),
    BadArtefact(String),
    HashMismatch(String),
    Shape(String),
    IllPosed(String),
    NoEffect(String),
    Overflow,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(m) => write!(f, "io: {m}"),
            Error::Json(m) => write!(f, "json: {m}"),
            Error::Gguf(m) => write!(f, "gguf: {m}"),
            Error::Server(m) => write!(f, "server: {m}"),
            Error::BadInput(m) => write!(f, "bad input: {m}"),
            Error::BadParam(m) => write!(f, "bad parameter: {m}"),
            Error::BadArtefact(m) => write!(f, "bad artefact: {m}"),
            Error::HashMismatch(m) => write!(f, "hash mismatch: {m}"),
            Error::Shape(m) => write!(f, "shape: {m}"),
            Error::IllPosed(m) => write!(f, "ill-posed system: {m}"),
            Error::NoEffect(m) => write!(f, "no effect: {m}"),
            Error::Overflow => write!(f, "arithmetic overflow in a size computation"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e.to_string())
    }
}
