use crate::assets::{
    asset_kind, outline_text, parse_psd, parse_svg, read_asset, AssetKind, SvgKind,
};
use crate::audio::{
    asset_declarations, declared_kind, declared_name, declared_volume, is_audio_file, DeclaredAsset,
    PROP_ASSET_ID, PROP_ASSET_NAME, PROP_AUDIO_VOLUME, TYPE_AUDIO_ASSET, TYPE_BLOB_ASSET,
};
use crate::diagnostic::Diagnostic;
use crate::manifest::load_manifest;
use crate::rml::{parse_project_rml, RmlNode};
use riv_format::property_fields::property_field_id;
use riv_format::{
    is_inserted_splash_name, is_splash_authoring_type, FieldKind, PropertyValue, RivFile,
    RivObject, FORMAT_MAJOR, FORMAT_MINOR, PROP_COLOR, PROP_HEIGHT, PROP_NAME,
    PROP_ORIGIN_X_ARTBOARD, PROP_ORIGIN_Y_ARTBOARD, PROP_PARENT_ID, PROP_PATH_HEIGHT,
    PROP_PATH_ORIGIN_X, PROP_PATH_ORIGIN_Y, PROP_PATH_WIDTH, PROP_WIDTH, PROP_X, PROP_Y,
    TYPE_ARTBOARD, TYPE_BACKBOARD, TYPE_FILL, TYPE_RECTANGLE, TYPE_SHAPE, TYPE_SOLID_COLOR,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const TYPE_NODE: u16 = 2;
const TYPE_ELLIPSE: u16 = 4;
const TYPE_STRAIGHT_VERTEX: u16 = 5;
const TYPE_CUBIC_DETACHED: u16 = 6;
const TYPE_TRIANGLE: u16 = 8;
const TYPE_POINTS_PATH: u16 = 16;
const TYPE_RADIAL_GRADIENT: u16 = 17;
const TYPE_GRADIENT_STOP: u16 = 19;
const TYPE_LINEAR_GRADIENT: u16 = 22;
const TYPE_STROKE: u16 = 24;
const TYPE_KEYED_OBJECT: u16 = 25;
const TYPE_KEYED_PROPERTY: u16 = 26;
const TYPE_KEYFRAME_DOUBLE: u16 = 30;
const TYPE_LINEAR_ANIMATION: u16 = 31;
const TYPE_CUBIC_ASYMMETRIC: u16 = 34;
const TYPE_CLIPPING: u16 = 42;
const TYPE_TRIM: u16 = 47;
const TYPE_DRAW_TARGET: u16 = 48;
const TYPE_DRAW_RULES: u16 = 49;
const TYPE_POLYGON: u16 = 51;
const TYPE_STAR: u16 = 52;
const TYPE_NESTED: u16 = 92;
const TYPE_IMAGE: u16 = 100;
const TYPE_IMAGE_ASSET: u16 = 105;
const TYPE_FILE_CONTENTS: u16 = 106;
const TYPE_ANGULAR: u16 = 1089;
const TYPE_PAINT_IMAGE: u16 = 113;
const TYPE_TEXT: u16 = 134;
const TYPE_TEXT_RUN: u16 = 135;
const TYPE_TEXT_STYLE: u16 = 137;
const TYPE_FONT_ASSET: u16 = 141;
const TYPE_SOLO: u16 = 147;
const TYPE_TEXT_MODIFIER: u16 = 159;
const TYPE_TEXT_MODIFIER_RANGE: u16 = 158;
const TYPE_TEXT_INPUT_TEXT: u16 = 572;
const TYPE_TEXT_INPUT_CURSOR: u16 = 571;
const TYPE_NSLICER: u16 = 493;
const TYPE_AXIS: u16 = 492;
const TYPE_DASH_PATH: u16 = 506;
const TYPE_DASH: u16 = 507;
const TYPE_FEATHER: u16 = 533;
const TYPE_FOLLOW_PATH: u16 = 547;
const TYPE_TEXT_INPUT: u16 = 569;
const TYPE_TARGET_EFFECT: u16 = 644;
const TYPE_GROUP_EFFECT: u16 = 645;

#[derive(Clone, Debug)]
pub struct CompiledProject {
    pub file: RivFile,
    pub diagnostics: Vec<Diagnostic>,
    pub default_artboard: String,
    /// True when compile reused `preserved/source.riv` from import.
    pub imported: bool,
}

pub(crate) struct AssetSlot {
    pub(crate) index: u64,
    pub(crate) kind: AssetKind,
    pub(crate) bytes: Vec<u8>,
}

pub(crate) struct Ctx<'a> {
    pub(crate) project: &'a Path,
    pub(crate) diagnostics: &'a mut Vec<Diagnostic>,
    pub(crate) names: BTreeMap<String, u64>,
    pub(crate) object_ids: BTreeMap<String, u64>,
    pub(crate) assets: BTreeMap<String, AssetSlot>,
    pub(crate) data: crate::data::DataIndex,
    pub(crate) artboards: BTreeMap<String, u64>,
    pub(crate) view_models: BTreeMap<String, u64>,
    pub(crate) list_properties: BTreeMap<String, u64>,
    pub(crate) pending: Vec<Pending>,
    pub(crate) artboard: String,
    pub(crate) animations: Vec<String>,
    pub(crate) machines: Vec<String>,
    pub(crate) inputs: BTreeMap<String, Vec<String>>,
    pub(crate) states: BTreeMap<String, Vec<String>>,
    pub(crate) artboard_animations: BTreeMap<String, Vec<String>>,
    pub(crate) artboard_machines: BTreeMap<String, Vec<String>>,
    pub(crate) nested_artboard: String,
}

pub(crate) enum Pending {
    Id { object: usize, key: u16, name: String, node: RmlNode },
    Asset { object: usize, key: u16, name: String, node: RmlNode },
    Artboard { object: usize, key: u16, name: String, node: RmlNode },
    Animation { object: usize, key: u16, name: String, artboard: String, node: RmlNode },
    Machine { object: usize, key: u16, name: String, artboard: String, node: RmlNode },
    Input { object: usize, key: u16, name: String, machine: String, artboard: String, node: RmlNode },
    State { object: usize, key: u16, name: String, layer: String, artboard: String, node: RmlNode },
    NestedAnimation { object: usize, key: u16, name: String, artboard: String, node: RmlNode },
    NestedMachine { object: usize, key: u16, name: String, artboard: String, node: RmlNode },
    ListSource { object: usize, key: u16, name: String, node: RmlNode },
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

    let mut artboards: Vec<&RmlNode> = scene.roots.iter().filter(|n| n.name == "Artboard").collect();
    artboards.sort_by_key(|node| {
        node.attrs
            .get("name")
            .map(|name| name != &manifest.default_artboard)
            .unwrap_or(true)
    });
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

    let mut ctx = Ctx {
        project,
        diagnostics: &mut diagnostics,
        names: BTreeMap::new(),
        object_ids: BTreeMap::new(),
        assets: BTreeMap::new(),
        artboards: BTreeMap::new(),
        view_models: BTreeMap::new(),
        list_properties: BTreeMap::new(),
        pending: Vec::new(),
        artboard: String::new(),
        animations: Vec::new(),
        machines: Vec::new(),
        inputs: BTreeMap::new(),
        states: BTreeMap::new(),
        artboard_animations: BTreeMap::new(),
        artboard_machines: BTreeMap::new(),
        nested_artboard: String::new(),
        data: crate::data::DataIndex::default(),
    };
    collect_assets(&scene.roots, &mut ctx, &mut file);
    crate::layout::compile_view_models(&scene.roots, &mut file, &mut ctx);
    for (index, artboard) in artboards.iter().enumerate() {
        let name = artboard
            .attrs
            .get("name")
            .cloned()
            .unwrap_or_else(|| "Main".into());
        ctx.artboards.insert(name, index as u64);
    }
    crate::data::compile_file_roots(&scene.roots, &mut file, &mut ctx);
    for artboard in &artboards {
        compile_artboard(artboard, &mut file, &mut ctx);
    }
    crate::data::resolve_list_item_instances(&mut file, &mut ctx);
    resolve_pending(&mut file, &mut ctx);

    if !file
        .objects
        .iter()
        .any(|o| o.type_key == TYPE_ARTBOARD && o.name() == Some(manifest.default_artboard.as_str()))
    {
        diagnostics.push(Diagnostic::error(
            "manifest.default_artboard",
            crate::manifest::manifest_path(project).display().to_string(),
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

fn collect_assets(nodes: &[RmlNode], ctx: &mut Ctx, file: &mut RivFile) {
    let mut names = Vec::new();
    fn walk(node: &RmlNode, names: &mut Vec<String>) {
        for key in ["asset", "font"] {
            if let Some(value) = node.attrs.get(key) {
                if !names.contains(value) {
                    names.push(value.clone());
                }
            }
        }
        for child in &node.children {
            walk(child, names);
        }
    }
    for node in nodes {
        walk(node, &mut names);
    }
    names.sort();
    let declarations = asset_declarations(nodes);
    for name in names {
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".svg") || lower.ends_with(".psd") {
            continue;
        }
        let declared = declared_kind(&declarations, &name);
        let kind = if declared == Some(DeclaredAsset::Blob) {
            AssetKind::Blob
        } else if declared == Some(DeclaredAsset::Audio) || is_audio_file(&name) {
            AssetKind::Audio
        } else if let Some(kind) = asset_kind(&name) {
            kind
        } else {
            ctx.diagnostics.push(Diagnostic::error(
                "asset.unsupported",
                name.clone(),
                1,
                1,
                format!("asset {name} is not a supported image, font, audio, or blob"),
            ));
            continue;
        };
        let Some(loaded) = read_asset(ctx.project, &name, ctx.diagnostics) else {
            continue;
        };
        let embed = !referenced_asset(nodes, &name);
        let index = ctx.assets.len() as u64;
        let type_key = match kind {
            AssetKind::Font => TYPE_FONT_ASSET,
            AssetKind::Audio => TYPE_AUDIO_ASSET,
            AssetKind::Blob => TYPE_BLOB_ASSET,
            AssetKind::Image => TYPE_IMAGE_ASSET,
        };
        let mut asset = RivObject::new(type_key);
        let display_name = declared_name(&declarations, &name);
        let asset_name = referenced_file_asset_name(
            kind,
            embed,
            display_name.as_deref(),
            &loaded.name,
        );
        asset.set(
            PROP_ASSET_NAME,
            FieldKind::Bytes,
            PropertyValue::Bytes(asset_name.into_bytes()),
        );
        asset.set(PROP_ASSET_ID, FieldKind::Uint, PropertyValue::Uint(index));
        if kind == AssetKind::Audio {
            let volume = declared_volume(&declarations, &name).unwrap_or(1.0);
            asset.set(
                PROP_AUDIO_VOLUME,
                FieldKind::Float,
                PropertyValue::Float(volume),
            );
        }
        file.objects.push(asset);
        if embed {
            let mut contents = RivObject::new(TYPE_FILE_CONTENTS);
            contents.set(212, FieldKind::Bytes, PropertyValue::Bytes(loaded.bytes.clone()));
            file.objects.push(contents);
        }
        ctx.assets.insert(
            name,
            AssetSlot {
                index,
                kind,
                bytes: loaded.bytes,
            },
        );
    }
}

/// Referenced audio and blobs omit bytes, so the stored name must still lead
/// the loader to the source file. A display name that is the file name or its
/// stem stays. Any other display name is replaced with the source file name.
fn referenced_file_asset_name(
    kind: AssetKind,
    embed: bool,
    display_name: Option<&str>,
    file_name: &str,
) -> String {
    let display = display_name.unwrap_or(file_name);
    if embed || (kind != AssetKind::Audio && kind != AssetKind::Blob) {
        return display.to_string();
    }
    let stem = Path::new(file_name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(file_name);
    if display == file_name || display == stem {
        display.to_string()
    } else {
        file_name.to_string()
    }
}

fn referenced_asset(nodes: &[RmlNode], name: &str) -> bool {
    fn walk(node: &RmlNode, name: &str) -> bool {
        let matches_asset = node.attrs.get("asset").map(String::as_str) == Some(name)
            || node.attrs.get("font").map(String::as_str) == Some(name);
        if matches_asset && node.attrs.get("embed").map(String::as_str) == Some("false") {
            return true;
        }
        node.children.iter().any(|child| walk(child, name))
    }
    nodes.iter().any(|node| walk(node, name))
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

fn compile_artboard(node: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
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
        PropertyValue::Float(parse_f32(node, "width", 400.0, ctx.diagnostics)),
    );
    artboard.set(
        PROP_HEIGHT,
        FieldKind::Float,
        PropertyValue::Float(parse_f32(node, "height", 400.0, ctx.diagnostics)),
    );
    artboard.set(
        PROP_ORIGIN_X_ARTBOARD,
        FieldKind::Float,
        PropertyValue::Float(parse_f32(node, "originX", 0.0, ctx.diagnostics)),
    );
    artboard.set(
        PROP_ORIGIN_Y_ARTBOARD,
        FieldKind::Float,
        PropertyValue::Float(parse_f32(node, "originY", 0.0, ctx.diagnostics)),
    );
    let artboard_object = file.objects.len();
    file.objects.push(artboard);
    crate::data::bind_artboard(node, artboard_object, file, ctx);

    // Artboard object list index 0 is the artboard itself.
    let mut next_index = 1u64;
    ctx.names.clear();
    ctx.artboard = name_for_ctx(node);
    ctx.animations.clear();
    ctx.machines.clear();
    ctx.inputs.clear();
    ctx.states.clear();
    for child in &node.children {
        if child.name == "LinearAnimation" || child.name == "StateMachine" {
            continue;
        }
        if crate::data::is_bind_node(child) {
            continue;
        }
        compile_child(child, 0, &mut next_index, file, ctx);
    }
    for child in &node.children {
        if child.name == "LinearAnimation" {
            crate::phase3::compile_animation(child, file, ctx);
        }
    }
    for child in &node.children {
        if child.name == "StateMachine" {
            crate::phase3::compile_state_machine(child, file, ctx);
        }
    }
    if let Some(machine) = node.attrs.get("defaultStateMachine") {
        ctx.pending.push(Pending::Machine {
            object: artboard_object,
            key: 236,
            name: machine.clone(),
            artboard: ctx.artboard.clone(),
            node: node.clone(),
        });
    } else if !ctx.machines.is_empty() {
        set_uint(file, artboard_object, 236, 0);
    }
    crate::layout::finish_artboard(node, artboard_object, &mut next_index, file, ctx);
    ctx.artboard_animations.insert(ctx.artboard.clone(), ctx.animations.clone());
    ctx.artboard_machines.insert(ctx.artboard.clone(), ctx.machines.clone());
}

fn name_for_ctx(node: &RmlNode) -> String {
    node.attrs.get("name").cloned().unwrap_or_else(|| "Main".into())
}

pub(crate) fn compile_child(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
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
                PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)),
            );
            shape.set(
                PROP_Y,
                FieldKind::Float,
                PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)),
            );
            apply_transform(&mut shape, node, ctx);
            remember(&mut shape, node, index, ctx);
            file.objects.push(shape);
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_child(child, index, next_index, file, ctx);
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
                PropertyValue::Float(parse_f32(node, "width", 100.0, ctx.diagnostics)),
            );
            rect.set(
                PROP_PATH_HEIGHT,
                FieldKind::Float,
                PropertyValue::Float(parse_f32(node, "height", 100.0, ctx.diagnostics)),
            );
            rect.set(
                PROP_PATH_ORIGIN_X,
                FieldKind::Float,
                PropertyValue::Float(parse_f32(node, "originX", 0.5, ctx.diagnostics)),
            );
            rect.set(
                PROP_PATH_ORIGIN_Y,
                FieldKind::Float,
                PropertyValue::Float(parse_f32(node, "originY", 0.5, ctx.diagnostics)),
            );
            if node.attrs.contains_key("cornerRadius") {
                let radius = parse_f32(node, "cornerRadius", 0.0, ctx.diagnostics);
                for key in [31, 161, 162, 163] {
                    rect.set(key, FieldKind::Float, PropertyValue::Float(radius));
                }
            }
            file.objects.push(rect);
            crate::data::compile_bind_children(node, "Rectangle", file, ctx);
        }
        "Fill" => {
            let index = *next_index;
            *next_index += 1;
            let mut fill = RivObject::new(TYPE_FILL);
            set_name(&mut fill, node);
            fill.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            if let Some(rule) = node.attrs.get("fillRule") {
                fill.set(40, FieldKind::Uint, PropertyValue::Uint(rule.parse().unwrap_or(0)));
            }
            apply_paint_attrs(&mut fill, node, ctx);
            remember(&mut fill, node, index, ctx);
            file.objects.push(fill);
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_child(child, index, next_index, file, ctx);
            }
            ensure_image_paint_color(index, next_index, file);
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
                None => ctx.diagnostics.push(Diagnostic::error(
                    "rml.color",
                    node.file.clone(),
                    node.line,
                    node.column,
                    format!("invalid color {raw}"),
                )),
            }
            file.objects.push(color);
            crate::data::compile_bind_children(node, "SolidColor", file, ctx);
        }
        "Node" | "Group" => {
            emit_container(node, TYPE_NODE, parent_id, next_index, file, ctx, true);
        }
        "Solo" => {
            let object_index = file.objects.len();
            emit_container(node, TYPE_SOLO, parent_id, next_index, file, ctx, true);
            if let Some(active) = node.attrs.get("active") {
                ctx.pending.push(Pending::Id {
                    object: object_index,
                    key: 296,
                    name: active.clone(),
                    node: node.clone(),
                });
            }
        }
        "Ellipse" | "Triangle" | "Polygon" | "Star" => {
            let type_key = match node.name.as_str() {
                "Ellipse" => TYPE_ELLIPSE,
                "Triangle" => TYPE_TRIANGLE,
                "Polygon" => TYPE_POLYGON,
                _ => TYPE_STAR,
            };
            *next_index += 1;
            let mut path = RivObject::new(type_key);
            set_name(&mut path, node);
            path.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            path.set(20, FieldKind::Float, PropertyValue::Float(parse_f32(node, "width", 100.0, ctx.diagnostics)));
            path.set(21, FieldKind::Float, PropertyValue::Float(parse_f32(node, "height", 100.0, ctx.diagnostics)));
            path.set(123, FieldKind::Float, PropertyValue::Float(parse_f32(node, "originX", 0.5, ctx.diagnostics)));
            path.set(124, FieldKind::Float, PropertyValue::Float(parse_f32(node, "originY", 0.5, ctx.diagnostics)));
            if node.name == "Polygon" || node.name == "Star" {
                path.set(125, FieldKind::Uint, PropertyValue::Uint(parse_f32(node, "points", 5.0, ctx.diagnostics) as u64));
            }
            if node.attrs.contains_key("cornerRadius") {
                path.set(126, FieldKind::Float, PropertyValue::Float(parse_f32(node, "cornerRadius", 0.0, ctx.diagnostics)));
            }
            if node.name == "Star" {
                path.set(127, FieldKind::Float, PropertyValue::Float(parse_f32(node, "innerRadius", 0.5, ctx.diagnostics)));
            }
            file.objects.push(path);
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
        }
        "PointsPath" => {
            let index = *next_index;
            *next_index += 1;
            let mut path = RivObject::new(TYPE_POINTS_PATH);
            set_name(&mut path, node);
            path.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            let closed = node.attrs.get("isClosed").map(|v| v != "false").unwrap_or(true);
            path.set(32, FieldKind::Bool, PropertyValue::Bool(closed));
            remember(&mut path, node, index, ctx);
            file.objects.push(path);
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_child(child, index, next_index, file, ctx);
            }
        }
        "StraightVertex" | "CubicDetachedVertex" | "CubicAsymmetricVertex" => {
            *next_index += 1;
            let type_key = match node.name.as_str() {
                "StraightVertex" => TYPE_STRAIGHT_VERTEX,
                "CubicDetachedVertex" => TYPE_CUBIC_DETACHED,
                _ => TYPE_CUBIC_ASYMMETRIC,
            };
            let mut vertex = RivObject::new(type_key);
            set_name(&mut vertex, node);
            vertex.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            vertex.set(24, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)));
            vertex.set(25, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)));
            if node.name == "StraightVertex" && node.attrs.contains_key("radius") {
                vertex.set(26, FieldKind::Float, PropertyValue::Float(parse_f32(node, "radius", 0.0, ctx.diagnostics)));
            }
            if node.name == "CubicDetachedVertex" {
                vertex.set(84, FieldKind::Float, PropertyValue::Float(parse_f32(node, "inRotation", 0.0, ctx.diagnostics)));
                vertex.set(85, FieldKind::Float, PropertyValue::Float(parse_f32(node, "inDistance", 0.0, ctx.diagnostics)));
                vertex.set(86, FieldKind::Float, PropertyValue::Float(parse_f32(node, "outRotation", 0.0, ctx.diagnostics)));
                vertex.set(87, FieldKind::Float, PropertyValue::Float(parse_f32(node, "outDistance", 0.0, ctx.diagnostics)));
            }
            if node.name == "CubicAsymmetricVertex" {
                vertex.set(79, FieldKind::Float, PropertyValue::Float(parse_f32(node, "rotation", 0.0, ctx.diagnostics)));
                vertex.set(80, FieldKind::Float, PropertyValue::Float(parse_f32(node, "inDistance", 0.0, ctx.diagnostics)));
                vertex.set(81, FieldKind::Float, PropertyValue::Float(parse_f32(node, "outDistance", 0.0, ctx.diagnostics)));
            }
            let index = *next_index - 1;
            remember(&mut vertex, node, index, ctx);
            file.objects.push(vertex);
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_child(child, index, next_index, file, ctx);
            }
        }
        "Stroke" => {
            let index = emit_paint_shell(node, TYPE_STROKE, parent_id, next_index, file, ctx);
            let object = file.objects.last_mut().unwrap();
            object.set(47, FieldKind::Float, PropertyValue::Float(parse_f32(node, "thickness", 1.0, ctx.diagnostics)));
            if let Some(cap) = node.attrs.get("cap") {
                object.set(48, FieldKind::Uint, PropertyValue::Uint(stroke_cap(cap)));
            }
            if let Some(join) = node.attrs.get("join") {
                object.set(49, FieldKind::Uint, PropertyValue::Uint(stroke_join(join)));
            }
            if let Some(position) = node.attrs.get("position") {
                let value = match position.as_str() {
                    "inner" => 1,
                    "outer" => 2,
                    _ => 0,
                };
                object.set(470, FieldKind::Uint, PropertyValue::Uint(value));
            }
            apply_paint_attrs(object, node, ctx);
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_child(child, index, next_index, file, ctx);
            }
            ensure_image_paint_color(index, next_index, file);
        }
        "LinearGradient" | "RadialGradient" | "AngularGradient" => {
            let type_key = match node.name.as_str() {
                "RadialGradient" => TYPE_RADIAL_GRADIENT,
                "AngularGradient" => TYPE_ANGULAR,
                _ => TYPE_LINEAR_GRADIENT,
            };
            let index = *next_index;
            *next_index += 1;
            let mut gradient = RivObject::new(type_key);
            set_name(&mut gradient, node);
            gradient.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            gradient.set(42, FieldKind::Float, PropertyValue::Float(parse_f32(node, "startX", 0.0, ctx.diagnostics)));
            gradient.set(33, FieldKind::Float, PropertyValue::Float(parse_f32(node, "startY", 0.0, ctx.diagnostics)));
            gradient.set(34, FieldKind::Float, PropertyValue::Float(parse_f32(node, "endX", 100.0, ctx.diagnostics)));
            gradient.set(35, FieldKind::Float, PropertyValue::Float(parse_f32(node, "endY", 0.0, ctx.diagnostics)));
            remember(&mut gradient, node, index, ctx);
            file.objects.push(gradient);
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_child(child, index, next_index, file, ctx);
            }
        }
        "GradientStop" => {
            *next_index += 1;
            let mut stop = RivObject::new(TYPE_GRADIENT_STOP);
            set_name(&mut stop, node);
            stop.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            let raw = node.attrs.get("colorValue").or_else(|| node.attrs.get("color")).cloned().unwrap_or_else(|| "FFFFFFFF".into());
            if let Some(value) = parse_color(&raw) {
                stop.set(38, FieldKind::Color, PropertyValue::Color(value));
            }
            stop.set(39, FieldKind::Float, PropertyValue::Float(parse_f32(node, "position", 0.0, ctx.diagnostics)));
            file.objects.push(stop);
            crate::data::compile_bind_children(node, "GradientStop", file, ctx);
        }
        "PaintImage" => {
            let index = *next_index;
            *next_index += 1;
            let mut paint = RivObject::new(TYPE_PAINT_IMAGE);
            set_name(&mut paint, node);
            paint.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            let object_index = file.objects.len();
            file.objects.push(paint);
            if let Some(asset) = node.attrs.get("asset") {
                ctx.pending.push(Pending::Asset { object: object_index, key: 415, name: asset.clone(), node: node.clone() });
            }
            if let Some(artboard) = node.attrs.get("artboard") {
                ctx.pending.push(Pending::Artboard { object: object_index, key: 487, name: artboard.clone(), node: node.clone() });
            }
            crate::data::compile_bind_children(node, "PaintImage", file, ctx);
            let _ = index;
        }
        "ClippingShape" => {
            *next_index += 1;
            let mut clip = RivObject::new(TYPE_CLIPPING);
            set_name(&mut clip, node);
            clip.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            let object_index = file.objects.len();
            file.objects.push(clip);
            if let Some(source) = node.attrs.get("source") {
                ctx.pending.push(Pending::Id { object: object_index, key: 92, name: source.clone(), node: node.clone() });
            }
            if let Some(rule) = node.attrs.get("fillRule") {
                file.objects[object_index].set(93, FieldKind::Uint, PropertyValue::Uint(rule.parse().unwrap_or(0)));
            }
            if let Some(visible) = node.attrs.get("isVisible") {
                file.objects[object_index].set(94, FieldKind::Bool, PropertyValue::Bool(visible != "false" && visible != "0"));
            }
            crate::data::compile_bind_children(node, "ClippingShape", file, ctx);
        }
        "TrimPath" => {
            let index = *next_index;
            *next_index += 1;
            let mut trim = RivObject::new(TYPE_TRIM);
            set_name(&mut trim, node);
            trim.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            trim.set(114, FieldKind::Float, PropertyValue::Float(parse_f32(node, "start", 0.0, ctx.diagnostics)));
            trim.set(115, FieldKind::Float, PropertyValue::Float(parse_f32(node, "end", 1.0, ctx.diagnostics)));
            trim.set(116, FieldKind::Float, PropertyValue::Float(parse_f32(node, "offset", 0.0, ctx.diagnostics)));
            trim.set(117, FieldKind::Uint, PropertyValue::Uint(trim_mode(node, ctx.diagnostics)));
            file.objects.push(trim);
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_child(child, index, next_index, file, ctx);
            }
        }
        "DashPath" => {
            let index = *next_index;
            *next_index += 1;
            let mut dash = RivObject::new(TYPE_DASH_PATH);
            set_name(&mut dash, node);
            dash.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            dash.set(690, FieldKind::Float, PropertyValue::Float(parse_f32(node, "offset", 0.0, ctx.diagnostics)));
            file.objects.push(dash);
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_child(child, index, next_index, file, ctx);
            }
        }
        "Dash" => {
            *next_index += 1;
            let mut dash = RivObject::new(TYPE_DASH);
            set_name(&mut dash, node);
            dash.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            dash.set(692, FieldKind::Float, PropertyValue::Float(parse_f32(node, "length", 10.0, ctx.diagnostics)));
            file.objects.push(dash);
            crate::data::compile_bind_children(node, "Dash", file, ctx);
        }
        "Feather" => {
            *next_index += 1;
            let mut feather = RivObject::new(TYPE_FEATHER);
            set_name(&mut feather, node);
            feather.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            feather.set(749, FieldKind::Float, PropertyValue::Float(parse_f32(node, "strength", 1.0, ctx.diagnostics)));
            if let Some(space) = node.attrs.get("space") {
                let value = match space.as_str() {
                    "local" => 1,
                    "world" => 0,
                    other => other.parse().unwrap_or(0),
                };
                feather.set(748, FieldKind::Uint, PropertyValue::Uint(value));
            }
            if node.attrs.contains_key("offsetX") {
                feather.set(750, FieldKind::Float, PropertyValue::Float(parse_f32(node, "offsetX", 0.0, ctx.diagnostics)));
            }
            if node.attrs.contains_key("offsetY") {
                feather.set(751, FieldKind::Float, PropertyValue::Float(parse_f32(node, "offsetY", 0.0, ctx.diagnostics)));
            }
            if let Some(inner) = node.attrs.get("inner") {
                feather.set(752, FieldKind::Bool, PropertyValue::Bool(inner != "false" && inner != "0"));
            }
            file.objects.push(feather);
            crate::data::compile_bind_children(node, "Feather", file, ctx);
        }
        "BitmapCache" => {
            *next_index += 1;
            let mut cache = RivObject::new(136);
            set_name(&mut cache, node);
            cache.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            if node.attrs.contains_key("resolution") {
                cache.set(417, FieldKind::Float, PropertyValue::Float(parse_f32(node, "resolution", 1.0, ctx.diagnostics)));
            }
            if let Some(flags) = node.attrs.get("cacheFlags") {
                cache.set(418, FieldKind::Uint, PropertyValue::Uint(flags.parse().unwrap_or(1)));
            }
            file.objects.push(cache);
            crate::data::compile_bind_children(node, "BitmapCache", file, ctx);
        }
        "LayerMask" => {
            *next_index += 1;
            let mut mask = RivObject::new(154);
            set_name(&mut mask, node);
            mask.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            if let Some(flags) = node.attrs.get("maskFlags") {
                mask.set(460, FieldKind::Uint, PropertyValue::Uint(flags.parse().unwrap_or(4)));
            }
            if node.attrs.contains_key("resolution") {
                mask.set(458, FieldKind::Float, PropertyValue::Float(parse_f32(node, "resolution", 1.0, ctx.diagnostics)));
            }
            let object_index = file.objects.len();
            file.objects.push(mask);
            if let Some(source) = node.attrs.get("source") {
                ctx.pending.push(Pending::Id { object: object_index, key: 459, name: source.clone(), node: node.clone() });
            }
            crate::data::compile_bind_children(node, "LayerMask", file, ctx);
        }
        "GroupEffect" => {
            let index = *next_index;
            *next_index += 1;
            let mut group = RivObject::new(TYPE_GROUP_EFFECT);
            set_name(&mut group, node);
            group.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            remember(&mut group, node, index, ctx);
            file.objects.push(group);
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_child(child, index, next_index, file, ctx);
            }
        }
        "TargetEffect" => {
            *next_index += 1;
            let mut target = RivObject::new(TYPE_TARGET_EFFECT);
            set_name(&mut target, node);
            target.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            let object_index = file.objects.len();
            remember(&mut target, node, *next_index - 1, ctx);
            file.objects.push(target);
            if let Some(name) = node.attrs.get("target") {
                ctx.pending.push(Pending::Id { object: object_index, key: 922, name: name.clone(), node: node.clone() });
            }
            crate::data::compile_bind_children(node, "TargetEffect", file, ctx);
        }
        "DrawRules" => {
            let index = *next_index;
            *next_index += 1;
            let mut rules = RivObject::new(TYPE_DRAW_RULES);
            set_name(&mut rules, node);
            rules.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            remember(&mut rules, node, index, ctx);
            let object_index = file.objects.len();
            file.objects.push(rules);
            if let Some(name) = node.attrs.get("target") {
                ctx.pending.push(Pending::Id { object: object_index, key: 121, name: name.clone(), node: node.clone() });
            }
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_child(child, index, next_index, file, ctx);
            }
        }
        "DrawTarget" => {
            let index = *next_index;
            *next_index += 1;
            let mut target = RivObject::new(TYPE_DRAW_TARGET);
            set_name(&mut target, node);
            target.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            if let Some(placement) = node.attrs.get("placement") {
                let value = match placement.as_str() {
                    "after" => 1,
                    "before" => 0,
                    other => other.parse().unwrap_or(0),
                };
                target.set(120, FieldKind::Uint, PropertyValue::Uint(value));
            }
            remember(&mut target, node, index, ctx);
            let object_index = file.objects.len();
            file.objects.push(target);
            if let Some(name) = node.attrs.get("target") {
                ctx.pending.push(Pending::Id { object: object_index, key: 119, name: name.clone(), node: node.clone() });
            }
            crate::data::compile_bind_children(node, "DrawTarget", file, ctx);
        }
        "NestedArtboard" => {
            let index = *next_index;
            *next_index += 1;
            let mut nested = RivObject::new(TYPE_NESTED);
            set_name(&mut nested, node);
            nested.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            nested.set(PROP_X, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)));
            nested.set(PROP_Y, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)));
            remember(&mut nested, node, index, ctx);
            let object_index = file.objects.len();
            file.objects.push(nested);
            if let Some(name) = node.attrs.get("artboard") {
                ctx.pending.push(Pending::Artboard { object: object_index, key: 197, name: name.clone(), node: node.clone() });
            }
            if node.attrs.get("isStateful").map(String::as_str) == Some("true") {
                file.objects[object_index].set(1014, riv_format::FieldKind::Bool, PropertyValue::Bool(true));
            }
            crate::data::compile_bind_children(node, "NestedArtboard", file, ctx);
            let previous = ctx.nested_artboard.clone();
            ctx.nested_artboard = node.attrs.get("artboard").cloned().unwrap_or_default();
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_child(child, index, next_index, file, ctx);
            }
            ctx.nested_artboard = previous;
        }
        "Image" => {
            let index = *next_index;
            *next_index += 1;
            let mut image = RivObject::new(TYPE_IMAGE);
            set_name(&mut image, node);
            image.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            image.set(PROP_X, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)));
            image.set(PROP_Y, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)));
            remember(&mut image, node, index, ctx);
            let object_index = file.objects.len();
            file.objects.push(image);
            if let Some(asset) = node.attrs.get("asset") {
                ctx.pending.push(Pending::Asset { object: object_index, key: 206, name: asset.clone(), node: node.clone() });
            }
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_child(child, index, next_index, file, ctx);
            }
        }
        "NSlicer" => {
            let index = emit_container(node, TYPE_NSLICER, parent_id, next_index, file, ctx, false);
            let _ = index;
        }
        "Axis" => {
            *next_index += 1;
            let mut axis = RivObject::new(TYPE_AXIS);
            set_name(&mut axis, node);
            axis.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            axis.set(675, FieldKind::Float, PropertyValue::Float(parse_f32(node, "offset", 0.0, ctx.diagnostics)));
            let normalized = node.attrs.get("normalized").map(|v| v != "false").unwrap_or(true);
            axis.set(676, FieldKind::Bool, PropertyValue::Bool(normalized));
            file.objects.push(axis);
            crate::data::compile_bind_children(node, "Axis", file, ctx);
        }
        "Text" => compile_text(node, parent_id, next_index, file, ctx),
        "TextValueRun" => {
            *next_index += 1;
            let mut run = RivObject::new(TYPE_TEXT_RUN);
            set_name(&mut run, node);
            run.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            let text = node.attrs.get("text").cloned().unwrap_or_default();
            run.set(268, FieldKind::Bytes, PropertyValue::Bytes(text.into_bytes()));
            let object_index = file.objects.len();
            file.objects.push(run);
            if let Some(style) = node.attrs.get("style") {
                ctx.pending.push(Pending::Id { object: object_index, key: 272, name: style.clone(), node: node.clone() });
            }
            crate::data::compile_bind_children(node, "TextValueRun", file, ctx);
        }
        "TextStylePaint" => {
            let index = *next_index;
            *next_index += 1;
            let mut style = RivObject::new(TYPE_TEXT_STYLE);
            set_name(&mut style, node);
            style.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            style.set(274, FieldKind::Float, PropertyValue::Float(parse_f32(node, "fontSize", 16.0, ctx.diagnostics)));
            remember(&mut style, node, index, ctx);
            let object_index = file.objects.len();
            file.objects.push(style);
            if let Some(font) = node.attrs.get("font") {
                ctx.pending.push(Pending::Asset { object: object_index, key: 279, name: font.clone(), node: node.clone() });
            }
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_child(child, index, next_index, file, ctx);
            }
        }
        "TextModifierGroup" => {
            let index = emit_container(node, TYPE_TEXT_MODIFIER, parent_id, next_index, file, ctx, false);
            if !node.children.iter().any(|child| child.name == "TextModifierRange") {
                *next_index += 1;
                let mut range = RivObject::new(TYPE_TEXT_MODIFIER_RANGE);
                range.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(index));
                range.set(327, FieldKind::Float, PropertyValue::Float(0.0));
                range.set(336, FieldKind::Float, PropertyValue::Float(1.0));
                range.set(334, FieldKind::Float, PropertyValue::Float(1.0));
                file.objects.push(range);
            }
        }
        "TextModifierRange" => {
            *next_index += 1;
            let mut range = RivObject::new(TYPE_TEXT_MODIFIER_RANGE);
            set_name(&mut range, node);
            range.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            range.set(327, FieldKind::Float, PropertyValue::Float(parse_f32(node, "modifyFrom", 0.0, ctx.diagnostics)));
            range.set(336, FieldKind::Float, PropertyValue::Float(parse_f32(node, "modifyTo", 1.0, ctx.diagnostics)));
            range.set(334, FieldKind::Float, PropertyValue::Float(parse_f32(node, "strength", 1.0, ctx.diagnostics)));
            file.objects.push(range);
            crate::data::compile_bind_children(node, "TextModifierRange", file, ctx);
        }
        "TextFollowPathModifier" => {
            *next_index += 1;
            let mut modifier = RivObject::new(TYPE_FOLLOW_PATH);
            set_name(&mut modifier, node);
            modifier.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            modifier.set(783, FieldKind::Float, PropertyValue::Float(parse_f32(node, "start", 0.0, ctx.diagnostics)));
            modifier.set(784, FieldKind::Float, PropertyValue::Float(parse_f32(node, "end", 1.0, ctx.diagnostics)));
            modifier.set(785, FieldKind::Float, PropertyValue::Float(parse_f32(node, "strength", 1.0, ctx.diagnostics)));
            let object_index = file.objects.len();
            file.objects.push(modifier);
            if let Some(target) = node.attrs.get("target") {
                ctx.pending.push(Pending::Id { object: object_index, key: 778, name: target.clone(), node: node.clone() });
            }
            crate::data::compile_bind_children(node, "TextFollowPathModifier", file, ctx);
        }
        "TextInput" => compile_text_input(node, parent_id, next_index, file, ctx),
        "TextInputText" | "TextInputCursor" => {
            let type_key = if node.name == "TextInputText" {
                TYPE_TEXT_INPUT_TEXT
            } else {
                TYPE_TEXT_INPUT_CURSOR
            };
            let index = emit_container(node, type_key, parent_id, next_index, file, ctx, false);
            let _ = index;
        }
        "Svg" => compile_svg(node, parent_id, next_index, file, ctx),
        "Psd" => compile_psd(node, parent_id, next_index, file, ctx),
        other if crate::layout::compile_child(node, parent_id, next_index, file, ctx) => {
            let _ = other;
        }
        other if crate::audio::compile_child(node, parent_id, next_index, file, ctx) => {
            let _ = other;
        }
        other if crate::phase3::compile_child(node, parent_id, next_index, file, ctx) => {
            let _ = other;
        }
        other if crate::data::compile_artboard_child(node, parent_id, next_index, file, ctx) => {
            let _ = other;
        }
        other => ctx.diagnostics.push(Diagnostic::warning(
            "rml.uncompiled",
            node.file.clone(),
            node.line,
            node.column,
            format!("{other} is not authored yet"),
        )),
    }
}

fn compile_text(node: &RmlNode, parent_id: u64, next_index: &mut u64, file: &mut RivFile, ctx: &mut Ctx) {
    if node.attrs.get("convert").map(String::as_str) == Some("shapes") {
        convert_text_to_shapes(node, parent_id, next_index, file, ctx);
        return;
    }
    let index = *next_index;
    *next_index += 1;
    let mut text = RivObject::new(TYPE_TEXT);
    set_name(&mut text, node);
    text.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    text.set(PROP_X, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)));
    text.set(PROP_Y, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)));
    text.set(285, FieldKind::Float, PropertyValue::Float(parse_f32(node, "width", 200.0, ctx.diagnostics)));
    text.set(286, FieldKind::Float, PropertyValue::Float(parse_f32(node, "height", 40.0, ctx.diagnostics)));
    if let Some(align) = node.attrs.get("align") {
        let value = match align.as_str() {
            "right" => 1,
            "center" => 2,
            "justify" => 3,
            _ => 0,
        };
        text.set(281, FieldKind::Uint, PropertyValue::Uint(value));
    }
    remember(&mut text, node, index, ctx);
    file.objects.push(text);
    crate::data::compile_bind_children(node, "Text", file, ctx);
    for child in &node.children {
        if crate::data::is_bind_node(child) {
            continue;
        }
        compile_child(child, index, next_index, file, ctx);
    }
}

fn convert_text_to_shapes(node: &RmlNode, parent_id: u64, next_index: &mut u64, file: &mut RivFile, ctx: &mut Ctx) {
    let run = node.children.iter().find(|child| child.name == "TextValueRun");
    let style = node.children.iter().find(|child| child.name == "TextStylePaint");
    let text = run.and_then(|run| run.attrs.get("text")).cloned().unwrap_or_default();
    let font_name = style.and_then(|style| style.attrs.get("font")).cloned().unwrap_or_default();
    let size = style.map(|style| parse_f32(style, "fontSize", 16.0, ctx.diagnostics)).unwrap_or(16.0);
    let Some(font) = ctx.assets.get(&font_name) else {
        ctx.diagnostics.push(Diagnostic::error(
            "text.font",
            node.file.clone(),
            node.line,
            node.column,
            "text-to-shapes needs a loaded font",
        ));
        return;
    };
    let mut contours = match outline_text(&font.bytes, &text, size) {
        Ok(contours) => contours,
        Err(message) => {
            ctx.diagnostics.push(Diagnostic::error("text.outline", node.file.clone(), node.line, node.column, message));
            return;
        }
    };
    let top = contours
        .iter()
        .flatten()
        .map(|(_, y)| *y)
        .fold(f32::INFINITY, f32::min);
    if top.is_finite() && top != 0.0 {
        for contour in &mut contours {
            for point in contour {
                point.1 -= top;
            }
        }
    }
    let shape_index = *next_index;
    *next_index += 1;
    let mut shape = RivObject::new(TYPE_SHAPE);
    set_name(&mut shape, node);
    shape.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    shape.set(PROP_X, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)));
    shape.set(PROP_Y, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)));
    file.objects.push(shape);
    for contour in contours {
        let path_index = *next_index;
        *next_index += 1;
        let mut path = RivObject::new(TYPE_POINTS_PATH);
        path.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(shape_index));
        path.set(32, FieldKind::Bool, PropertyValue::Bool(true));
        file.objects.push(path);
        for (x, y) in contour {
            *next_index += 1;
            let mut vertex = RivObject::new(TYPE_STRAIGHT_VERTEX);
            vertex.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(path_index));
            vertex.set(24, FieldKind::Float, PropertyValue::Float(x));
            vertex.set(25, FieldKind::Float, PropertyValue::Float(y));
            file.objects.push(vertex);
        }
    }
    if let Some(style) = style {
        for child in &style.children {
            compile_child(child, shape_index, next_index, file, ctx);
        }
    }
    if let Some(fill) = file.objects.iter_mut().rev().find(|object| {
        object.type_key == TYPE_FILL
            && matches!(object.property(PROP_PARENT_ID).map(|property| &property.value), Some(PropertyValue::Uint(parent)) if *parent == shape_index)
    }) {
        if fill.property(40).is_none() {
            fill.set(40, FieldKind::Uint, PropertyValue::Uint(1));
        }
    }
}

fn ensure_image_paint_color(paint_id: u64, next_index: &mut u64, file: &mut RivFile) {
    let mut has_image = false;
    let mut has_color = false;
    for object in &file.objects {
        let parent = match object.property(PROP_PARENT_ID).map(|property| &property.value) {
            Some(PropertyValue::Uint(parent)) => *parent,
            _ => continue,
        };
        if parent != paint_id {
            continue;
        }
        if object.type_key == TYPE_PAINT_IMAGE {
            has_image = true;
        }
        if matches!(object.type_key, TYPE_SOLID_COLOR | TYPE_LINEAR_GRADIENT | TYPE_RADIAL_GRADIENT | TYPE_ANGULAR) {
            has_color = true;
        }
    }
    if has_image && !has_color {
        *next_index += 1;
        let mut color = RivObject::new(TYPE_SOLID_COLOR);
        color.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(paint_id));
        color.set(PROP_COLOR, FieldKind::Color, PropertyValue::Color(0xFFFF_FFFF));
        file.objects.push(color);
    }
}

fn compile_text_input(node: &RmlNode, parent_id: u64, next_index: &mut u64, file: &mut RivFile, ctx: &mut Ctx) {
    let index = *next_index;
    *next_index += 1;
    let mut input = RivObject::new(TYPE_TEXT_INPUT);
    set_name(&mut input, node);
    input.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    input.set(PROP_X, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)));
    input.set(PROP_Y, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)));
    let text = node.attrs.get("text").cloned().unwrap_or_default();
    input.set(817, FieldKind::Bytes, PropertyValue::Bytes(text.into_bytes()));
    remember(&mut input, node, index, ctx);
    file.objects.push(input);
    crate::data::compile_bind_children(node, "TextInput", file, ctx);
    for child in &node.children {
        if crate::data::is_bind_node(child) {
            continue;
        }
        compile_child(child, index, next_index, file, ctx);
    }
    let has_style = file.objects.iter().any(|object| {
        object.type_key == TYPE_TEXT_STYLE
            && matches!(object.property(PROP_PARENT_ID).map(|property| &property.value), Some(PropertyValue::Uint(parent)) if *parent == index)
    });
    if !has_style {
        let font = node.attrs.get("font").cloned().or_else(|| {
            let fonts: Vec<_> = ctx
                .assets
                .iter()
                .filter(|(_, slot)| slot.kind == AssetKind::Font)
                .map(|(name, _)| name.clone())
                .collect();
            if fonts.len() == 1 {
                Some(fonts[0].clone())
            } else {
                None
            }
        });
        let Some(font) = font else {
            ctx.diagnostics.push(Diagnostic::error(
                "text.font",
                node.file.clone(),
                node.line,
                node.column,
                "TextInput needs a font, or a project with one font asset",
            ));
            return;
        };
        let style_index = *next_index;
        *next_index += 1;
        let mut style = RivObject::new(TYPE_TEXT_STYLE);
        style.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(index));
        style.set(274, FieldKind::Float, PropertyValue::Float(parse_f32(node, "fontSize", 16.0, ctx.diagnostics)));
        let object_index = file.objects.len();
        file.objects.push(style);
        ctx.pending.push(Pending::Asset { object: object_index, key: 279, name: font, node: node.clone() });
        emit_input_fill(style_index, next_index, file);
    }
    let has_text = child_type(file, index, TYPE_TEXT_INPUT_TEXT);
    if !has_text {
        let text_index = *next_index;
        *next_index += 1;
        let mut drawable = RivObject::new(TYPE_TEXT_INPUT_TEXT);
        drawable.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(index));
        file.objects.push(drawable);
        emit_input_fill(text_index, next_index, file);
    }
    if !child_type(file, index, TYPE_TEXT_INPUT_CURSOR) {
        let cursor_index = *next_index;
        *next_index += 1;
        let mut cursor = RivObject::new(TYPE_TEXT_INPUT_CURSOR);
        cursor.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(index));
        file.objects.push(cursor);
        emit_input_fill(cursor_index, next_index, file);
    }
}

fn child_type(file: &RivFile, parent_id: u64, type_key: u16) -> bool {
    file.objects.iter().any(|object| {
        object.type_key == type_key
            && matches!(object.property(PROP_PARENT_ID).map(|property| &property.value), Some(PropertyValue::Uint(parent)) if *parent == parent_id)
    })
}

fn emit_input_fill(parent_id: u64, next_index: &mut u64, file: &mut RivFile) {
    let fill_index = *next_index;
    *next_index += 1;
    let mut fill = RivObject::new(TYPE_FILL);
    fill.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    file.objects.push(fill);
    *next_index += 1;
    let mut color = RivObject::new(TYPE_SOLID_COLOR);
    color.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(fill_index));
    color.set(PROP_COLOR, FieldKind::Color, PropertyValue::Color(0xFFFF_FFFF));
    file.objects.push(color);
}

fn compile_svg(node: &RmlNode, parent_id: u64, next_index: &mut u64, file: &mut RivFile, ctx: &mut Ctx) {
    let Some(name) = node.attrs.get("asset") else {
        ctx.diagnostics.push(Diagnostic::error("svg.asset", node.file.clone(), node.line, node.column, "Svg needs asset"));
        return;
    };
    let Some(loaded) = read_asset(ctx.project, name, ctx.diagnostics) else { return };
    let shapes = match parse_svg(&loaded.bytes) {
        Ok(shapes) => shapes,
        Err(message) => {
            ctx.diagnostics.push(Diagnostic::error("svg.parse", loaded.path.display().to_string(), 1, 1, message));
            return;
        }
    };
    let origin_x = parse_f32(node, "x", 0.0, ctx.diagnostics);
    let origin_y = parse_f32(node, "y", 0.0, ctx.diagnostics);
    for (i, shape) in shapes.into_iter().enumerate() {
        let shape_index = *next_index;
        *next_index += 1;
        let mut object = RivObject::new(TYPE_SHAPE);
        object.set(PROP_NAME, FieldKind::Bytes, PropertyValue::Bytes(format!("Svg{i}").into_bytes()));
        object.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
        let (x, y) = match &shape.kind {
            SvgKind::Rect { x, y, w, h } | SvgKind::Ellipse { x, y, w, h } => (origin_x + x + w / 2.0, origin_y + y + h / 2.0),
            SvgKind::Polygon { .. } => (origin_x, origin_y),
        };
        object.set(PROP_X, FieldKind::Float, PropertyValue::Float(x));
        object.set(PROP_Y, FieldKind::Float, PropertyValue::Float(y));
        file.objects.push(object);
        match shape.kind {
            SvgKind::Rect { w, h, .. } => {
                *next_index += 1;
                let mut rect = RivObject::new(TYPE_RECTANGLE);
                rect.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(shape_index));
                rect.set(20, FieldKind::Float, PropertyValue::Float(w));
                rect.set(21, FieldKind::Float, PropertyValue::Float(h));
                rect.set(123, FieldKind::Float, PropertyValue::Float(0.5));
                rect.set(124, FieldKind::Float, PropertyValue::Float(0.5));
                file.objects.push(rect);
            }
            SvgKind::Ellipse { w, h, .. } => {
                *next_index += 1;
                let mut ellipse = RivObject::new(TYPE_ELLIPSE);
                ellipse.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(shape_index));
                ellipse.set(20, FieldKind::Float, PropertyValue::Float(w));
                ellipse.set(21, FieldKind::Float, PropertyValue::Float(h));
                ellipse.set(123, FieldKind::Float, PropertyValue::Float(0.5));
                ellipse.set(124, FieldKind::Float, PropertyValue::Float(0.5));
                file.objects.push(ellipse);
            }
            SvgKind::Polygon { points } => {
                let path_index = *next_index;
                *next_index += 1;
                let mut path = RivObject::new(TYPE_POINTS_PATH);
                path.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(shape_index));
                path.set(32, FieldKind::Bool, PropertyValue::Bool(true));
                file.objects.push(path);
                for (x, y) in points {
                    *next_index += 1;
                    let mut vertex = RivObject::new(TYPE_STRAIGHT_VERTEX);
                    vertex.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(path_index));
                    vertex.set(24, FieldKind::Float, PropertyValue::Float(x));
                    vertex.set(25, FieldKind::Float, PropertyValue::Float(y));
                    file.objects.push(vertex);
                }
            }
        }
        let fill_index = *next_index;
        *next_index += 1;
        let mut fill = RivObject::new(TYPE_FILL);
        fill.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(shape_index));
        file.objects.push(fill);
        *next_index += 1;
        let mut color = RivObject::new(TYPE_SOLID_COLOR);
        color.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(fill_index));
        let value = parse_color(&shape.fill).unwrap_or(0xFF3366FF);
        color.set(PROP_COLOR, FieldKind::Color, PropertyValue::Color(value));
        file.objects.push(color);
    }
}

fn compile_psd(node: &RmlNode, parent_id: u64, next_index: &mut u64, file: &mut RivFile, ctx: &mut Ctx) {
    let Some(name) = node.attrs.get("asset") else {
        ctx.diagnostics.push(Diagnostic::error("psd.asset", node.file.clone(), node.line, node.column, "Psd needs asset"));
        return;
    };
    let path = asset_path(ctx.project, name);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(err) => {
            ctx.diagnostics.push(Diagnostic::error("psd.read", path.display().to_string(), 1, 1, err.to_string()));
            return;
        }
    };
    let layers = match parse_psd(&bytes) {
        Ok(layers) => layers,
        Err(message) => {
            ctx.diagnostics.push(Diagnostic::error("psd.parse", path.display().to_string(), 1, 1, message));
            return;
        }
    };
    let origin_x = parse_f32(node, "x", 0.0, ctx.diagnostics);
    let origin_y = parse_f32(node, "y", 0.0, ctx.diagnostics);
    for layer in layers {
        let index = ctx.assets.len() as u64;
        let mut asset = RivObject::new(TYPE_IMAGE_ASSET);
        asset.set(203, FieldKind::Bytes, PropertyValue::Bytes(layer.name.clone().into_bytes()));
        asset.set(204, FieldKind::Uint, PropertyValue::Uint(index));
        // Assets must sit with the file assets. Insert before the first artboard.
        let insert_at = file.objects.iter().position(|o| o.type_key == TYPE_ARTBOARD).unwrap_or(file.objects.len());
        file.objects.insert(insert_at, asset);
        let mut contents = RivObject::new(TYPE_FILE_CONTENTS);
        contents.set(212, FieldKind::Bytes, PropertyValue::Bytes(layer.png));
        file.objects.insert(insert_at + 1, contents);
        ctx.assets.insert(format!("psd:{}", layer.name), AssetSlot { index, kind: AssetKind::Image, bytes: Vec::new() });
        *next_index += 1;
        let mut image = RivObject::new(TYPE_IMAGE);
        image.set(PROP_NAME, FieldKind::Bytes, PropertyValue::Bytes(layer.name.into_bytes()));
        image.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
        image.set(PROP_X, FieldKind::Float, PropertyValue::Float(origin_x + layer.x));
        image.set(PROP_Y, FieldKind::Float, PropertyValue::Float(origin_y + layer.y));
        image.set(206, FieldKind::Uint, PropertyValue::Uint(index));
        file.objects.push(image);
    }
}


fn emit_container(
    node: &RmlNode,
    type_key: u16,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
    positional: bool,
) -> u64 {
    let index = *next_index;
    *next_index += 1;
    let mut object = RivObject::new(type_key);
    set_name(&mut object, node);
    object.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    if positional {
        object.set(PROP_X, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)));
        object.set(PROP_Y, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)));
    }
    apply_transform(&mut object, node, ctx);
    remember(&mut object, node, index, ctx);
    file.objects.push(object);
    crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
    // Earlier file objects paint on top. Emitting later RML siblings first
    // keeps a mark authored after its fill visible.
    for child in node.children.iter().rev() {
        if crate::data::is_bind_node(child) {
            continue;
        }
        compile_child(child, index, next_index, file, ctx);
    }
    index
}

fn emit_paint_shell(
    node: &RmlNode,
    type_key: u16,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) -> u64 {
    let index = *next_index;
    *next_index += 1;
    let mut object = RivObject::new(type_key);
    set_name(&mut object, node);
    object.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    remember(&mut object, node, index, ctx);
    file.objects.push(object);
    index
}

fn apply_transform(object: &mut RivObject, node: &RmlNode, ctx: &mut Ctx) {
    if node.attrs.contains_key("rotation") {
        object.set(15, FieldKind::Float, PropertyValue::Float(parse_f32(node, "rotation", 0.0, ctx.diagnostics)));
    }
    if node.attrs.contains_key("opacity") {
        object.set(18, FieldKind::Float, PropertyValue::Float(parse_f32(node, "opacity", 1.0, ctx.diagnostics)));
    }
}

pub(crate) fn remember(object: &mut RivObject, node: &RmlNode, index: u64, ctx: &mut Ctx) {
    let _ = object;
    if let Some(name) = node.attrs.get("name") {
        ctx.names.insert(name.clone(), index);
        ctx.object_ids.insert(name.clone(), index);
    }
}

fn resolve_pending(file: &mut RivFile, ctx: &mut Ctx) {
    let pending = std::mem::take(&mut ctx.pending);
    for item in pending {
        match item {
            Pending::Id { object, key, name, node } => {
                if let Some(id) = ctx.object_ids.get(&name).copied().or_else(|| ctx.names.get(&name).copied()) {
                    set_uint(file, object, key, id);
                } else {
                    ctx.diagnostics.push(Diagnostic::error("rml.ref", node.file, node.line, node.column, format!("no object named {name}")));
                }
            }
            Pending::Asset { object, key, name, node } => {
                if let Some(slot) = ctx.assets.get(&name) {
                    let _ = slot.kind;
                    set_uint(file, object, key, slot.index);
                } else {
                    ctx.diagnostics.push(Diagnostic::error("rml.asset", node.file, node.line, node.column, format!("asset {name} was not embedded")));
                }
            }
            Pending::ListSource { object, key, name, node } => {
                if let Some(id) = ctx.list_properties.get(&name).copied() {
                    set_uint(file, object, key, id);
                } else {
                    ctx.diagnostics.push(Diagnostic::error("rml.ref", node.file, node.line, node.column, format!("no list property named {name}")));
                }
            }
            Pending::Artboard { object, key, name, node } => {
                if let Some(id) = ctx.artboards.get(&name).copied() {
                    set_uint(file, object, key, id);
                } else {
                    ctx.diagnostics.push(Diagnostic::error("rml.artboard", node.file, node.line, node.column, format!("no artboard named {name}")));
                }
            }
            Pending::Animation { object, key, name, artboard, node } => {
                let list = ctx.artboard_animations.get(&artboard).cloned();
                resolve_index(file, ctx, object, key, &name, list.as_ref(), &node, "animation");
            }
            Pending::Machine { object, key, name, artboard, node } => {
                let list = ctx.artboard_machines.get(&artboard).cloned();
                resolve_index(file, ctx, object, key, &name, list.as_ref(), &node, "state machine");
            }
            Pending::Input { object, key, name, machine, artboard, node } => {
                let _ = (machine, artboard);
                // Input indices are filled while the machine is compiled. A miss is reported there.
                if let Some(id) = ctx.names.get(&format!("input:{name}")).copied() {
                    set_uint(file, object, key, id);
                } else {
                    ctx.diagnostics.push(Diagnostic::error("rml.ref", node.file, node.line, node.column, format!("no input named {name}")));
                }
            }
            Pending::State { object, key, name, layer, artboard, node } => {
                let _ = (layer, artboard);
                if let Some(id) = ctx.names.get(&format!("state:{name}")).copied() {
                    set_uint(file, object, key, id);
                } else {
                    ctx.diagnostics.push(Diagnostic::error("rml.ref", node.file, node.line, node.column, format!("no state named {name}")));
                }
            }
            Pending::NestedAnimation { object, key, name, artboard, node } => {
                let list = ctx.artboard_animations.get(&artboard).cloned();
                resolve_index(file, ctx, object, key, &name, list.as_ref(), &node, "animation");
            }
            Pending::NestedMachine { object, key, name, artboard, node } => {
                let list = ctx.artboard_machines.get(&artboard).cloned();
                resolve_index(file, ctx, object, key, &name, list.as_ref(), &node, "state machine");
            }
        }
    }
}

fn resolve_index(
    file: &mut RivFile,
    ctx: &mut Ctx,
    object: usize,
    key: u16,
    name: &str,
    list: Option<&Vec<String>>,
    node: &RmlNode,
    kind: &str,
) {
    if let Some(index) = list.and_then(|items| items.iter().position(|item| item == name)) {
        set_uint(file, object, key, index as u64);
    } else {
        ctx.diagnostics.push(Diagnostic::error(
            "rml.ref",
            node.file.clone(),
            node.line,
            node.column,
            format!("no {kind} named {name}"),
        ));
    }
}

pub(crate) fn set_uint(file: &mut RivFile, object: usize, key: u16, value: u64) {
    if let Some(object) = file.objects.get_mut(object) {
        let kind = match property_field_id(key) {
            2 => FieldKind::Float,
            _ => FieldKind::Uint,
        };
        object.set(key, kind, PropertyValue::Uint(value));
    }
}

pub(crate) fn property_key(name: &str) -> Option<u16> {
    Some(match name {
        "x" => 13,
        "y" => 14,
        "rotation" => 15,
        "scaleX" => 16,
        "scaleY" => 17,
        "opacity" => 18,
        "width" => 7,
        "height" => 8,
        "length" => 89,
        "drawableFlags" => 129,
        "drawTargetId" | "drawOrder" => 121,
        "trigger" => crate::audio::PROP_EVENT_TRIGGER,
        "volume" => crate::audio::PROP_AUDIO_VOLUME,
        other => crate::layout::property_key(other).or_else(|| other.parse().ok())?,
    })
}

fn apply_paint_attrs(object: &mut RivObject, node: &RmlNode, ctx: &mut Ctx) {
    if let Some(mode) = node.attrs.get("blendMode") {
        match blend_mode(mode) {
            Some(value) => object.set(747, FieldKind::Uint, PropertyValue::Uint(value)),
            None => ctx.diagnostics.push(Diagnostic::error(
                "rml.blend",
                node.file.clone(),
                node.line,
                node.column,
                format!("unknown blendMode {mode}"),
            )),
        }
    }
    if let Some(visible) = node.attrs.get("isVisible") {
        object.set(41, FieldKind::Bool, PropertyValue::Bool(visible != "false" && visible != "0"));
    }
    if node.attrs.contains_key("additiveAmount") {
        let amount = parse_f32(node, "additiveAmount", 255.0, ctx.diagnostics).clamp(0.0, 255.0) as u64;
        object.set(452, FieldKind::Uint, PropertyValue::Uint(amount));
    }
}

fn blend_mode(value: &str) -> Option<u64> {
    Some(match value {
        "inherit" => 127,
        "srcOver" | "normal" => 3,
        "additive" | "plus" => 12,
        "screen" => 14,
        "overlay" => 15,
        "darken" => 16,
        "lighten" => 17,
        "colorDodge" => 18,
        "colorBurn" => 19,
        "hardLight" => 20,
        "softLight" => 21,
        "difference" => 22,
        "exclusion" => 23,
        "multiply" => 24,
        "hue" => 25,
        "saturation" => 26,
        "color" => 27,
        "luminosity" => 28,
        other => other.parse().ok()?,
    })
}

fn trim_mode(node: &RmlNode, diagnostics: &mut Vec<Diagnostic>) -> u64 {
    match node.attrs.get("mode").map(String::as_str) {
        None | Some("sequential") | Some("1") => 1,
        Some("synchronized") | Some("2") => 2,
        Some(other) => {
            diagnostics.push(Diagnostic::error(
                "rml.trim",
                node.file.clone(),
                node.line,
                node.column,
                format!("trim mode must be sequential or synchronized, not {other}"),
            ));
            1
        }
    }
}

fn stroke_cap(value: &str) -> u64 {
    match value {
        "round" => 1,
        "square" => 2,
        _ => value.parse().unwrap_or(0),
    }
}

fn stroke_join(value: &str) -> u64 {
    match value {
        "round" => 1,
        "bevel" => 2,
        _ => value.parse().unwrap_or(0),
    }
}

fn asset_path(project: &Path, name: &str) -> PathBuf {
    if project.join(name).exists() {
        project.join(name)
    } else {
        project.join("assets").join(name)
    }
}

pub(crate) fn set_name(object: &mut RivObject, node: &RmlNode) {
    if let Some(name) = node.attrs.get("name") {
        object.set(
            PROP_NAME,
            FieldKind::Bytes,
            PropertyValue::Bytes(name.clone().into_bytes()),
        );
    }
}

pub(crate) fn parse_f32(node: &RmlNode, key: &str, default: f32, diagnostics: &mut Vec<Diagnostic>) -> f32 {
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
    let hex = hex.strip_prefix("0x").unwrap_or(hex);
    match hex.len() {
        6 => u32::from_str_radix(&format!("FF{hex}"), 16).ok(),
        8 => u32::from_str_radix(hex, 16).ok(),
        _ => {
            // SVG fills are often #rrggbb, already handled. Named colors stay opaque blue.
            if raw == "none" {
                Some(0)
            } else {
                None
            }
        }
    }
}
