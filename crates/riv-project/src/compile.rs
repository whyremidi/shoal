use crate::diagnostic::Diagnostic;
use crate::manifest::load_manifest;
use crate::rml::{parse_project_rml, RmlNode};
use riv_format::{
    is_inserted_splash_name, is_splash_authoring_type, FieldKind, PropertyValue, RivFile,
    RivObject, FORMAT_MAJOR, FORMAT_MINOR, PROP_COLOR, PROP_HEIGHT, PROP_NAME,
    PROP_ORIGIN_X_ARTBOARD, PROP_ORIGIN_Y_ARTBOARD, PROP_PARENT_ID, PROP_PATH_HEIGHT,
    PROP_PATH_ORIGIN_X, PROP_PATH_ORIGIN_Y, PROP_PATH_WIDTH, PROP_WIDTH, PROP_X, PROP_Y,
    TYPE_ARTBOARD, TYPE_BACKBOARD, TYPE_FILL, TYPE_RECTANGLE, TYPE_SHAPE, TYPE_SOLID_COLOR,
};
use std::path::Path;

#[derive(Clone, Debug)]
pub struct CompiledProject {
    pub file: RivFile,
    pub diagnostics: Vec<Diagnostic>,
    pub default_artboard: String,
    /// True when compile reused `preserved/source.riv` from import.
    pub imported: bool,
}

pub fn compile_project(project: &Path) -> CompiledProject {
    let mut diagnostics = Vec::new();
    let manifest = match load_manifest(project) {
        Ok(manifest) => manifest,
        Err(errs) => {
            return CompiledProject {
                file: RivFile::new_empty(),
                diagnostics: errs,
                default_artboard: "Main".into(),
                imported: false,
            };
        }
    };

    let preserved = project.join("preserved/source.riv");
    if preserved.exists() {
        match std::fs::read(&preserved).ok().and_then(|b| riv_format::read_riv(&b).ok()) {
            Some(file) => {
                diagnostics.push(Diagnostic::info(
                    "import.preserved",
                    preserved.display().to_string(),
                    1,
                    1,
                    "export uses the preserved imported file so unknown data stays intact",
                ));
                return CompiledProject {
                    file,
                    diagnostics,
                    default_artboard: manifest.default_artboard,
                    imported: true,
                };
            }
            None => diagnostics.push(Diagnostic::error(
                "import.preserved_unreadable",
                preserved.display().to_string(),
                1,
                1,
                "preserved import bytes could not be read",
            )),
        }
    }

    let scene = parse_project_rml(project);
    diagnostics.extend(scene.diagnostics);
    let mut file = RivFile {
        header: riv_format::Header {
            major: FORMAT_MAJOR,
            minor: FORMAT_MINOR,
            file_id: 0,
            toc: Vec::new(),
        },
        objects: vec![RivObject::new(TYPE_BACKBOARD)],
    };

    let artboards: Vec<&RmlNode> = scene.roots.iter().filter(|n| n.name == "Artboard").collect();
    if artboards.is_empty() {
        diagnostics.push(Diagnostic::error(
            "scene.no_artboard",
            project.display().to_string(),
            1,
            1,
            "project needs at least one Artboard",
        ));
    }

    for root in &scene.roots {
        refuse_authored_splash(root, &mut diagnostics);
    }

    for artboard in artboards {
        compile_artboard(artboard, &mut file, &mut diagnostics);
    }

    if !file
        .objects
        .iter()
        .any(|o| o.type_key == TYPE_ARTBOARD && o.name() == Some(manifest.default_artboard.as_str()))
    {
        diagnostics.push(Diagnostic::error(
            "manifest.default_artboard",
            project.join(crate::PROJECT_MANIFEST).display().to_string(),
            1,
            1,
            format!(
                "default artboard {} was not found",
                manifest.default_artboard
            ),
        ));
    }

    CompiledProject {
        file,
        diagnostics,
        default_artboard: manifest.default_artboard,
        imported: false,
    }
}

fn refuse_authored_splash(node: &RmlNode, diagnostics: &mut Vec<Diagnostic>) {
    if is_splash_authoring_type(&node.name) {
        diagnostics.push(Diagnostic::error(
            "splash.authored",
            node.file.clone(),
            node.line,
            node.column,
            format!(
                "refusing to author {} because this stack does not insert splash, watermark, or Rive branding",
                node.name
            ),
        ));
    }
    if let Some(name) = node.attrs.get("name") {
        if is_inserted_splash_name(name) {
            diagnostics.push(Diagnostic::error(
                "splash.authored",
                node.file.clone(),
                node.line,
                node.column,
                format!(
                    "refusing to author name {name} because this stack does not insert splash, watermark, or Rive branding"
                ),
            ));
        }
    }
    for child in &node.children {
        refuse_authored_splash(child, diagnostics);
    }
}

fn compile_artboard(node: &RmlNode, file: &mut RivFile, diagnostics: &mut Vec<Diagnostic>) {
    let mut artboard = RivObject::new(TYPE_ARTBOARD);
    let name = node.attrs.get("name").cloned().unwrap_or_else(|| "Main".into());
    artboard.set(
        PROP_NAME,
        FieldKind::Bytes,
        PropertyValue::Bytes(name.into_bytes()),
    );
    artboard.set(
        PROP_WIDTH,
        FieldKind::Float,
        PropertyValue::Float(parse_f32(node, "width", 400.0, diagnostics)),
    );
    artboard.set(
        PROP_HEIGHT,
        FieldKind::Float,
        PropertyValue::Float(parse_f32(node, "height", 400.0, diagnostics)),
    );
    artboard.set(
        PROP_ORIGIN_X_ARTBOARD,
        FieldKind::Float,
        PropertyValue::Float(parse_f32(node, "originX", 0.0, diagnostics)),
    );
    artboard.set(
        PROP_ORIGIN_Y_ARTBOARD,
        FieldKind::Float,
        PropertyValue::Float(parse_f32(node, "originY", 0.0, diagnostics)),
    );
    file.objects.push(artboard);

    // Artboard object list index 0 is the artboard itself.
    let mut next_index = 1u64;
    for child in &node.children {
        compile_child(child, 0, &mut next_index, file, diagnostics);
    }
}

fn compile_child(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    diagnostics: &mut Vec<Diagnostic>,
) {
    match node.name.as_str() {
        "Shape" => {
            let index = *next_index;
            *next_index += 1;
            let mut shape = RivObject::new(TYPE_SHAPE);
            set_name(&mut shape, node);
            shape.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            shape.set(
                PROP_X,
                FieldKind::Float,
                PropertyValue::Float(parse_f32(node, "x", 0.0, diagnostics)),
            );
            shape.set(
                PROP_Y,
                FieldKind::Float,
                PropertyValue::Float(parse_f32(node, "y", 0.0, diagnostics)),
            );
            file.objects.push(shape);
            for child in &node.children {
                compile_child(child, index, next_index, file, diagnostics);
            }
        }
        "Rectangle" => {
            *next_index += 1;
            let mut rect = RivObject::new(TYPE_RECTANGLE);
            set_name(&mut rect, node);
            rect.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            rect.set(
                PROP_PATH_WIDTH,
                FieldKind::Float,
                PropertyValue::Float(parse_f32(node, "width", 100.0, diagnostics)),
            );
            rect.set(
                PROP_PATH_HEIGHT,
                FieldKind::Float,
                PropertyValue::Float(parse_f32(node, "height", 100.0, diagnostics)),
            );
            rect.set(
                PROP_PATH_ORIGIN_X,
                FieldKind::Float,
                PropertyValue::Float(parse_f32(node, "originX", 0.5, diagnostics)),
            );
            rect.set(
                PROP_PATH_ORIGIN_Y,
                FieldKind::Float,
                PropertyValue::Float(parse_f32(node, "originY", 0.5, diagnostics)),
            );
            file.objects.push(rect);
        }
        "Fill" => {
            let index = *next_index;
            *next_index += 1;
            let mut fill = RivObject::new(TYPE_FILL);
            set_name(&mut fill, node);
            fill.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            file.objects.push(fill);
            for child in &node.children {
                compile_child(child, index, next_index, file, diagnostics);
            }
        }
        "SolidColor" => {
            *next_index += 1;
            let mut color = RivObject::new(TYPE_SOLID_COLOR);
            set_name(&mut color, node);
            color.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            let raw = node
                .attrs
                .get("colorValue")
                .or_else(|| node.attrs.get("color"))
                .cloned()
                .unwrap_or_else(|| "FF3366FF".into());
            match parse_color(&raw) {
                Some(value) => color.set(PROP_COLOR, FieldKind::Color, PropertyValue::Color(value)),
                None => diagnostics.push(Diagnostic::error(
                    "rml.color",
                    node.file.clone(),
                    node.line,
                    node.column,
                    format!("invalid color {raw}"),
                )),
            }
            file.objects.push(color);
        }
        other => diagnostics.push(Diagnostic::warning(
            "rml.uncompiled",
            node.file.clone(),
            node.line,
            node.column,
            format!("{other} is not authored in Phase 1"),
        )),
    }
}

fn set_name(object: &mut RivObject, node: &RmlNode) {
    if let Some(name) = node.attrs.get("name") {
        object.set(
            PROP_NAME,
            FieldKind::Bytes,
            PropertyValue::Bytes(name.clone().into_bytes()),
        );
    }
}

fn parse_f32(node: &RmlNode, key: &str, default: f32, diagnostics: &mut Vec<Diagnostic>) -> f32 {
    match node.attrs.get(key) {
        None => default,
        Some(value) => match value.parse::<f32>() {
            Ok(v) => v,
            Err(_) => {
                diagnostics.push(Diagnostic::error(
                    "rml.number",
                    node.file.clone(),
                    node.line,
                    node.column,
                    format!("{key} is not a number: {value}"),
                ));
                default
            }
        },
    }
}

fn parse_color(raw: &str) -> Option<u32> {
    let hex = raw.trim().trim_start_matches('#');
    match hex.len() {
        6 => u32::from_str_radix(&format!("FF{hex}"), 16).ok(),
        8 => u32::from_str_radix(hex, 16).ok(),
        _ => None,
    }
}
