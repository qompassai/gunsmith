//! Rendering of the assembly as a `3D/3dmodel.model` document.
//! The XML is built as strings through the shared
//! `mesh3mf_gen::xmlfmt` formatting, in manifest order throughout,
//! so the document is a pure function of the validated assembly:
//! mesh objects carry their welded geometry once, components
//! objects reference them, and build items place the roots —
//! transforms ride on the component/item elements, per the 3MF
//! core spec, never baked into shared geometry.

use super::assembly::{Assembly, ResolvedBody};
use super::manifest::Transform;
use mesh3mf_gen::xmlfmt::{escape_attr, fmt_f64};
use std::fmt::Write as _;

const MODEL_XMLNS: &str = "http://schemas.microsoft.com/3dmanufacturing/core/2015/02";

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

fn render_transform(out: &mut String, transform: Option<&Transform>) {
    if let Some(transform) = transform {
        attr(out, "transform", &fmt_transform(transform));
    }
}

/// Render the whole model document for a validated assembly.
pub(crate) fn render_model(assembly: &Assembly) -> String {
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str("<model");
    attr(&mut out, "unit", "millimeter");
    attr(&mut out, "xml:lang", "en-US");
    attr(&mut out, "xmlns", MODEL_XMLNS);
    out.push_str("><resources>");
    for object in &assembly.objects {
        out.push_str("<object");
        attr(&mut out, "id", &object.id.to_string());
        attr(&mut out, "type", "model");
        out.push('>');
        match &object.body {
            ResolvedBody::Mesh(mesh) => {
                let welded = &assembly.meshes[*mesh];
                out.push_str("<mesh><vertices>");
                for vertex in &welded.vertices {
                    out.push_str("<vertex");
                    attr(&mut out, "x", &fmt_f64(vertex[0]));
                    attr(&mut out, "y", &fmt_f64(vertex[1]));
                    attr(&mut out, "z", &fmt_f64(vertex[2]));
                    out.push_str("/>");
                }
                out.push_str("</vertices><triangles>");
                for triangle in &welded.triangles {
                    out.push_str("<triangle");
                    attr(&mut out, "v1", &triangle[0].to_string());
                    attr(&mut out, "v2", &triangle[1].to_string());
                    attr(&mut out, "v3", &triangle[2].to_string());
                    out.push_str("/>");
                }
                out.push_str("</triangles></mesh>");
            }
            ResolvedBody::Components(refs) => {
                out.push_str("<components>");
                for (child, transform) in refs {
                    out.push_str("<component");
                    attr(
                        &mut out,
                        "objectid",
                        &assembly.objects[*child].id.to_string(),
                    );
                    render_transform(&mut out, transform.as_ref());
                    out.push_str("/>");
                }
                out.push_str("</components>");
            }
        }
        out.push_str("</object>");
    }
    out.push_str("</resources><build>");
    for (object, transform) in &assembly.build {
        out.push_str("<item");
        attr(
            &mut out,
            "objectid",
            &assembly.objects[*object].id.to_string(),
        );
        render_transform(&mut out, transform.as_ref());
        out.push_str("/>");
    }
    out.push_str("</build></model>");
    out
}
