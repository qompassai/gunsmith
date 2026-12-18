//! The assembly manifest: a strict JSON document naming the
//! source meshes, the objects built from them, and the build
//! items. Strictness is fail-closed throughout — unknown keys are
//! refused (a typo'd key is a silent mis-emission otherwise),
//! every field is type-checked, and transforms must hold exactly
//! 12 finite numbers.
//!
//! Shape (documented with a worked example in the skill):
//!
//! ```json
//! {
//!   "meshes":  [ {"name": "ankle", "file": "meshes/ankle.stl"} ],
//!   "objects": [ {"name": "ankle_obj", "mesh": "ankle"},
//!                {"name": "pair", "components": [
//!                  {"object": "ankle_obj"},
//!                  {"object": "ankle_obj", "transform": [1,0,0, 0,1,0, 0,0,1, 120,0,0]} ]} ],
//!   "build":   [ {"object": "pair"} ]
//! }
//! ```
//!
//! Mesh `file` paths resolve relative to the manifest's directory.
//! A transform is the 3MF 12-number row-major 4x3 (row-vector
//! convention, translation in elements 9..12); absent means
//! identity.

use super::errors::EmitError;
use super::json::{self, Value};

/// A 3MF transform: 12 numbers, row-major 4x3, row-vector
/// convention (p' = p * M, translation in elements 9..12).
pub(crate) type Transform = [f64; 12];

/// A named source mesh.
#[derive(Debug)]
pub(crate) struct MeshSource {
    /// Manifest-unique mesh name.
    pub(crate) name: String,
    /// STL path, relative to the manifest's directory.
    pub(crate) file: String,
}

/// One component instance of another object.
#[derive(Debug)]
pub(crate) struct ComponentInst {
    /// The referenced object's name.
    pub(crate) object: String,
    /// Placement transform; `None` is identity.
    pub(crate) transform: Option<Transform>,
}

/// What an object holds.
#[derive(Debug)]
pub(crate) enum ObjectBody {
    /// A source mesh, by name.
    Mesh(String),
    /// Component instances of other objects.
    Components(Vec<ComponentInst>),
}

/// One named object in the manifest.
#[derive(Debug)]
pub(crate) struct ObjectDef {
    /// Manifest-unique object name.
    pub(crate) name: String,
    /// Its body.
    pub(crate) body: ObjectBody,
}

/// One build item: an object placed into the build.
#[derive(Debug)]
pub(crate) struct BuildItem {
    /// The object's name.
    pub(crate) object: String,
    /// Placement transform; `None` is identity.
    pub(crate) transform: Option<Transform>,
}

/// A parsed, schema-valid manifest (graph checks live in
/// `assembly.rs`).
#[derive(Debug)]
pub(crate) struct Manifest {
    /// Declared source meshes, in document order.
    pub(crate) meshes: Vec<MeshSource>,
    /// Declared objects, in document order.
    pub(crate) objects: Vec<ObjectDef>,
    /// Build items, in document order.
    pub(crate) build: Vec<BuildItem>,
}

fn schema(field: String, message: &str) -> EmitError {
    EmitError::Schema {
        field,
        message: message.to_string(),
    }
}

fn reject_unknown_keys(
    members: &Vec<(String, Value)>,
    allowed: &[&str],
    field: &str,
) -> Result<(), EmitError> {
    for (key, _) in members {
        if !allowed.contains(&key.as_str()) {
            return Err(schema(
                format!("{field}.{key}"),
                "unknown key (a typo here would silently mis-emit)",
            ));
        }
    }
    Ok(())
}

fn require<'a>(value: &'a Value, key: &str, field: &str) -> Result<&'a Value, EmitError> {
    value
        .get(key)
        .ok_or_else(|| schema(format!("{field}.{key}"), "required field is missing"))
}

fn require_string(value: &Value, key: &str, field: &str) -> Result<String, EmitError> {
    let raw = require(value, key, field)?;
    raw.as_str()
        .map(str::to_string)
        .ok_or_else(|| schema(format!("{field}.{key}"), "must be a string"))
}

fn require_array<'a>(
    value: &'a Value,
    key: &str,
    field: &str,
) -> Result<&'a Vec<Value>, EmitError> {
    let raw = require(value, key, field)?;
    raw.as_array()
        .ok_or_else(|| schema(format!("{field}.{key}"), "must be an array"))
}

fn optional_transform(value: &Value, context: &str) -> Result<Option<Transform>, EmitError> {
    let Some(raw) = value.get("transform") else {
        return Ok(None);
    };
    let items = raw.as_array().ok_or_else(|| {
        schema(
            context.to_string(),
            "transform must be an array of 12 numbers",
        )
    })?;
    if items.len() != 12 {
        return Err(EmitError::BadTransform {
            context: context.to_string(),
            got: items.len(),
        });
    }
    let mut transform = [0.0_f64; 12];
    for (slot, item) in transform.iter_mut().zip(items) {
        *slot = item
            .as_f64()
            .ok_or_else(|| schema(context.to_string(), "transform elements must be numbers"))?;
    }
    Ok(Some(transform))
}

fn parse_meshes(root: &Value) -> Result<Vec<MeshSource>, EmitError> {
    let items = require_array(root, "meshes", "$")?;
    let mut meshes = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let field = format!("meshes[{i}]");
        let members = item
            .as_object()
            .ok_or_else(|| schema(field.clone(), "must be an object"))?;
        reject_unknown_keys(members, &["name", "file"], &field)?;
        meshes.push(MeshSource {
            name: require_string(item, "name", &field)?,
            file: require_string(item, "file", &field)?,
        });
    }
    Ok(meshes)
}

fn parse_objects(root: &Value) -> Result<Vec<ObjectDef>, EmitError> {
    let items = require_array(root, "objects", "$")?;
    let mut objects = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let field = format!("objects[{i}]");
        let members = item
            .as_object()
            .ok_or_else(|| schema(field.clone(), "must be an object"))?;
        reject_unknown_keys(members, &["name", "mesh", "components"], &field)?;
        let name = require_string(item, "name", &field)?;
        let body = match (item.get("mesh"), item.get("components")) {
            (Some(mesh), None) => {
                let mesh_name = mesh
                    .as_str()
                    .ok_or_else(|| schema(format!("{field}.mesh"), "must be a string"))?;
                ObjectBody::Mesh(mesh_name.to_string())
            }
            (None, Some(components)) => {
                let refs = components
                    .as_array()
                    .ok_or_else(|| schema(format!("{field}.components"), "must be an array"))?;
                let mut insts = Vec::with_capacity(refs.len());
                for (j, reference) in refs.iter().enumerate() {
                    let cfield = format!("{field}.components[{j}]");
                    let cmembers = reference
                        .as_object()
                        .ok_or_else(|| schema(cfield.clone(), "must be an object"))?;
                    reject_unknown_keys(cmembers, &["object", "transform"], &cfield)?;
                    insts.push(ComponentInst {
                        object: require_string(reference, "object", &cfield)?,
                        transform: optional_transform(reference, &cfield)?,
                    });
                }
                ObjectBody::Components(insts)
            }
            (Some(_), Some(_)) => {
                return Err(schema(
                    field,
                    "an object holds exactly one of \"mesh\" or \"components\"",
                ));
            }
            (None, None) => {
                return Err(schema(
                    field,
                    "an object needs one of \"mesh\" or \"components\"",
                ));
            }
        };
        objects.push(ObjectDef { name, body });
    }
    Ok(objects)
}

fn parse_build(root: &Value) -> Result<Vec<BuildItem>, EmitError> {
    let items = require_array(root, "build", "$")?;
    let mut build = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let field = format!("build[{i}]");
        let members = item
            .as_object()
            .ok_or_else(|| schema(field.clone(), "must be an object"))?;
        reject_unknown_keys(members, &["object", "transform"], &field)?;
        build.push(BuildItem {
            object: require_string(item, "object", &field)?,
            transform: optional_transform(item, &field)?,
        });
    }
    Ok(build)
}

/// Parse and schema-validate a manifest document.
///
/// # Errors
/// JSON failures from [`json::parse`], and [`EmitError::Schema`] /
/// [`EmitError::BadTransform`] for shape violations.
pub(crate) fn parse_manifest(text: &str) -> Result<Manifest, EmitError> {
    let root = json::parse(text)?;
    let members = root
        .as_object()
        .ok_or_else(|| schema("$".to_string(), "the manifest must be a JSON object"))?;
    reject_unknown_keys(members, &["meshes", "objects", "build"], "$")?;
    Ok(Manifest {
        meshes: parse_meshes(&root)?,
        objects: parse_objects(&root)?,
        build: parse_build(&root)?,
    })
}

#[cfg(test)]
mod tests {
    use super::parse_manifest;

    const GOOD: &str = r#"{
      "meshes": [{"name": "cube", "file": "cube.stl"}],
      "objects": [
        {"name": "cube_obj", "mesh": "cube"},
        {"name": "pair", "components": [
          {"object": "cube_obj"},
          {"object": "cube_obj", "transform": [1,0,0, 0,1,0, 0,0,1, 20,0,0]}]}
      ],
      "build": [{"object": "pair"}]
    }"#;

    #[test]
    fn parses_the_worked_example() {
        let manifest = parse_manifest(GOOD).unwrap();
        assert_eq!(manifest.meshes.len(), 1);
        assert_eq!(manifest.objects.len(), 2);
        assert_eq!(manifest.build.len(), 1);
        assert_eq!(manifest.build[0].transform, None);
    }

    #[test]
    fn schema_violations_carry_codes() {
        let typo = GOOD.replace("\"transform\"", "\"trasnform\"");
        assert_eq!(parse_manifest(&typo).unwrap_err().code(), "manifest_schema");
        let short = GOOD.replace("1,0,0, 0,1,0, 0,0,1, 20,0,0", "1,0,0");
        assert_eq!(parse_manifest(&short).unwrap_err().code(), "bad_transform");
        let both = r#"{"meshes": [], "objects": [{"name": "x", "mesh": "m", "components": []}], "build": []}"#;
        assert_eq!(parse_manifest(both).unwrap_err().code(), "manifest_schema");
    }
}
