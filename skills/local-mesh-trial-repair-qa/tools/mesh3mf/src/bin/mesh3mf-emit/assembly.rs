//! Assembly resolution: load and weld the source meshes, resolve
//! the manifest's names to indices, and validate the component
//! graph before anything is emitted. All graph failures are
//! fail-closed typed errors — a cyclic graph, a dangling reference,
//! nesting beyond the estate checker's depth cap, or a flattened
//! assembly beyond its triangle limit never reach the XML stage.
//!
//! Object ids are assigned in manifest document order starting at
//! 1; instance sharing is structural (one mesh object, many
//! component references), so a mesh's triangles are stored once no
//! matter how many instances the assembly places.

use super::errors::EmitError;
use super::manifest::{Manifest, ObjectBody, Transform};
use super::stl::{Face, parse_stl};
use std::collections::HashMap;
use std::path::Path;

/// The estate checker's limits (`meshcheck.py`): an emitted file
/// beyond them could only ever verdict `unreadable`, so the
/// emitter refuses it instead.
pub(crate) const MAX_TRIANGLES: u64 = 250_000;
/// The checker's component depth cap: a mesh reached through more
/// component edges than this raises `3mf_component_nesting_too_deep`
/// in its parser.
pub(crate) const MAX_COMPONENT_DEPTH: usize = 8;

/// A welded source mesh: vertices in first-occurrence order
/// (exact-coordinate join, matching the checker's weld), triangles
/// as index triples.
#[derive(Debug)]
pub(crate) struct WeldedMesh {
    /// Welded vertices.
    pub(crate) vertices: Vec<[f64; 3]>,
    /// Triangles as welded-vertex indices.
    pub(crate) triangles: Vec<[u32; 3]>,
}

/// A resolved object body: names replaced by indices.
#[derive(Debug)]
pub(crate) enum ResolvedBody {
    /// Index into [`Assembly::meshes`].
    Mesh(usize),
    /// (object index, transform) instances.
    Components(Vec<(usize, Option<Transform>)>),
}

/// A resolved object, with the 3MF id it will carry.
#[derive(Debug)]
pub(crate) struct ResolvedObject {
    /// 3MF object id (manifest order, from 1).
    pub(crate) id: u32,
    /// The resolved body.
    pub(crate) body: ResolvedBody,
}

/// A fully validated assembly, ready for `emit::render_model`.
#[derive(Debug)]
pub(crate) struct Assembly {
    /// Welded meshes, in manifest order.
    pub(crate) meshes: Vec<WeldedMesh>,
    /// Objects, in manifest order (ids are index + 1).
    pub(crate) objects: Vec<ResolvedObject>,
    /// Build items as (object index, transform).
    pub(crate) build: Vec<(usize, Option<Transform>)>,
    /// Total flattened triangle count over the build items.
    pub(crate) flattened_triangles: u64,
}

fn name_index<'a>(
    names: impl Iterator<Item = &'a str>,
    kind: &'static str,
) -> Result<HashMap<String, usize>, EmitError> {
    let mut index = HashMap::new();
    for (i, name) in names.enumerate() {
        if name.is_empty() {
            return Err(EmitError::Schema {
                field: format!("{kind} name"),
                message: "names must not be empty".to_string(),
            });
        }
        if index.insert(name.to_string(), i).is_some() {
            return Err(EmitError::DuplicateName {
                kind,
                name: name.to_string(),
            });
        }
    }
    Ok(index)
}

/// Weld raw faces by exact coordinate join. Negative zero is
/// normalized to positive zero first: the checker's Python weld
/// keys on float tuples, where -0.0 == 0.0, so the two must join
/// here too or the emitted vertex list would diverge from the
/// census the checker computes.
fn weld(faces: &[Face]) -> WeldedMesh {
    let mut index: HashMap<[u64; 3], u32> = HashMap::new();
    let mut vertices: Vec<[f64; 3]> = Vec::new();
    let mut triangles: Vec<[u32; 3]> = Vec::with_capacity(faces.len());
    for face in faces {
        let mut triangle = [0_u32; 3];
        for (slot, vertex) in triangle.iter_mut().zip(face) {
            let normalized = vertex.map(|c| if c == 0.0 { 0.0 } else { c });
            let key = normalized.map(f64::to_bits);
            let id = *index.entry(key).or_insert_with(|| {
                vertices.push(normalized);
                // Vertex count is bounded by 3 * MAX_TRIANGLES.
                u32::try_from(vertices.len() - 1).expect("vertex index within u32")
            });
            *slot = id;
        }
        triangles.push(triangle);
    }
    WeldedMesh {
        vertices,
        triangles,
    }
}

fn load_meshes(manifest: &Manifest, base_dir: &Path) -> Result<Vec<WeldedMesh>, EmitError> {
    let mut meshes = Vec::with_capacity(manifest.meshes.len());
    for source in &manifest.meshes {
        let path = base_dir.join(&source.file);
        let data = std::fs::read(&path).map_err(|source_err| EmitError::Io {
            path: path.clone(),
            source: source_err,
        })?;
        let faces = parse_stl(&data).map_err(|reason| EmitError::Stl {
            mesh: source.name.clone(),
            file: source.file.clone(),
            reason,
        })?;
        if faces.is_empty() {
            return Err(EmitError::EmptyMesh {
                mesh: source.name.clone(),
            });
        }
        let count = faces.len() as u64;
        if count > MAX_TRIANGLES {
            return Err(EmitError::OverTriangleLimit {
                context: format!("mesh \"{}\"", source.name),
                count,
                limit: MAX_TRIANGLES,
            });
        }
        meshes.push(weld(&faces));
    }
    Ok(meshes)
}

/// Depth of an object in component edges (mesh objects are 0),
/// memoized; the graph is a DAG by the time this runs.
fn depth(object: usize, objects: &[ResolvedObject], memo: &mut [Option<usize>]) -> usize {
    if let Some(done) = memo[object] {
        return done;
    }
    let value = match &objects[object].body {
        ResolvedBody::Mesh(_) => 0,
        ResolvedBody::Components(refs) => {
            1 + refs
                .iter()
                .map(|(child, _)| depth(*child, objects, memo))
                .max()
                .unwrap_or(0)
        }
    };
    memo[object] = Some(value);
    value
}

/// Flattened triangle count of an object, memoized, saturating at
/// `cap + 1` so a heavily shared DAG cannot overflow the count.
fn flattened(
    object: usize,
    assembly_meshes: &[WeldedMesh],
    objects: &[ResolvedObject],
    memo: &mut [Option<u64>],
    cap: u64,
) -> u64 {
    if let Some(done) = memo[object] {
        return done;
    }
    let value = match &objects[object].body {
        ResolvedBody::Mesh(mesh) => assembly_meshes[*mesh].triangles.len() as u64,
        ResolvedBody::Components(refs) => {
            let mut total: u64 = 0;
            for (child, _) in refs {
                total =
                    total.saturating_add(flattened(*child, assembly_meshes, objects, memo, cap));
                if total > cap {
                    total = cap + 1;
                    break;
                }
            }
            total
        }
    };
    memo[object] = Some(value);
    value
}

fn check_acyclic(manifest: &Manifest, objects: &[ResolvedObject]) -> Result<(), EmitError> {
    // Iterative DFS with white/grey/black marks; a grey revisit is
    // a cycle. Iterative so a deep-but-legal graph cannot overflow
    // the stack.
    const WHITE: u8 = 0;
    const GREY: u8 = 1;
    const BLACK: u8 = 2;
    let mut marks = vec![WHITE; objects.len()];
    for root in 0..objects.len() {
        if marks[root] != WHITE {
            continue;
        }
        let mut stack: Vec<(usize, usize)> = vec![(root, 0)];
        marks[root] = GREY;
        while let Some((node, next_child)) = stack.last_mut() {
            let node = *node;
            let child_indices: Vec<usize> = match &objects[node].body {
                ResolvedBody::Components(refs) => refs.iter().map(|(c, _)| *c).collect(),
                ResolvedBody::Mesh(_) => Vec::new(),
            };
            if *next_child < child_indices.len() {
                let child = child_indices[*next_child];
                *next_child += 1;
                match marks[child] {
                    GREY => {
                        return Err(EmitError::CyclicComponents {
                            object: manifest.objects[child].name.clone(),
                        });
                    }
                    WHITE => {
                        marks[child] = GREY;
                        stack.push((child, 0));
                    }
                    _ => {}
                }
            } else {
                marks[node] = BLACK;
                stack.pop();
            }
        }
    }
    Ok(())
}

/// Resolve and validate a manifest against the files it names.
///
/// # Errors
/// The typed graph/load failures documented on [`EmitError`].
pub(crate) fn resolve(manifest: &Manifest, base_dir: &Path) -> Result<Assembly, EmitError> {
    let mesh_index = name_index(manifest.meshes.iter().map(|m| m.name.as_str()), "mesh")?;
    let object_index = name_index(manifest.objects.iter().map(|o| o.name.as_str()), "object")?;
    let meshes = load_meshes(manifest, base_dir)?;

    let mut objects: Vec<ResolvedObject> = Vec::with_capacity(manifest.objects.len());
    for (i, def) in manifest.objects.iter().enumerate() {
        let body = match &def.body {
            ObjectBody::Mesh(mesh_name) => {
                let mesh =
                    mesh_index
                        .get(mesh_name)
                        .copied()
                        .ok_or_else(|| EmitError::UnknownMesh {
                            object: def.name.clone(),
                            mesh: mesh_name.clone(),
                        })?;
                ResolvedBody::Mesh(mesh)
            }
            ObjectBody::Components(refs) => {
                if refs.is_empty() {
                    return Err(EmitError::EmptyComponents {
                        object: def.name.clone(),
                    });
                }
                let mut resolved = Vec::with_capacity(refs.len());
                for reference in refs {
                    let child = object_index
                        .get(&reference.object)
                        .copied()
                        .ok_or_else(|| EmitError::UnknownObject {
                            from: def.name.clone(),
                            object: reference.object.clone(),
                        })?;
                    resolved.push((child, reference.transform));
                }
                ResolvedBody::Components(resolved)
            }
        };
        objects.push(ResolvedObject {
            // Object count is manifest-sized; i + 1 fits u32 for any
            // manifest that fits in memory.
            id: u32::try_from(i + 1).expect("object count within u32"),
            body,
        });
    }

    if manifest.build.is_empty() {
        return Err(EmitError::EmptyBuild);
    }
    let mut build = Vec::with_capacity(manifest.build.len());
    for item in &manifest.build {
        let object =
            object_index
                .get(&item.object)
                .copied()
                .ok_or_else(|| EmitError::UnknownObject {
                    from: "<build>".to_string(),
                    object: item.object.clone(),
                })?;
        build.push((object, item.transform));
    }

    check_acyclic(manifest, &objects)?;

    let mut depth_memo = vec![None; objects.len()];
    for (object, _) in &build {
        let d = depth(*object, &objects, &mut depth_memo);
        if d > MAX_COMPONENT_DEPTH {
            return Err(EmitError::NestingTooDeep {
                object: manifest.objects[*object].name.clone(),
                depth: d,
            });
        }
    }

    let mut flat_memo = vec![None; objects.len()];
    let mut total: u64 = 0;
    for (object, _) in &build {
        total = total.saturating_add(flattened(
            *object,
            &meshes,
            &objects,
            &mut flat_memo,
            MAX_TRIANGLES,
        ));
        if total > MAX_TRIANGLES {
            return Err(EmitError::OverTriangleLimit {
                context: "flattened assembly".to_string(),
                count: total,
                limit: MAX_TRIANGLES,
            });
        }
    }

    Ok(Assembly {
        meshes,
        objects,
        build,
        flattened_triangles: total,
    })
}
