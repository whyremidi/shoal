//! Phase 4 layout containers, sizing, scrolling, and component leaves.

use crate::compile::{
    compile_child as compile_any_child, parse_f32, remember, set_name, Ctx, Pending,
};
use crate::diagnostic::Diagnostic;
use crate::rml::RmlNode;
use riv_format::{
    FieldKind, PropertyValue, RivFile, RivObject, PROP_HEIGHT, PROP_PARENT_ID, PROP_WIDTH, PROP_X,
    PROP_Y,
};

const TYPE_LAYOUT_COMPONENT: u16 = 409;
const TYPE_LAYOUT_COMPONENT_STYLE: u16 = 420;
const TYPE_LAYOUT_SIZING_STYLE: u16 = 1056;
const TYPE_LAYOUT_NODE_STYLE: u16 = 1057;
const TYPE_LAYOUT_PARTICIPANT: u16 = 1066;
const TYPE_NESTED_ARTBOARD_LAYOUT: u16 = 452;
const TYPE_NESTED_ARTBOARD_LEAF: u16 = 451;
const TYPE_ARTBOARD_COMPONENT_LIST: u16 = 559;
const TYPE_ARTBOARD_COMPONENT_LIST_OVERRIDE: u16 = 606;
const TYPE_ARTBOARD_LIST_MAP_RULE: u16 = 648;
const TYPE_FOREGROUND_LAYOUT_DRAWABLE: u16 = 513;
const TYPE_LIST_PATH: u16 = 619;
const TYPE_SCROLL_CONSTRAINT: u16 = 521;
const TYPE_SCROLL_BAR_CONSTRAINT: u16 = 522;
const TYPE_SCROLL_PHYSICS: u16 = 523;
const TYPE_CLAMPED_SCROLL_PHYSICS: u16 = 524;
const TYPE_ELASTIC_SCROLL_PHYSICS: u16 = 525;
const TYPE_DRAGGABLE_CONSTRAINT: u16 = 520;
const TYPE_GRID_TRACK: u16 = 1058;
const TYPE_GRID_ITEM_PLACEMENT: u16 = 1068;

const PROP_CLIP: u16 = 196;
const PROP_STYLE: u16 = 494;
const PROP_FRACTIONAL_WIDTH: u16 = 706;
const PROP_FRACTIONAL_HEIGHT: u16 = 707;
const PROP_VIEW_MODEL_NAME: u16 = 557;

const VIEW_MODEL_PROPERTIES: &[(&str, u16)] = &[
    ("ViewModelPropertyNumber", 431),
    ("ViewModelPropertyString", 443),
    ("ViewModelPropertyBoolean", 448),
    ("ViewModelPropertyColor", 440),
    ("ViewModelPropertyTrigger", 502),
    ("ViewModelPropertyEnum", 509),
    ("ViewModelPropertyEnumCustom", 439),
    ("ViewModelPropertyList", 434),
    ("ViewModelPropertyViewModel", 436),
    ("ViewModelPropertyArtboard", 598),
    ("ViewModelPropertyAssetImage", 585),
    ("ViewModelPropertyAssetFont", 1034),
    ("ViewModelPropertyAssetBlob", 1043),
    ("ViewModelPropertySymbolListIndex", 564),
];

pub fn compile_view_models(roots: &[RmlNode], file: &mut RivFile, ctx: &mut Ctx) {
    let mut view_model_id = 0u64;
    for node in roots {
        if node.name != "ViewModel" {
            continue;
        }
        let mut view_model = RivObject::new(435);
        if let Some(name) = node.attrs.get("name") {
            view_model.set(
                PROP_VIEW_MODEL_NAME,
                FieldKind::Bytes,
                PropertyValue::Bytes(name.clone().into_bytes()),
            );
            if ctx.view_models.contains_key(name) {
                missing_name(node, ctx, format!("view model name {name} is already used"));
            } else {
                ctx.view_models.insert(name.clone(), view_model_id);
            }
        }
        if let Some(kind) = node.attrs.get("viewModelType") {
            let value = match kind.as_str() {
                "global" => 1,
                "normal" | "none" => 0,
                other => other.parse().unwrap_or(0),
            };
            view_model.set(981, FieldKind::Uint, PropertyValue::Uint(value));
        }
        file.objects.push(view_model);
        let mut property_id = 0u64;
        for child in &node.children {
            let Some((_, type_key)) = VIEW_MODEL_PROPERTIES.iter().find(|(name, _)| *name == child.name) else {
                ctx.diagnostics.push(Diagnostic::error(
                    "rml.layout",
                    child.file.clone(),
                    child.line,
                    child.column,
                    format!("{} is not a view model property", child.name),
                ));
                continue;
            };
            let mut property = RivObject::new(*type_key);
            if let Some(name) = child.attrs.get("name") {
                property.set(
                    PROP_VIEW_MODEL_NAME,
                    FieldKind::Bytes,
                    PropertyValue::Bytes(name.clone().into_bytes()),
                );
                if child.name == "ViewModelPropertyList" {
                    if ctx.list_properties.contains_key(name) {
                        missing_name(child, ctx, format!("list property name {name} is already used"));
                    } else {
                        ctx.list_properties.insert(name.clone(), property_id);
                    }
                }
            } else if child.name == "ViewModelPropertyList" {
                missing_name(child, ctx, "ViewModelPropertyList needs a name");
            }
            file.objects.push(property);
            property_id += 1;
        }
        view_model_id += 1;
    }
}

pub fn compile_child(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) -> bool {
    match node.name.as_str() {
        "LayoutComponent" => compile_layout_component(node, parent_id, next_index, file, ctx),
        "LayoutComponentStyle" => compile_component_style(node, parent_id, next_index, file, ctx),
        "LayoutSizingStyle" => compile_sizing_object(node, TYPE_LAYOUT_SIZING_STYLE, parent_id, next_index, file, ctx),
        "LayoutNodeStyle" => compile_node_style(node, parent_id, next_index, file, ctx),
        "LayoutParticipant" => compile_participant(node, parent_id, next_index, file, ctx),
        "NestedArtboardLayout" => compile_nested_layout(node, parent_id, next_index, file, ctx, false),
        "NestedArtboardLeaf" => compile_nested_layout(node, parent_id, next_index, file, ctx, true),
        "ArtboardComponentList" => compile_artboard_list(node, parent_id, next_index, file, ctx),
        "ArtboardComponentListOverride" => compile_list_override(node, parent_id, next_index, file, ctx),
        "ArtboardListMapRule" => compile_map_rule(node, parent_id, next_index, file, ctx),
        "ForegroundLayoutDrawable" => {
            compile_named_container(node, TYPE_FOREGROUND_LAYOUT_DRAWABLE, parent_id, next_index, file, ctx, true);
        }
        "ListPath" => compile_list_path(node, parent_id, next_index, file, ctx),
        "ScrollConstraint" => compile_scroll_constraint(node, parent_id, next_index, file, ctx),
        "ScrollBarConstraint" => compile_scroll_bar(node, parent_id, next_index, file, ctx),
        "ScrollPhysics" => compile_physics(node, TYPE_SCROLL_PHYSICS, parent_id, next_index, file, ctx),
        "ClampedScrollPhysics" => compile_physics(node, TYPE_CLAMPED_SCROLL_PHYSICS, parent_id, next_index, file, ctx),
        "ElasticScrollPhysics" => compile_physics(node, TYPE_ELASTIC_SCROLL_PHYSICS, parent_id, next_index, file, ctx),
        "DraggableConstraint" => compile_draggable(node, parent_id, next_index, file, ctx),
        "GridTrack" => compile_grid_track(node, parent_id, next_index, file, ctx),
        "GridItemPlacement" => compile_grid_item(node, parent_id, next_index, file, ctx),
        _ => return false,
    }
    true
}

pub fn finish_artboard(
    node: &RmlNode,
    artboard_object: usize,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    if let Some(clip) = node.attrs.get("clip") {
        set_bool(file, artboard_object, PROP_CLIP, parse_bool(clip));
    }
    if node.attrs.contains_key("fractionalWidth") {
        set_float(file, artboard_object, PROP_FRACTIONAL_WIDTH, parse_f32(node, "fractionalWidth", 1.0, ctx.diagnostics));
    }
    if node.attrs.contains_key("fractionalHeight") {
        set_float(file, artboard_object, PROP_FRACTIONAL_HEIGHT, parse_f32(node, "fractionalHeight", 1.0, ctx.diagnostics));
    }
    if let Some(style) = node.attrs.get("style") {
        ctx.pending.push(Pending::Id {
            object: artboard_object,
            key: PROP_STYLE,
            name: style.clone(),
            node: node.clone(),
        });
        return;
    }
    if artboard_needs_style(node) {
        let style_index = emit_default_style(0, next_index, file, ctx, None);
        set_uint(file, artboard_object, PROP_STYLE, style_index);
    }
}

fn compile_layout_component(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let mut component = RivObject::new(TYPE_LAYOUT_COMPONENT);
    set_name(&mut component, node);
    component.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    component.set(PROP_X, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)));
    component.set(PROP_Y, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)));
    component.set(PROP_WIDTH, FieldKind::Float, PropertyValue::Float(parse_f32(node, "width", 0.0, ctx.diagnostics)));
    component.set(PROP_HEIGHT, FieldKind::Float, PropertyValue::Float(parse_f32(node, "height", 0.0, ctx.diagnostics)));
    if let Some(clip) = node.attrs.get("clip") {
        component.set(PROP_CLIP, FieldKind::Bool, PropertyValue::Bool(parse_bool(clip)));
    }
    if node.attrs.contains_key("fractionalWidth") {
        component.set(PROP_FRACTIONAL_WIDTH, FieldKind::Float, PropertyValue::Float(parse_f32(node, "fractionalWidth", 1.0, ctx.diagnostics)));
    }
    if node.attrs.contains_key("fractionalHeight") {
        component.set(PROP_FRACTIONAL_HEIGHT, FieldKind::Float, PropertyValue::Float(parse_f32(node, "fractionalHeight", 1.0, ctx.diagnostics)));
    }
    remember(&mut component, node, index, ctx);
    let object_index = file.objects.len();
    file.objects.push(component);

    for child in &node.children {
        compile_any_child(child, index, next_index, file, ctx);
    }

    let style_name = node.attrs.get("style").cloned();
    let child_style = node
        .children
        .iter()
        .find(|child| child.name == "LayoutComponentStyle")
        .and_then(|child| child.attrs.get("name").cloned());
    if let Some(name) = style_name.or(child_style) {
        ctx.pending.push(Pending::Id {
            object: object_index,
            key: PROP_STYLE,
            name,
            node: node.clone(),
        });
    } else if let Some(style_index) = child_style_index(file, index) {
        set_uint(file, object_index, PROP_STYLE, style_index);
    } else {
        let style_index = emit_default_style(index, next_index, file, ctx, Some(node));
        set_uint(file, object_index, PROP_STYLE, style_index);
    }

    if let Some(sizing) = node.children.iter().find(|child| child.name == "LayoutSizingStyle") {
        if let Some(style_object) = style_object_for(file, ctx, node, index) {
            apply_sizing_attrs(&mut file.objects[style_object], sizing, ctx);
        }
    }
}

fn compile_component_style(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let mut style = RivObject::new(TYPE_LAYOUT_COMPONENT_STYLE);
    set_name(&mut style, node);
    style.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    apply_style_attrs(&mut style, node, ctx);
    apply_sizing_attrs(&mut style, node, ctx);
    remember(&mut style, node, index, ctx);
    let object_index = file.objects.len();
    file.objects.push(style);
    if let Some(interpolator) = node.attrs.get("interpolator") {
        ctx.pending.push(Pending::Id {
            object: object_index,
            key: 591,
            name: interpolator.clone(),
            node: node.clone(),
        });
    }
    for child in &node.children {
        compile_any_child(child, index, next_index, file, ctx);
    }
}

fn compile_sizing_object(
    node: &RmlNode,
    type_key: u16,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let mut sizing = RivObject::new(type_key);
    set_name(&mut sizing, node);
    sizing.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    apply_sizing_attrs(&mut sizing, node, ctx);
    remember(&mut sizing, node, index, ctx);
    file.objects.push(sizing);
    for child in &node.children {
        compile_any_child(child, index, next_index, file, ctx);
    }
}

fn compile_node_style(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let mut style = RivObject::new(TYPE_LAYOUT_NODE_STYLE);
    set_name(&mut style, node);
    style.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    apply_sizing_attrs(&mut style, node, ctx);
    if node.attrs.contains_key("width") {
        style.set(1066, FieldKind::Float, PropertyValue::Float(parse_f32(node, "width", 0.0, ctx.diagnostics)));
    }
    if node.attrs.contains_key("height") {
        style.set(1067, FieldKind::Float, PropertyValue::Float(parse_f32(node, "height", 0.0, ctx.diagnostics)));
    }
    if node.attrs.contains_key("fractionalWidth") {
        style.set(1057, FieldKind::Float, PropertyValue::Float(parse_f32(node, "fractionalWidth", 1.0, ctx.diagnostics)));
    }
    if node.attrs.contains_key("fractionalHeight") {
        style.set(1058, FieldKind::Float, PropertyValue::Float(parse_f32(node, "fractionalHeight", 1.0, ctx.diagnostics)));
    }
    remember(&mut style, node, index, ctx);
    file.objects.push(style);
    for child in &node.children {
        compile_any_child(child, index, next_index, file, ctx);
    }
}

fn compile_participant(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let mut participant = RivObject::new(TYPE_LAYOUT_PARTICIPANT);
    set_name(&mut participant, node);
    participant.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    apply_sizing_attrs(&mut participant, node, ctx);
    // An empty participant fills the parent layout cell, matching official files
    // that mark a shape, text, or image as a layout leaf.
    if !node.attrs.contains_key("layoutWidthScaleType") {
        participant.set(655, FieldKind::Uint, PropertyValue::Uint(1));
    }
    if !node.attrs.contains_key("layoutHeightScaleType") {
        participant.set(656, FieldKind::Uint, PropertyValue::Uint(1));
    }
    if node.attrs.contains_key("width") {
        participant.set(1066, FieldKind::Float, PropertyValue::Float(parse_f32(node, "width", 0.0, ctx.diagnostics)));
    }
    if node.attrs.contains_key("height") {
        participant.set(1067, FieldKind::Float, PropertyValue::Float(parse_f32(node, "height", 0.0, ctx.diagnostics)));
    }
    if node.attrs.contains_key("fractionalWidth") {
        participant.set(1057, FieldKind::Float, PropertyValue::Float(parse_f32(node, "fractionalWidth", 1.0, ctx.diagnostics)));
    }
    if node.attrs.contains_key("fractionalHeight") {
        participant.set(1058, FieldKind::Float, PropertyValue::Float(parse_f32(node, "fractionalHeight", 1.0, ctx.diagnostics)));
    }
    remember(&mut participant, node, index, ctx);
    file.objects.push(participant);
    for child in &node.children {
        compile_any_child(child, index, next_index, file, ctx);
    }
}

fn compile_nested_layout(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
    leaf: bool,
) {
    let index = *next_index;
    *next_index += 1;
    let type_key = if leaf {
        TYPE_NESTED_ARTBOARD_LEAF
    } else {
        TYPE_NESTED_ARTBOARD_LAYOUT
    };
    let mut nested = RivObject::new(type_key);
    set_name(&mut nested, node);
    nested.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    nested.set(PROP_X, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)));
    nested.set(PROP_Y, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)));
    if node.attrs.contains_key("width") {
        nested.set(PROP_WIDTH, FieldKind::Float, PropertyValue::Float(parse_f32(node, "width", 0.0, ctx.diagnostics)));
    }
    if node.attrs.contains_key("height") {
        nested.set(PROP_HEIGHT, FieldKind::Float, PropertyValue::Float(parse_f32(node, "height", 0.0, ctx.diagnostics)));
    }
    if let Some(stateful) = node.attrs.get("isStateful") {
        nested.set(1014, FieldKind::Bool, PropertyValue::Bool(parse_bool(stateful)));
    }
    if node.attrs.contains_key("instanceWidth") {
        nested.set(663, FieldKind::Float, PropertyValue::Float(parse_f32(node, "instanceWidth", -1.0, ctx.diagnostics)));
    }
    if node.attrs.contains_key("instanceHeight") {
        nested.set(664, FieldKind::Float, PropertyValue::Float(parse_f32(node, "instanceHeight", -1.0, ctx.diagnostics)));
    }
    if let Some(scale) = node.attrs.get("instanceWidthScaleType").and_then(|value| scale_type(value)) {
        nested.set(667, FieldKind::Uint, PropertyValue::Uint(scale));
    }
    if let Some(scale) = node.attrs.get("instanceHeightScaleType").and_then(|value| scale_type(value)) {
        nested.set(668, FieldKind::Uint, PropertyValue::Uint(scale));
    }
    if leaf {
        if let Some(fit) = node.attrs.get("fit").and_then(|value| fit_mode(value)) {
            nested.set(538, FieldKind::Uint, PropertyValue::Uint(fit));
        }
        if let Some(flag) = node.attrs.get("fitToLayoutParent") {
            nested.set(1098, FieldKind::Bool, PropertyValue::Bool(parse_bool(flag)));
        }
        if node.attrs.contains_key("alignmentX") {
            nested.set(644, FieldKind::Float, PropertyValue::Float(parse_f32(node, "alignmentX", 0.0, ctx.diagnostics)));
        }
        if node.attrs.contains_key("alignmentY") {
            nested.set(645, FieldKind::Float, PropertyValue::Float(parse_f32(node, "alignmentY", 0.0, ctx.diagnostics)));
        }
    }
    remember(&mut nested, node, index, ctx);
    let object_index = file.objects.len();
    file.objects.push(nested);
    if let Some(name) = node.attrs.get("artboard") {
        ctx.pending.push(Pending::Artboard {
            object: object_index,
            key: 197,
            name: name.clone(),
            node: node.clone(),
        });
    }
    let previous = ctx.nested_artboard.clone();
    ctx.nested_artboard = node.attrs.get("artboard").cloned().unwrap_or_default();
    for child in &node.children {
        compile_any_child(child, index, next_index, file, ctx);
    }
    ctx.nested_artboard = previous;
}

fn compile_named_container(
    node: &RmlNode,
    type_key: u16,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
    positional: bool,
) -> usize {
    let index = *next_index;
    *next_index += 1;
    let mut object = RivObject::new(type_key);
    set_name(&mut object, node);
    object.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    if positional {
        object.set(PROP_X, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)));
        object.set(PROP_Y, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)));
    }
    remember(&mut object, node, index, ctx);
    let object_index = file.objects.len();
    file.objects.push(object);
    for child in &node.children {
        compile_any_child(child, index, next_index, file, ctx);
    }
    object_index
}

fn compile_artboard_list(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let object_index = compile_named_container(
        node,
        TYPE_ARTBOARD_COMPONENT_LIST,
        parent_id,
        next_index,
        file,
        ctx,
        true,
    );
    resolve_list_source(node, object_index, 800, ctx);
}

fn compile_list_path(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let object_index = compile_named_container(
        node,
        TYPE_LIST_PATH,
        parent_id,
        next_index,
        file,
        ctx,
        false,
    );
    resolve_list_source(node, object_index, 874, ctx);
}

fn compile_list_override(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let mut object = RivObject::new(TYPE_ARTBOARD_COMPONENT_LIST_OVERRIDE);
    set_name(&mut object, node);
    object.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    if node.attrs.contains_key("instanceWidth") {
        object.set(859, FieldKind::Float, PropertyValue::Float(parse_f32(node, "instanceWidth", -1.0, ctx.diagnostics)));
        write_named_unit(&mut object, node, "instanceWidthUnits", 856, ctx);
    } else if node.attrs.contains_key("instanceWidthUnits") {
        write_named_unit(&mut object, node, "instanceWidthUnits", 856, ctx);
    }
    if node.attrs.contains_key("instanceHeight") {
        object.set(860, FieldKind::Float, PropertyValue::Float(parse_f32(node, "instanceHeight", -1.0, ctx.diagnostics)));
        write_named_unit(&mut object, node, "instanceHeightUnits", 861, ctx);
    } else if node.attrs.contains_key("instanceHeightUnits") {
        write_named_unit(&mut object, node, "instanceHeightUnits", 861, ctx);
    }
    if let Some(scale) = node.attrs.get("instanceWidthScaleType") {
        match scale_type(scale) {
            Some(value) => object.set(862, FieldKind::Uint, PropertyValue::Uint(value)),
            None => unknown_name(node, ctx, format!("unknown instanceWidthScaleType {scale}")),
        }
    }
    if let Some(scale) = node.attrs.get("instanceHeightScaleType") {
        match scale_type(scale) {
            Some(value) => object.set(863, FieldKind::Uint, PropertyValue::Uint(value)),
            None => unknown_name(node, ctx, format!("unknown instanceHeightScaleType {scale}")),
        }
    }
    remember(&mut object, node, index, ctx);
    let object_index = file.objects.len();
    file.objects.push(object);
    match node.attrs.get("artboard") {
        Some(name) => ctx.pending.push(Pending::Artboard {
            object: object_index,
            key: 858,
            name: name.clone(),
            node: node.clone(),
        }),
        None => missing_name(node, ctx, "ArtboardComponentListOverride needs an artboard name"),
    }
    for child in &node.children {
        compile_any_child(child, index, next_index, file, ctx);
    }
}

fn compile_map_rule(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let mut rule = RivObject::new(TYPE_ARTBOARD_LIST_MAP_RULE);
    set_name(&mut rule, node);
    rule.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    remember(&mut rule, node, index, ctx);
    let object_index = file.objects.len();
    file.objects.push(rule);
    match node.attrs.get("artboard") {
        Some(name) => ctx.pending.push(Pending::Artboard {
            object: object_index,
            key: 934,
            name: name.clone(),
            node: node.clone(),
        }),
        None => missing_name(node, ctx, "ArtboardListMapRule needs an artboard name"),
    }
    match node.attrs.get("viewModel") {
        Some(name) => match ctx.view_models.get(name).copied() {
            Some(id) => set_uint(file, object_index, 935, id),
            None => missing_name(node, ctx, format!("no view model named {name}")),
        },
        None => missing_name(node, ctx, "ArtboardListMapRule needs a viewModel name"),
    }
    for child in &node.children {
        compile_any_child(child, index, next_index, file, ctx);
    }
}

fn resolve_list_source(node: &RmlNode, object_index: usize, key: u16, ctx: &mut Ctx) {
    match node.attrs.get("listSource") {
        Some(name) => ctx.pending.push(Pending::ListSource {
            object: object_index,
            key,
            name: name.clone(),
            node: node.clone(),
        }),
        None => missing_name(node, ctx, format!("{} needs a listSource name", node.name)),
    }
}

fn compile_scroll_constraint(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let mut constraint = RivObject::new(TYPE_SCROLL_CONSTRAINT);
    set_name(&mut constraint, node);
    constraint.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    set_optional_float(&mut constraint, node, "scrollOffsetX", 759, ctx);
    set_optional_float(&mut constraint, node, "scrollOffsetY", 760, ctx);
    set_optional_float(&mut constraint, node, "scrollPercentX", 761, ctx);
    set_optional_float(&mut constraint, node, "scrollPercentY", 762, ctx);
    if let Some(snap) = node.attrs.get("snap") {
        constraint.set(724, FieldKind::Bool, PropertyValue::Bool(parse_bool(snap)));
    }
    if let Some(virtualize) = node.attrs.get("virtualize") {
        constraint.set(850, FieldKind::Bool, PropertyValue::Bool(parse_bool(virtualize)));
    }
    if let Some(infinite) = node.attrs.get("infinite") {
        constraint.set(851, FieldKind::Bool, PropertyValue::Bool(parse_bool(infinite)));
    }
    if let Some(interactive) = node.attrs.get("interactive") {
        constraint.set(891, FieldKind::Bool, PropertyValue::Bool(parse_bool(interactive)));
    }
    if let Some(physics) = node.attrs.get("physicsType") {
        if let Ok(value) = physics.parse::<u64>() {
            constraint.set(727, FieldKind::Uint, PropertyValue::Uint(value));
        }
    }
    remember(&mut constraint, node, index, ctx);
    let object_index = file.objects.len();
    file.objects.push(constraint);
    if let Some(physics) = node.attrs.get("physics") {
        ctx.pending.push(Pending::Id {
            object: object_index,
            key: 726,
            name: physics.clone(),
            node: node.clone(),
        });
    }
    for child in &node.children {
        compile_any_child(child, index, next_index, file, ctx);
    }
}

fn compile_scroll_bar(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let mut bar = RivObject::new(TYPE_SCROLL_BAR_CONSTRAINT);
    set_name(&mut bar, node);
    bar.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    if let Some(auto_size) = node.attrs.get("autoSize") {
        bar.set(734, FieldKind::Bool, PropertyValue::Bool(parse_bool(auto_size)));
    }
    remember(&mut bar, node, index, ctx);
    let object_index = file.objects.len();
    file.objects.push(bar);
    if let Some(constraint) = node.attrs.get("scrollConstraint") {
        ctx.pending.push(Pending::Id {
            object: object_index,
            key: 725,
            name: constraint.clone(),
            node: node.clone(),
        });
    }
    for child in &node.children {
        compile_any_child(child, index, next_index, file, ctx);
    }
}

fn compile_physics(
    node: &RmlNode,
    type_key: u16,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let mut physics = RivObject::new(type_key);
    set_name(&mut physics, node);
    physics.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    if type_key == TYPE_ELASTIC_SCROLL_PHYSICS {
        set_optional_float(&mut physics, node, "friction", 728, ctx);
        set_optional_float(&mut physics, node, "speedMultiplier", 729, ctx);
        set_optional_float(&mut physics, node, "elasticFactor", 730, ctx);
    }
    remember(&mut physics, node, index, ctx);
    file.objects.push(physics);
    for child in &node.children {
        compile_any_child(child, index, next_index, file, ctx);
    }
}

fn compile_draggable(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let mut constraint = RivObject::new(TYPE_DRAGGABLE_CONSTRAINT);
    set_name(&mut constraint, node);
    constraint.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    if let Some(direction) = node.attrs.get("direction") {
        let value = match direction.as_str() {
            "horizontal" => 0,
            "vertical" => 1,
            "all" => 2,
            other => other.parse().unwrap_or(1),
        };
        constraint.set(722, FieldKind::Uint, PropertyValue::Uint(value));
    }
    remember(&mut constraint, node, index, ctx);
    file.objects.push(constraint);
    for child in &node.children {
        compile_any_child(child, index, next_index, file, ctx);
    }
}

fn compile_grid_track(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let mut track = RivObject::new(TYPE_GRID_TRACK);
    set_name(&mut track, node);
    track.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    set_optional_float(&mut track, node, "trackValue", 1063, ctx);
    set_optional_float(&mut track, node, "trackMaxValue", 1065, ctx);
    if let Some(collection) = node.attrs.get("collection") {
        let value = match collection.as_str() {
            "column" | "columns" => 0,
            "row" | "rows" => 1,
            other => other.parse().unwrap_or(0),
        };
        track.set(1061, FieldKind::Uint, PropertyValue::Uint(value));
    }
    if let Some(track_type) = node.attrs.get("trackType") {
        match grid_track_size(track_type, false) {
            Some(value) => track.set(1062, FieldKind::Uint, PropertyValue::Uint(value)),
            None => unknown_name(node, ctx, format!("unknown trackType {track_type}")),
        }
    } else if node.attrs.contains_key("trackValue") {
        track.set(1062, FieldKind::Uint, PropertyValue::Uint(1));
    }
    if let Some(track_type) = node.attrs.get("trackMaxType") {
        match grid_track_size(track_type, true) {
            Some(value) => track.set(1064, FieldKind::Uint, PropertyValue::Uint(value)),
            None => unknown_name(node, ctx, format!("unknown trackMaxType {track_type}")),
        }
    } else if node.attrs.contains_key("trackMaxValue") {
        track.set(1064, FieldKind::Uint, PropertyValue::Uint(2));
    }
    remember(&mut track, node, index, ctx);
    file.objects.push(track);
}

fn compile_grid_item(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let mut item = RivObject::new(TYPE_GRID_ITEM_PLACEMENT);
    set_name(&mut item, node);
    item.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    set_optional_signed(&mut item, node, "gridColumn", 1047, ctx);
    set_optional_signed(&mut item, node, "gridRow", 1048, ctx);
    set_optional_uint_attr(&mut item, node, "gridColumnSpan", 1049, ctx);
    set_optional_uint_attr(&mut item, node, "gridRowSpan", 1050, ctx);
    remember(&mut item, node, index, ctx);
    file.objects.push(item);
}

fn emit_default_style(
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
    source: Option<&RmlNode>,
) -> u64 {
    let index = *next_index;
    *next_index += 1;
    let mut style = RivObject::new(TYPE_LAYOUT_COMPONENT_STYLE);
    style.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    if let Some(node) = source {
        apply_style_attrs(&mut style, node, ctx);
        apply_sizing_attrs(&mut style, node, ctx);
    }
    file.objects.push(style);
    index
}

fn apply_style_attrs(object: &mut RivObject, node: &RmlNode, ctx: &mut Ctx) {
    if let Some(layout_type) = node.attrs.get("layoutType") {
        match layout_type.as_str() {
            "row" => {
                object.set(1059, FieldKind::Uint, PropertyValue::Uint(0));
                if !node.attrs.contains_key("flexDirection") {
                    object.set(598, FieldKind::Uint, PropertyValue::Uint(2));
                }
            }
            "column" => {
                object.set(1059, FieldKind::Uint, PropertyValue::Uint(0));
                if !node.attrs.contains_key("flexDirection") {
                    object.set(598, FieldKind::Uint, PropertyValue::Uint(0));
                }
            }
            "grid" => object.set(1059, FieldKind::Uint, PropertyValue::Uint(1)),
            "stack" => object.set(1059, FieldKind::Uint, PropertyValue::Uint(2)),
            other => ctx.diagnostics.push(Diagnostic::error(
                "rml.layout",
                node.file.clone(),
                node.line,
                node.column,
                format!("unknown layoutType {other}"),
            )),
        }
    }
    if let Some(direction) = node.attrs.get("flexDirection") {
        let value = match direction.as_str() {
            "column" => 0,
            "columnReverse" => 1,
            "row" => 2,
            "rowReverse" => 3,
            other => other.parse().unwrap_or(2),
        };
        object.set(598, FieldKind::Uint, PropertyValue::Uint(value));
    }
    if let Some(wrap) = node.attrs.get("flexWrap") {
        let value = match wrap.as_str() {
            "noWrap" => 0,
            "wrap" => 1,
            "wrapReverse" => 2,
            other => other.parse().unwrap_or(0),
        };
        object.set(604, FieldKind::Uint, PropertyValue::Uint(value));
    }
    if let Some(direction) = node.attrs.get("direction") {
        let value = match direction.as_str() {
            "inherit" => 0,
            "ltr" => 1,
            "rtl" => 2,
            other => other.parse().unwrap_or(0),
        };
        object.set(599, FieldKind::Uint, PropertyValue::Uint(value));
    }
    if let Some(alignment) = node.attrs.get("layoutAlignment") {
        if let Some(value) = alignment_type(alignment) {
            object.set(632, FieldKind::Uint, PropertyValue::Uint(value));
        }
    }
    if let Some(position) = node.attrs.get("positionType") {
        let value = match position.as_str() {
            "relative" | "static" => 1,
            "absolute" => 2,
            other => other.parse().unwrap_or(1),
        };
        object.set(597, FieldKind::Uint, PropertyValue::Uint(value));
    }
    for (attr, key, unit_attr, unit_key) in [
        ("paddingLeft", 512u16, "paddingLeftUnits", 617u16),
        ("paddingRight", 513, "paddingRightUnits", 618),
        ("paddingTop", 514, "paddingTopUnits", 619),
        ("paddingBottom", 515, "paddingBottomUnits", 620),
        ("marginLeft", 508, "marginLeftUnits", 613),
        ("marginRight", 509, "marginRightUnits", 614),
        ("marginTop", 510, "marginTopUnits", 615),
        ("marginBottom", 511, "marginBottomUnits", 616),
        ("gapHorizontal", 498, "gapHorizontalUnits", 625),
        ("gapVertical", 499, "gapVerticalUnits", 626),
        ("borderLeft", 504, "borderLeftUnits", 609),
        ("borderRight", 505, "borderRightUnits", 610),
        ("borderTop", 506, "borderTopUnits", 611),
        ("borderBottom", 507, "borderBottomUnits", 612),
        ("positionLeft", 516, "positionLeftUnits", 621),
        ("positionRight", 517, "positionRightUnits", 622),
        ("positionTop", 518, "positionTopUnits", 623),
        ("positionBottom", 519, "positionBottomUnits", 624),
    ] {
        set_length_with_units(object, node, attr, key, unit_attr, unit_key, None, ctx);
    }
    for (attr, key) in [
        ("cornerRadiusTL", 640u16),
        ("cornerRadiusTR", 641),
        ("cornerRadiusBL", 642),
        ("cornerRadiusBR", 643),
        ("interpolationTime", 592),
    ] {
        set_optional_float(object, node, attr, key, ctx);
    }
    if let Some(padding) = node.attrs.get("padding") {
        if let Ok(value) = padding.parse::<f32>() {
            for (key, unit_attr, unit_key) in [
                (512u16, "paddingLeftUnits", 617u16),
                (513, "paddingRightUnits", 618),
                (514, "paddingTopUnits", 619),
                (515, "paddingBottomUnits", 620),
            ] {
                object.set(key, FieldKind::Float, PropertyValue::Float(value));
                write_length_unit(object, node, unit_attr, unit_key, Some("paddingUnits"), ctx);
            }
        } else {
            ctx.diagnostics.push(Diagnostic::error(
                "rml.number",
                node.file.clone(),
                node.line,
                node.column,
                format!("padding {padding} is not a number"),
            ));
        }
    } else {
        for (unit_attr, unit_key) in [
            ("paddingLeftUnits", 617u16),
            ("paddingRightUnits", 618),
            ("paddingTopUnits", 619),
            ("paddingBottomUnits", 620),
        ] {
            if node.attrs.contains_key(unit_attr) || node.attrs.contains_key("paddingUnits") {
                write_length_unit(object, node, unit_attr, unit_key, Some("paddingUnits"), ctx);
            }
        }
    }
    if let Some(gap) = node.attrs.get("gap") {
        if let Ok(value) = gap.parse::<f32>() {
            object.set(498, FieldKind::Float, PropertyValue::Float(value));
            object.set(499, FieldKind::Float, PropertyValue::Float(value));
            write_length_unit(object, node, "gapHorizontalUnits", 625, Some("gapUnits"), ctx);
            write_length_unit(object, node, "gapVerticalUnits", 626, Some("gapUnits"), ctx);
        } else {
            ctx.diagnostics.push(Diagnostic::error(
                "rml.number",
                node.file.clone(),
                node.line,
                node.column,
                format!("gap {gap} is not a number"),
            ));
        }
    } else {
        if node.attrs.contains_key("gapHorizontalUnits") || node.attrs.contains_key("gapUnits") {
            write_length_unit(object, node, "gapHorizontalUnits", 625, Some("gapUnits"), ctx);
        }
        if node.attrs.contains_key("gapVerticalUnits") || node.attrs.contains_key("gapUnits") {
            write_length_unit(object, node, "gapVerticalUnits", 626, Some("gapUnits"), ctx);
        }
    }
    if let Some(radius) = node.attrs.get("cornerRadius") {
        if let Ok(value) = radius.parse::<f32>() {
            for key in [640u16, 641, 642, 643] {
                object.set(key, FieldKind::Float, PropertyValue::Float(value));
            }
        }
    }
    if let Some(style) = node.attrs.get("animationStyle") {
        let value = match style.as_str() {
            "none" => Some(0),
            "inherit" => Some(1),
            "custom" => Some(2),
            other => other.parse().ok(),
        };
        match value {
            Some(value) => object.set(589, FieldKind::Uint, PropertyValue::Uint(value)),
            None => unknown_name(node, ctx, format!("unknown animationStyle {style}")),
        }
    }
    if let Some(interpolation) = node.attrs.get("interpolation") {
        let value = match interpolation.as_str() {
            "hold" => Some(0),
            "linear" => Some(1),
            "cubic" => Some(2),
            "elastic" => Some(3),
            other => other.parse().ok(),
        };
        match value {
            Some(value) => object.set(590, FieldKind::Uint, PropertyValue::Uint(value)),
            None => unknown_name(node, ctx, format!("unknown interpolation {interpolation}")),
        }
    }
}

fn apply_sizing_attrs(object: &mut RivObject, node: &RmlNode, ctx: &mut Ctx) {
    if let Some(scale) = node.attrs.get("layoutWidthScaleType").and_then(|value| scale_type(value)) {
        object.set(655, FieldKind::Uint, PropertyValue::Uint(scale));
    }
    if let Some(scale) = node.attrs.get("layoutHeightScaleType").and_then(|value| scale_type(value)) {
        object.set(656, FieldKind::Uint, PropertyValue::Uint(scale));
    }
    if let Some(units) = node.attrs.get("widthUnits").and_then(|value| unit_value(value)) {
        object.set(607, FieldKind::Uint, PropertyValue::Uint(units));
    }
    if let Some(units) = node.attrs.get("heightUnits").and_then(|value| unit_value(value)) {
        object.set(608, FieldKind::Uint, PropertyValue::Uint(units));
    }
    if let Some(hug) = node.attrs.get("hugUnbounded") {
        object.set(451, FieldKind::Bool, PropertyValue::Bool(parse_bool(hug)));
    }
    set_length_with_units(object, node, "minWidth", 502, "minWidthUnits", 627, None, ctx);
    set_length_with_units(object, node, "maxWidth", 500, "maxWidthUnits", 629, None, ctx);
    set_length_with_units(object, node, "minHeight", 503, "minHeightUnits", 628, None, ctx);
    set_length_with_units(object, node, "maxHeight", 501, "maxHeightUnits", 630, None, ctx);
}

fn child_style_index(file: &RivFile, parent_id: u64) -> Option<u64> {
    let mut local = 0u64;
    let mut seen_artboard = false;
    for object in &file.objects {
        if object.type_key == 1 {
            seen_artboard = true;
            local = 0;
            continue;
        }
        if !seen_artboard {
            continue;
        }
        local += 1;
        if object.type_key == TYPE_LAYOUT_COMPONENT_STYLE
            && parent_of(object) == Some(parent_id)
        {
            return Some(local);
        }
    }
    None
}

fn style_object_for(file: &RivFile, ctx: &Ctx, node: &RmlNode, parent_id: u64) -> Option<usize> {
    if let Some(name) = node.attrs.get("style") {
        if let Some(id) = ctx.object_ids.get(name).copied() {
            return file_index_for_local(file, id);
        }
    }
    let mut seen_artboard = false;
    for (index, object) in file.objects.iter().enumerate() {
        if object.type_key == 1 {
            seen_artboard = true;
            continue;
        }
        if !seen_artboard {
            continue;
        }
        if object.type_key == TYPE_LAYOUT_COMPONENT_STYLE && parent_of(object) == Some(parent_id) {
            return Some(index);
        }
    }
    None
}

fn file_index_for_local(file: &RivFile, local_id: u64) -> Option<usize> {
    let mut local = 0u64;
    let mut seen_artboard = false;
    let mut found = None;
    for (index, object) in file.objects.iter().enumerate() {
        if object.type_key == 1 {
            seen_artboard = true;
            local = 0;
            found = None;
            continue;
        }
        if !seen_artboard {
            continue;
        }
        local += 1;
        if local == local_id {
            found = Some(index);
        }
    }
    found
}

fn parent_of(object: &RivObject) -> Option<u64> {
    match object.property(PROP_PARENT_ID).map(|property| &property.value) {
        Some(PropertyValue::Uint(parent)) => Some(*parent),
        _ => None,
    }
}

fn artboard_needs_style(node: &RmlNode) -> bool {
    node.children.iter().any(contains_layout)
}

fn contains_layout(node: &RmlNode) -> bool {
    matches!(
        node.name.as_str(),
        "LayoutComponent" | "LayoutComponentStyle" | "NestedArtboardLayout" | "NestedArtboardLeaf"
    ) || node.children.iter().any(contains_layout)
}

fn set_optional_float(object: &mut RivObject, node: &RmlNode, attr: &str, key: u16, ctx: &mut Ctx) {
    if node.attrs.contains_key(attr) {
        object.set(key, FieldKind::Float, PropertyValue::Float(parse_f32(node, attr, 0.0, ctx.diagnostics)));
    }
}

fn set_length_with_units(
    object: &mut RivObject,
    node: &RmlNode,
    attr: &str,
    key: u16,
    unit_attr: &str,
    unit_key: u16,
    group_unit: Option<&str>,
    ctx: &mut Ctx,
) {
    if node.attrs.contains_key(attr) {
        object.set(key, FieldKind::Float, PropertyValue::Float(parse_f32(node, attr, 0.0, ctx.diagnostics)));
        write_length_unit(object, node, unit_attr, unit_key, group_unit, ctx);
    } else if node.attrs.contains_key(unit_attr) || group_unit.is_some_and(|name| node.attrs.contains_key(name)) {
        write_length_unit(object, node, unit_attr, unit_key, group_unit, ctx);
    }
}

fn write_length_unit(
    object: &mut RivObject,
    node: &RmlNode,
    unit_attr: &str,
    unit_key: u16,
    group_unit: Option<&str>,
    ctx: &mut Ctx,
) {
    let named = node
        .attrs
        .get(unit_attr)
        .or_else(|| group_unit.and_then(|name| node.attrs.get(name)));
    let units = match named {
        Some(value) => match unit_value(value) {
            Some(units) => units,
            None => {
                unknown_name(node, ctx, format!("unknown unit {value}"));
                1
            }
        },
        None => 1,
    };
    object.set(unit_key, FieldKind::Uint, PropertyValue::Uint(units));
}

fn write_named_unit(object: &mut RivObject, node: &RmlNode, unit_attr: &str, unit_key: u16, ctx: &mut Ctx) {
    write_length_unit(object, node, unit_attr, unit_key, None, ctx);
}

fn set_optional_signed(object: &mut RivObject, node: &RmlNode, attr: &str, key: u16, ctx: &mut Ctx) {
    let Some(raw) = node.attrs.get(attr) else {
        return;
    };
    match raw.parse::<i16>() {
        Ok(value) => object.set(key, FieldKind::Uint, PropertyValue::Uint(zigzag(i32::from(value)))),
        Err(_) => ctx.diagnostics.push(Diagnostic::error(
            "rml.number",
            node.file.clone(),
            node.line,
            node.column,
            format!("{attr} {raw} is not a signed cell index"),
        )),
    }
}

fn set_optional_uint_attr(object: &mut RivObject, node: &RmlNode, attr: &str, key: u16, ctx: &mut Ctx) {
    let Some(raw) = node.attrs.get(attr) else {
        return;
    };
    match raw.parse::<u16>() {
        Ok(value) => object.set(key, FieldKind::Uint, PropertyValue::Uint(u64::from(value))),
        Err(_) => ctx.diagnostics.push(Diagnostic::error(
            "rml.number",
            node.file.clone(),
            node.line,
            node.column,
            format!("{attr} {raw} is not a span"),
        )),
    }
}

fn zigzag(value: i32) -> u64 {
    u64::from(((value as u32) << 1) ^ ((value >> 31) as u32))
}

fn grid_track_size(value: &str, max: bool) -> Option<u64> {
    let base = match value {
        "auto" => 0,
        "points" | "point" => 1,
        "percent" => 2,
        "fr" => 3,
        "none" if max => return Some(0),
        other => other.parse().ok()?,
    };
    Some(if max { base + 1 } else { base })
}

fn missing_name(node: &RmlNode, ctx: &mut Ctx, message: impl Into<String>) {
    ctx.diagnostics.push(Diagnostic::error(
        "rml.ref",
        node.file.clone(),
        node.line,
        node.column,
        message,
    ));
}

fn unknown_name(node: &RmlNode, ctx: &mut Ctx, message: impl Into<String>) {
    ctx.diagnostics.push(Diagnostic::error(
        "rml.layout",
        node.file.clone(),
        node.line,
        node.column,
        message,
    ));
}

fn set_uint(file: &mut RivFile, object: usize, key: u16, value: u64) {
    if let Some(object) = file.objects.get_mut(object) {
        object.set(key, FieldKind::Uint, PropertyValue::Uint(value));
    }
}

fn set_float(file: &mut RivFile, object: usize, key: u16, value: f32) {
    if let Some(object) = file.objects.get_mut(object) {
        object.set(key, FieldKind::Float, PropertyValue::Float(value));
    }
}

fn set_bool(file: &mut RivFile, object: usize, key: u16, value: bool) {
    if let Some(object) = file.objects.get_mut(object) {
        object.set(key, FieldKind::Bool, PropertyValue::Bool(value));
    }
}

fn parse_bool(value: &str) -> bool {
    value != "false" && value != "0"
}

fn scale_type(value: &str) -> Option<u64> {
    Some(match value {
        "fixed" => 0,
        "fill" => 1,
        "hug" => 2,
        other => other.parse().ok()?,
    })
}

fn unit_value(value: &str) -> Option<u64> {
    Some(match value {
        "undefined" => 0,
        "points" | "point" => 1,
        "percent" => 2,
        "auto" => 3,
        other => other.parse().ok()?,
    })
}

fn alignment_type(value: &str) -> Option<u64> {
    Some(match value {
        "topLeft" => 0,
        "topCenter" => 1,
        "topRight" => 2,
        "centerLeft" => 3,
        "center" => 4,
        "centerRight" => 5,
        "bottomLeft" => 6,
        "bottomCenter" => 7,
        "bottomRight" => 8,
        "spaceBetweenStart" => 9,
        "spaceBetweenCenter" => 10,
        "spaceBetweenEnd" => 11,
        other => other.parse().ok()?,
    })
}

fn fit_mode(value: &str) -> Option<u64> {
    Some(match value {
        "fill" => 0,
        "contain" => 1,
        "cover" => 2,
        "fitWidth" => 3,
        "fitHeight" => 4,
        "none" => 5,
        "scaleDown" => 6,
        "layout" => 7,
        other => other.parse().ok()?,
    })
}

pub fn property_key(name: &str) -> Option<u16> {
    Some(match name {
        "clip" => 196,
        "style" => 494,
        "fractionalWidth" => 706,
        "fractionalHeight" => 707,
        "layoutType" => 1059,
        "flexDirection" => 598,
        "direction" => 599,
        "flexWrap" => 604,
        "layoutAlignment" => 632,
        "paddingLeft" => 512,
        "paddingRight" => 513,
        "paddingTop" => 514,
        "paddingBottom" => 515,
        "gapHorizontal" => 498,
        "gapVertical" => 499,
        "positionType" => 597,
        "layoutWidthScaleType" => 655,
        "layoutHeightScaleType" => 656,
        "scrollOffsetX" => 759,
        "scrollOffsetY" => 760,
        "scrollPercentX" => 761,
        "scrollPercentY" => 762,
        "instanceWidth" => 663,
        "instanceHeight" => 664,
        "marginLeft" => 508,
        "marginRight" => 509,
        "marginTop" => 510,
        "marginBottom" => 511,
        "borderLeft" => 504,
        "borderRight" => 505,
        "borderTop" => 506,
        "borderBottom" => 507,
        "positionLeft" => 516,
        "positionRight" => 517,
        "positionTop" => 518,
        "positionBottom" => 519,
        "cornerRadiusTL" => 640,
        "cornerRadiusTR" => 641,
        "cornerRadiusBL" => 642,
        "cornerRadiusBR" => 643,
        "animationStyle" => 589,
        "interpolation" => 590,
        "interpolationTime" => 592,
        "widthUnits" => 607,
        "heightUnits" => 608,
        "minWidth" => 502,
        "maxWidth" => 500,
        "minHeight" => 503,
        "maxHeight" => 501,
        "hugUnbounded" => 451,
        "paddingLeftUnits" => 617,
        "paddingRightUnits" => 618,
        "paddingTopUnits" => 619,
        "paddingBottomUnits" => 620,
        "marginLeftUnits" => 613,
        "marginRightUnits" => 614,
        "marginTopUnits" => 615,
        "marginBottomUnits" => 616,
        "borderLeftUnits" => 609,
        "borderRightUnits" => 610,
        "borderTopUnits" => 611,
        "borderBottomUnits" => 612,
        "positionLeftUnits" => 621,
        "positionRightUnits" => 622,
        "positionTopUnits" => 623,
        "positionBottomUnits" => 624,
        "gapHorizontalUnits" => 625,
        "gapVerticalUnits" => 626,
        "minWidthUnits" => 627,
        "minHeightUnits" => 628,
        "maxWidthUnits" => 629,
        "maxHeightUnits" => 630,
        "instanceWidthScaleType" => 667,
        "instanceHeightScaleType" => 668,
        _ => return None,
    })
}

