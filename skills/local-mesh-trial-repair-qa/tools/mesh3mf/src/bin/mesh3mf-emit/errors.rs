//! Typed failures for mesh3mf-emit. Every refusal is fail-closed
//! and carries a stable machine-readable [`EmitError::code`]: the
//! emitter never emits a package it could not represent faithfully,
//! and never panics on input it was handed.

use mesh3mf_gen::zip::ZipError;
use std::fmt;
use std::path::PathBuf;

/// Why an STL source could not be read. The first four codes match
/// the estate checker's typed reasons (`meshcheck.py parse_stl`) —
/// its reader is the reference for what must parse; the last two
/// are emitter-only (the checker accepts the input, but its values
/// cannot be represented faithfully in a 3MF document).
#[derive(Debug)]
pub(crate) enum StlReason {
    /// Binary size disagrees with the header triangle count.
    TruncatedOrCorruptBinaryStl,
    /// Not decodable as ASCII STL, or no facet/vertex content.
    NotStl,
    /// An `endfacet` closed with no normal or not exactly 3 vertices.
    AsciiStlMalformedFacet,
    /// ASCII parse produced zero facets.
    AsciiStlNoFacets,
    /// A numeric field does not parse as a float.
    AsciiStlBadNumber,
    /// A vertex coordinate is NaN or infinite.
    NonFiniteCoordinate,
}

impl StlReason {
    pub(crate) fn code(&self) -> &'static str {
        match self {
            Self::TruncatedOrCorruptBinaryStl => "truncated_or_corrupt_binary_stl",
            Self::NotStl => "not_stl",
            Self::AsciiStlMalformedFacet => "ascii_stl_malformed_facet",
            Self::AsciiStlNoFacets => "ascii_stl_no_facets",
            Self::AsciiStlBadNumber => "ascii_stl_bad_number",
            Self::NonFiniteCoordinate => "non_finite_coordinate",
        }
    }
}

impl fmt::Display for StlReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.code())
    }
}

/// Everything mesh3mf-emit can refuse with.
#[derive(Debug)]
pub(crate) enum EmitError {
    /// Wrong command line.
    Usage,
    /// Filesystem failure reading or writing a named path.
    Io {
        /// The path being read or written.
        path: PathBuf,
        /// The underlying I/O error.
        source: std::io::Error,
    },
    /// The manifest is not well-formed JSON.
    JsonSyntax {
        /// Byte offset of the failure.
        offset: usize,
        /// What was expected or found.
        message: String,
    },
    /// The manifest JSON repeats a key inside one object.
    JsonDuplicateKey {
        /// The repeated key.
        key: String,
    },
    /// A manifest field is missing, wrongly typed, or unknown.
    Schema {
        /// Dotted field path, e.g. `objects[2].components`.
        field: String,
        /// What is wrong with it.
        message: String,
    },
    /// Two meshes or two objects share a name.
    DuplicateName {
        /// `mesh` or `object`.
        kind: &'static str,
        /// The repeated name.
        name: String,
    },
    /// An object names a mesh the manifest does not declare.
    UnknownMesh {
        /// The object holding the reference.
        object: String,
        /// The undeclared mesh name.
        mesh: String,
    },
    /// A component or build item names an undeclared object.
    UnknownObject {
        /// The referring object name, or `<build>`.
        from: String,
        /// The undeclared object name.
        object: String,
    },
    /// The component graph contains a cycle.
    CyclicComponents {
        /// One object on the cycle.
        object: String,
    },
    /// Component nesting exceeds the estate checker's depth cap.
    NestingTooDeep {
        /// A build-referenced object whose subtree is too deep.
        object: String,
        /// Its depth in component edges (mesh objects are 0).
        depth: usize,
    },
    /// A components-object with an empty component list.
    EmptyComponents {
        /// The object holding the empty list.
        object: String,
    },
    /// The manifest's build list is empty.
    EmptyBuild,
    /// A transform array does not hold exactly 12 numbers.
    BadTransform {
        /// Where the transform sits, e.g. `build[0]` or
        /// `objects[1].components[0]`.
        context: String,
        /// How many numbers it held.
        got: usize,
    },
    /// A source STL could not be read.
    Stl {
        /// The mesh name from the manifest.
        mesh: String,
        /// The file as named in the manifest.
        file: String,
        /// The typed parse failure.
        reason: StlReason,
    },
    /// A source STL parsed to zero triangles.
    EmptyMesh {
        /// The mesh name from the manifest.
        mesh: String,
    },
    /// A triangle budget (per-mesh or flattened assembly) exceeds
    /// the estate checker's limit.
    OverTriangleLimit {
        /// What was counted.
        context: String,
        /// Triangles counted.
        count: u64,
        /// The limit exceeded.
        limit: u64,
    },
    /// ZIP serialization failed.
    Zip(ZipError),
}

impl EmitError {
    /// Stable machine-readable token for the refusal class.
    pub(crate) fn code(&self) -> &'static str {
        match self {
            Self::Usage => "usage",
            Self::Io { .. } => "io_error",
            Self::JsonSyntax { .. } => "json_syntax",
            Self::JsonDuplicateKey { .. } => "json_duplicate_key",
            Self::Schema { .. } => "manifest_schema",
            Self::DuplicateName { .. } => "duplicate_name",
            Self::UnknownMesh { .. } => "dangling_mesh_reference",
            Self::UnknownObject { .. } => "dangling_object_reference",
            Self::CyclicComponents { .. } => "cyclic_component_graph",
            Self::NestingTooDeep { .. } => "component_nesting_too_deep",
            Self::EmptyComponents { .. } => "empty_components",
            Self::EmptyBuild => "empty_build",
            Self::BadTransform { .. } => "bad_transform",
            Self::Stl { reason, .. } => reason.code(),
            Self::EmptyMesh { .. } => "empty_mesh",
            Self::OverTriangleLimit { .. } => "over_triangle_limit",
            Self::Zip(_) => "zip_error",
        }
    }
}

impl fmt::Display for EmitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage => write!(f, "usage: mesh3mf-emit MANIFEST.json OUT.3mf"),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::JsonSyntax { offset, message } => {
                write!(f, "manifest JSON at byte {offset}: {message}")
            }
            Self::JsonDuplicateKey { key } => {
                write!(f, "manifest JSON repeats key \"{key}\" in one object")
            }
            Self::Schema { field, message } => write!(f, "manifest {field}: {message}"),
            Self::DuplicateName { kind, name } => {
                write!(f, "duplicate {kind} name \"{name}\"")
            }
            Self::UnknownMesh { object, mesh } => {
                write!(f, "object \"{object}\" names undeclared mesh \"{mesh}\"")
            }
            Self::UnknownObject { from, object } => {
                write!(f, "\"{from}\" names undeclared object \"{object}\"")
            }
            Self::CyclicComponents { object } => {
                write!(f, "component graph cycles through \"{object}\"")
            }
            Self::NestingTooDeep { object, depth } => {
                write!(
                    f,
                    "object \"{object}\" nests {depth} component levels deep, \
                     beyond the checker depth cap"
                )
            }
            Self::EmptyComponents { object } => {
                write!(f, "object \"{object}\" has an empty components list")
            }
            Self::EmptyBuild => write!(f, "manifest build list is empty"),
            Self::BadTransform { context, got } => {
                write!(
                    f,
                    "{context}: transform holds {got} numbers, exactly 12 required"
                )
            }
            Self::Stl { mesh, file, reason } => {
                write!(f, "mesh \"{mesh}\" ({file}): {reason}")
            }
            Self::EmptyMesh { mesh } => {
                write!(f, "mesh \"{mesh}\" parsed to zero triangles")
            }
            Self::OverTriangleLimit {
                context,
                count,
                limit,
            } => {
                write!(f, "{context}: {count} triangles exceeds the {limit} limit")
            }
            Self::Zip(err) => write!(f, "zip error: {err}"),
        }
    }
}

impl std::error::Error for EmitError {}

impl From<ZipError> for EmitError {
    fn from(err: ZipError) -> Self {
        Self::Zip(err)
    }
}
