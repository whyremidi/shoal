use crate::diagnostic::Diagnostic;
use riv_format::{
    read_riv, splash_findings, type_name, PropertyValue, RivFile, TYPE_ARTBOARD, TYPE_SCRIPT_ASSET,
    TYPE_SHADER_ASSET,
};
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct ImportReport {
    pub diagnostics: Vec<Diagnostic>,
    pub file: RivFile,
}

pub fn import_riv(project: &Path, riv_path: &Path) -> Result<ImportReport, Vec<Diagnostic>> {
    let bytes = fs::read(riv_path).map_err(|err| {
        vec![Diagnostic::error(
            "import.read",
            riv_path.display().to_string(),
            1,
            1,
            err.to_string(),
        )]
    })?;
    let file = read_riv(&bytes).map_err(|err| {
        vec![Diagnostic::error(
            "import.format",
            riv_path.display().to_string(),
            1,
            1,
            err.to_string(),
        )]
    })?;

    fs::create_dir_all(project.join("scene")).ok();
    fs::create_dir_all(project.join("assets")).ok();
    fs::create_dir_all(project.join("preserved")).ok();
    fs::write(project.join("preserved/source.riv"), &bytes).map_err(|err| {
        vec![Diagnostic::error(
            "import.write",
            project.display().to_string(),
            1,
            1,
            err.to_string(),
        )]
    })?;

    let default_name = file
        .objects
        .iter()
        .find(|o| o.type_key == TYPE_ARTBOARD)
        .and_then(|o| o.name())
        .unwrap_or("Main");
    let manifest = format!(
        "default_artboard = \"{default_name}\"\nassets = []\n\n[scripts]\nenable_unsigned_local = false\n"
    );
    fs::write(project.join(crate::PROJECT_MANIFEST), manifest).ok();
    fs::write(project.join("scene/imported.rml"), summarize_rml(&file)).ok();
    if !project.join(crate::AGENTS_FILE).exists() {
        fs::write(project.join(crate::AGENTS_FILE), agents_md()).ok();
    }

    let mut diagnostics = vec![Diagnostic::info(
        "import.preserved",
        project.join("preserved/source.riv").display().to_string(),
        1,
        1,
        "original .riv bytes are preserved so unknown objects survive export",
    )];
    for object in &file.objects {
        let authored = type_name(object.type_key).is_some_and(crate::rml::authored_type);
        if !authored {
            let label = type_name(object.type_key)
                .map(str::to_string)
                .unwrap_or_else(|| format!("type {}", object.type_key));
            diagnostics.push(Diagnostic::warning(
                "import.unauthored",
                riv_path.display().to_string(),
                1,
                1,
                format!("{label} is preserved and not yet authored in the text format"),
            ));
        }
        if let Some(uuid) = object.property(riv_format::PROP_CDN_UUID) {
            if let PropertyValue::Bytes(bytes) = &uuid.value {
                if !bytes.is_empty() {
                    diagnostics.push(Diagnostic::warning(
                        "asset.cdn",
                        riv_path.display().to_string(),
                        1,
                        1,
                        format!(
                            "hosted CDN asset {} is preserved; this stack does not fetch the CDN",
                            hex(bytes)
                        ),
                    ));
                }
            }
        }
        if object.type_key == TYPE_SCRIPT_ASSET || object.type_key == TYPE_SHADER_ASSET {
            diagnostics.push(Diagnostic::warning(
                "signature.required",
                riv_path.display().to_string(),
                1,
                1,
                "Luau or shader content needs a Rive signature for official product runtimes",
            ));
        }
    }
    for finding in splash_findings(&file) {
        diagnostics.push(Diagnostic::warning(
            "splash.present",
            riv_path.display().to_string(),
            1,
            1,
            finding.reason,
        ));
    }

    Ok(ImportReport { diagnostics, file })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn summarize_rml(file: &RivFile) -> String {
    let mut out = String::from("<Rive version=\"1\" kind=\"fragment\">\n");
    for object in &file.objects {
        if object.type_key == TYPE_ARTBOARD {
            let name = object.name().unwrap_or("Main");
            let width = object
                .property(riv_format::PROP_WIDTH)
                .and_then(|p| p.value.as_f32())
                .unwrap_or(0.0);
            let height = object
                .property(riv_format::PROP_HEIGHT)
                .and_then(|p| p.value.as_f32())
                .unwrap_or(0.0);
            out.push_str(&format!(
                "  <Artboard name=\"{name}\" width=\"{width}\" height=\"{height}\"/>\n"
            ));
        }
    }
    out.push_str("</Rive>\n");
    out
}

pub fn agents_md() -> &'static str {
    include_str!("agents_template.md")
}
