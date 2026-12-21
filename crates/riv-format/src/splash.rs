use crate::model::{PropertyValue, RivFile};
use crate::{PROP_CDN_UUID, PROP_SIGNATURE, TYPE_ARTBOARD, TYPE_MANIFEST_ASSET};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplashFinding {
    pub object_index: usize,
    pub reason: String,
}

pub fn splash_findings(file: &RivFile) -> Vec<SplashFinding> {
    let mut findings = Vec::new();
    for (index, object) in file.objects.iter().enumerate() {
        if object.type_key == TYPE_MANIFEST_ASSET {
            findings.push(SplashFinding {
                object_index: index,
                reason: "manifest asset can carry a watermark section".into(),
            });
        }
        if object.type_key == TYPE_ARTBOARD {
            if let Some(name) = object.name() {
                let lower = name.to_ascii_lowercase();
                if lower.contains("splash") || lower.contains("watermark") || lower.contains("rive")
                {
                    findings.push(SplashFinding {
                        object_index: index,
                        reason: format!("artboard name looks like branding: {name}"),
                    });
                }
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
