//! The fixture family: six 3MF documents whose component graphs,
//! transforms, and planted defects are the validation ground truth
//! for the checker's recursive component parser. Cube geometry is
//! the `MeshMend` family's known cube (10 mm edge, outward-wound,
//! signed volume +1000 mm^3), shared with `make_fixtures.py` in
//! `~/workspace/meshmend-adapt-20261127/` so the two families'
//! ground truths agree by construction.

/// A 3MF transform: 12 numbers, row-major 4x3, row-vector convention
/// (p' = p * M, translation in elements 9..12) — the layout the
/// checker implements and the 3MF core spec defines.
pub(crate) type Transform = [f64; 12];

/// Mirror across the YZ plane (x -> -x). Determinant of the linear
/// part is -1: it negates signed volume and turns every face normal
/// inward while flipping all faces consistently.
pub(crate) const MIRROR_X: Transform = [
    -1.0, 0.0, 0.0, //
    0.0, 1.0, 0.0, //
    0.0, 0.0, 1.0, //
    0.0, 0.0, 0.0,
];

/// Pure translation transform.
pub(crate) const fn translation(x: f64, y: f64, z: f64) -> Transform {
    [
        1.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, //
        0.0, 0.0, 1.0, //
        x, y, z,
    ]
}

/// Cube corners A..H, 10 mm edge (indices 0..8).
pub(crate) const CUBE_VERTICES: [[f64; 3]; 8] = [
    [0.0, 0.0, 0.0],    // A
    [10.0, 0.0, 0.0],   // B
    [10.0, 10.0, 0.0],  // C
    [0.0, 10.0, 0.0],   // D
    [0.0, 0.0, 10.0],   // E
    [10.0, 0.0, 10.0],  // F
    [10.0, 10.0, 10.0], // G
    [0.0, 10.0, 10.0],  // H
];

/// Outward-wound triangulated cube; signed volume +1000 mm^3.
pub(crate) const CUBE_TRIANGLES: [[usize; 3]; 12] = [
    [0, 2, 1],
    [0, 3, 2], // bottom (z=0)
    [4, 5, 6],
    [4, 6, 7], // top (z=10)
    [0, 1, 5],
    [0, 5, 4], // front (y=0)
    [2, 3, 7],
    [2, 7, 6], // back (y=10)
    [3, 0, 4],
    [3, 4, 7], // left (x=0)
    [1, 2, 6],
    [1, 6, 5], // right (x=10)
];

/// The cube with its top face removed: one closed boundary loop,
/// ground truth `boundary_edges` 4 / holes 1.
pub(crate) const HOLED_CUBE_TRIANGLES: [[usize; 3]; 10] = [
    [0, 2, 1],
    [0, 3, 2], // bottom (z=0)
    [0, 1, 5],
    [0, 5, 4], // front (y=0)
    [2, 3, 7],
    [2, 7, 6], // back (y=10)
    [3, 0, 4],
    [3, 4, 7], // left (x=0)
    [1, 2, 6],
    [1, 6, 5], // right (x=10)
];

/// A reference from a components-object to another object, with an
/// optional transform applied to the referenced object.
pub(crate) struct ComponentRef {
    pub objectid: u32,
    pub transform: Option<Transform>,
}

/// What an object holds: triangle indices into [`CUBE_VERTICES`], or
/// a list of component references.
pub(crate) enum ObjectBody {
    Mesh(&'static [[usize; 3]]),
    Components(Vec<ComponentRef>),
}

/// One `<object>` in the model's resources.
pub(crate) struct ObjectDef {
    pub id: u32,
    pub body: ObjectBody,
}

/// One fixture document: its file name, its objects, and the object
/// the single build item instantiates.
pub(crate) struct Fixture {
    pub file_name: &'static str,
    pub objects: Vec<ObjectDef>,
    pub build_objectid: u32,
}

fn mesh(id: u32, triangles: &'static [[usize; 3]]) -> ObjectDef {
    ObjectDef {
        id,
        body: ObjectBody::Mesh(triangles),
    }
}

fn components(id: u32, refs: Vec<ComponentRef>) -> ObjectDef {
    ObjectDef {
        id,
        body: ObjectBody::Components(refs),
    }
}

fn reference(objectid: u32, transform: Option<Transform>) -> ComponentRef {
    ComponentRef {
        objectid,
        transform,
    }
}

/// (a) Two instances of the clean cube under one components-object,
/// the second translated +20 mm in x. Flattened ground truth: 24
/// triangles, 16 welded vertices, 2 shells, volume 2000 mm^3, clean.
fn flat_assembly() -> Fixture {
    Fixture {
        file_name: "k_flat_assembly.3mf",
        objects: vec![
            mesh(1, &CUBE_TRIANGLES),
            components(
                2,
                vec![
                    reference(1, None),
                    reference(1, Some(translation(20.0, 0.0, 0.0))),
                ],
            ),
        ],
        build_objectid: 2,
    }
}

/// (b) Build item -> components-object -> components-object -> cube:
/// the recursive path, depth 2 below the build item, with a
/// translation at each level (composed: +40 x, +15 y).
fn nested_assembly() -> Fixture {
    Fixture {
        file_name: "l_nested_assembly.3mf",
        objects: vec![
            mesh(1, &CUBE_TRIANGLES),
            components(2, vec![reference(1, Some(translation(0.0, 15.0, 0.0)))]),
            components(3, vec![reference(2, Some(translation(40.0, 0.0, 0.0)))]),
        ],
        build_objectid: 3,
    }
}

/// (c) A component wrapping the holed cube: the flattened census
/// must equal the holed cube's known ground truth (`boundary_edges` 4,
/// holes 1, repairable) — the verdict aggregates through the
/// component layer, per the semantics ruling.
fn defect_through_component() -> Fixture {
    Fixture {
        file_name: "m_defect_through_component.3mf",
        objects: vec![
            mesh(1, &HOLED_CUBE_TRIANGLES),
            components(2, vec![reference(1, None)]),
        ],
        build_objectid: 2,
    }
}

/// (d) Adversarial: object 1 contains object 2 contains object 1.
/// The checker must terminate fail-closed (its depth cap), never hang.
fn component_cycle() -> Fixture {
    Fixture {
        file_name: "n_component_cycle.3mf",
        objects: vec![
            components(1, vec![reference(2, None)]),
            components(2, vec![reference(1, None)]),
        ],
        build_objectid: 1,
    }
}

/// (e) Adversarial: a component naming objectid 99, which does not
/// exist. Expected: fail-closed `unreadable` with the typed reason
/// `3mf_dangling_object_reference`.
fn dangling_reference() -> Fixture {
    Fixture {
        file_name: "o_dangling_reference.3mf",
        objects: vec![components(1, vec![reference(99, None)])],
        build_objectid: 1,
    }
}

/// (f) A mirror transform (determinant -1) over the clean cube.
/// Predicted census: signed volume -1000 mm^3, exactly 1 inside-out
/// shell, no winding conflicts, verdict repairable.
fn mirror_transform() -> Fixture {
    Fixture {
        file_name: "p_mirror_transform.3mf",
        objects: vec![
            mesh(1, &CUBE_TRIANGLES),
            components(2, vec![reference(1, Some(MIRROR_X))]),
        ],
        build_objectid: 2,
    }
}

/// The full family, in file-name order.
pub(crate) fn fixture_set() -> Vec<Fixture> {
    vec![
        flat_assembly(),
        nested_assembly(),
        defect_through_component(),
        component_cycle(),
        dangling_reference(),
        mirror_transform(),
    ]
}
