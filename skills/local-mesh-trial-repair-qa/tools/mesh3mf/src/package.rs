//! The 3MF package layout both binaries write: an OPC zip whose
//! entries are `[Content_Types].xml`, `_rels/.rels`, and the model
//! part `3D/3dmodel.model`, in that fixed order, serialized by the
//! deterministic STORE writer in [`crate::zip`].

use crate::zip::{ZipEntry, ZipError, write_zip};

const CONTENT_TYPES_XML: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>",
    "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">",
    "<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>",
    "<Default Extension=\"model\" ContentType=\"application/vnd.ms-package.3dmanufacturing-3dmodel+xml\"/>",
    "</Types>",
);

const RELS_XML: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>",
    "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
    "<Relationship Target=\"/3D/3dmodel.model\" Id=\"rel0\" ",
    "Type=\"http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel\"/>",
    "</Relationships>",
);

/// Assemble a complete .3mf package around one model document.
///
/// # Errors
/// [`ZipError`] if a size or offset exceeds the u32 ZIP fields.
pub fn build_package(model_xml: &str) -> Result<Vec<u8>, ZipError> {
    let entries = [
        ZipEntry {
            name: "[Content_Types].xml",
            data: CONTENT_TYPES_XML.as_bytes(),
        },
        ZipEntry {
            name: "_rels/.rels",
            data: RELS_XML.as_bytes(),
        },
        ZipEntry {
            name: "3D/3dmodel.model",
            data: model_xml.as_bytes(),
        },
    ];
    write_zip(&entries)
}
