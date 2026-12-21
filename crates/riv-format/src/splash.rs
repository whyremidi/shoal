use crate::model::{PropertyValue, RivFile};
use crate::{
    PROP_CDN_UUID, PROP_FILE_BYTES, PROP_SIGNATURE, TYPE_BACKBOARD, TYPE_FILE_ASSET_CONTENTS,
    TYPE_MANIFEST_ASSET,
};

const WATERMARK_SECTION: u64 = 2;
const WATERMARK_SECTION_VERSION: u64 = 1;
const WATERMARK_FLAG_ENABLED: u64 = 0x1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplashFinding {
    pub object_index: usize,
    pub reason: String,
}

/// Findings for splash, watermark, or Rive branding already present in a file.
///
/// A ManifestAsset is ordinary imported content. An artboard name that merely
/// contains `rive` is ordinary content too. Import may warn about a real
/// watermark flag; that warning must not block export of an imported file.
pub fn splash_findings(file: &RivFile) -> Vec<SplashFinding> {
    let mut findings = Vec::new();
    for (index, object) in file.objects.iter().enumerate() {
        if object.type_key == TYPE_MANIFEST_ASSET && manifest_watermark_enabled(file, index) {
            findings.push(SplashFinding {
                object_index: index,
                reason: "manifest asset has the watermark flag enabled".into(),
            });
        }
        if let Some(name) = object.name() {
            if is_inserted_splash_name(name) {
                findings.push(SplashFinding {
                    object_index: index,
                    reason: format!(
                        "object name is splash or branding this stack must not insert: {name}"
                    ),
                });
            }
        }
        if object.property(PROP_SIGNATURE).is_some() {
            // Signatures are preserved, not treated as splash. Record nothing.
        }
        if let Some(prop) = object.property(PROP_CDN_UUID) {
            if matches!(&prop.value, PropertyValue::Bytes(bytes) if !bytes.is_empty()) {
                // Hosted assets are preserved on import, not splash.
            }
        }
    }
    findings
}

/// True when a newly authored name asks this stack to write splash, a
/// watermark, or Rive branding. Substring `rive` alone is not enough.
pub fn is_inserted_splash_name(name: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    if lower.contains("splash") || lower.contains("watermark") {
        return true;
    }
    matches!(
        lower.as_str(),
        "rive" | "rive splash" | "rive watermark" | "made with rive" | "rive branding"
    ) || lower.starts_with("rive splash")
        || lower.starts_with("made with rive")
}

/// RML element names Phase 1 cannot compile, but which ask to add splash objects.
pub fn is_splash_authoring_type(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "splash" | "watermark" | "rivesplash" | "rivebranding" | "manifestasset"
    )
}

fn manifest_watermark_enabled(file: &RivFile, manifest_index: usize) -> bool {
    let Some(bytes) = manifest_contents(file, manifest_index) else {
        return false;
    };
    watermark_flag_enabled(bytes)
}

fn manifest_contents(file: &RivFile, manifest_index: usize) -> Option<&[u8]> {
    for object in file.objects.iter().skip(manifest_index + 1) {
        if object.type_key == TYPE_FILE_ASSET_CONTENTS {
            return object
                .property(PROP_FILE_BYTES)
                .and_then(|prop| match &prop.value {
                    PropertyValue::Bytes(bytes) => Some(bytes.as_slice()),
                    _ => None,
                });
        }
        if object.type_key == TYPE_MANIFEST_ASSET || object.type_key == TYPE_BACKBOARD {
            break;
        }
    }
    None
}

fn watermark_flag_enabled(bytes: &[u8]) -> bool {
    let mut pos = 0usize;
    while pos < bytes.len() {
        let Some(section) = read_varuint(bytes, &mut pos) else {
            return false;
        };
        let Some(size) = read_varuint(bytes, &mut pos) else {
            return false;
        };
        let start = pos;
        let Some(end) = start.checked_add(size as usize) else {
            return false;
        };
        if end > bytes.len() {
            return false;
        }
        if section == WATERMARK_SECTION {
            let mut inner = start;
            if read_varuint(bytes, &mut inner) == Some(WATERMARK_SECTION_VERSION) {
                if let Some(flags) = read_varuint(bytes, &mut inner) {
                    if flags & WATERMARK_FLAG_ENABLED != 0 {
                        return true;
                    }
                }
            }
        }
        pos = end;
    }
    false
}

fn read_varuint(bytes: &[u8], pos: &mut usize) -> Option<u64> {
    let mut shift = 0u32;
    let mut value = 0u64;
    loop {
        if *pos >= bytes.len() || shift >= 64 {
            return None;
        }
        let byte = bytes[*pos];
        *pos += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
        shift += 7;
    }
}
