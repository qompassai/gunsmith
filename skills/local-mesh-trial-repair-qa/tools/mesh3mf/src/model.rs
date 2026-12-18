//! Rendering of the 3MF model XML for the fixture documents. The
//! XML is built as strings; every attribute value passes through
//! `escape_attr`, and every number through `fmt_f64` (both in the
//! shared `mesh3mf_gen::xmlfmt`), so the output is a pure function
//! of the fixture definition.

use crate::fixtures::{CUBE_VERTICES, Fixture, ObjectBody, ObjectDef, Transform};
use mesh3mf_gen::xmlfmt::{escape_attr, fmt_f64};
use std::fmt::Write as _;

const MODEL_XMLNS: &str = "http://schemas.microsoft.com/3dmanufacturing/core/2015/02";
const MODEL_CAPACITY_BYTES: usize = 8192;

fn fmt_transform(transform: &Transform) -> String {
    transform
        .iter()
        .map(|&v| fmt_f64(v))
        .collect::<Vec<String>>()
        .join(" ")
}

fn attr(out: &mut String, name: &str, value: &str) {
    let _ = write!(out, " {name}=\"{}\"", escape_attr(value));
}

fn render_mesh(out: &mut String, triangles: &[[usize; 3]]) {
    out.push_str("<mesh><vertices>");
    for vertex in CUBE_VERTICES {
        out.push_str("<vertex");
        attr(out, "x", &fmt_f64(vertex[0]));
        attr(out, "y", &fmt_f64(vertex[1]));
        attr(out, "z", &fmt_f64(vertex[2]));
        out.push_str("/>");
    }
    out.push_str("</vertices><triangles>");
    for triangle in triangles {
        out.push_str("<triangle");
        attr(out, "v1", &triangle[0].to_string());
        attr(out, "v2", &triangle[1].to_string());
        attr(out, "v3", &triangle[2].to_string());
        out.push_str("/>");
    }
    out.push_str("</triangles></mesh>");
}

fn render_components(out: &mut String, object: &ObjectDef) {
    let ObjectBody::Components(refs) = &object.body else {
        unreachable!("caller dispatches on body kind");
    };
    out.push_str("<components>");
    for reference in refs {
        out.push_str("<component");
        attr(out, "objectid", &reference.objectid.to_string());
        if let Some(transform) = &reference.transform {
            attr(out, "transform", &fmt_transform(transform));
        }
        out.push_str("/>");
    }
    out.push_str("</components>");
}

fn render_object(out: &mut String, object: &ObjectDef) {
    out.push_str("<object");
    attr(out, "id", &object.id.to_string());
    attr(out, "type", "model");
    out.push('>');
    match &object.body {
        ObjectBody::Mesh(triangles) => render_mesh(out, triangles),
        ObjectBody::Components(_) => render_components(out, object),
    }
    out.push_str("</object>");
}

/// Render one fixture as a complete `3D/3dmodel.model` document.
pub(crate) fn render_model(fixture: &Fixture) -> String {
    let mut out = String::with_capacity(MODEL_CAPACITY_BYTES);
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str("<model");
    attr(&mut out, "unit", "millimeter");
    attr(&mut out, "xml:lang", "en-US");
    attr(&mut out, "xmlns", MODEL_XMLNS);
    out.push_str("><resources>");
    for object in &fixture.objects {
        render_object(&mut out, object);
    }
    out.push_str("</resources><build><item");
    attr(&mut out, "objectid", &fixture.build_objectid.to_string());
    out.push_str("/></build></model>");
    out
}
