//! Data binding authoring: view models, binds, converters, lists, and listeners.

use crate::compile::{parse_f32, Ctx};
use crate::diagnostic::Diagnostic;
use crate::rml::RmlNode;
use riv_format::data::{
    converter_object, data_bind_context, set_bool, set_bytes, set_color, set_float, set_uint,
    view_model_object, FLAG_NAME_BASED, FLAG_ONCE, FLAG_SOURCE_TO_TARGET_FIRST, FLAG_TO_SOURCE,
    FLAG_TWO_WAY, PROP_ARTBOARD_VIEW_MODEL, PROP_COMPONENT_NAME, PROP_COMPONENT_PROPS,
    PROP_INSTANCE_PROPERTY, PROP_INSTANCE_VIEW_MODEL, PROP_VIEW_MODEL_NAME, TYPE_SCRIPT_CONVERTER,
};
use riv_format::{FieldKind, PropertyValue, RivFile, RivObject, PROP_PARENT_ID};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct DataIndex {
    pub view_models: BTreeMap<String, u32>,
    pub properties: BTreeMap<String, Vec<VmProperty>>,
    pub instances: BTreeMap<String, Vec<String>>,
    pub converters: BTreeMap<String, u32>,
    pub enums: BTreeMap<String, u32>,
    pub enum_values: BTreeMap<String, Vec<String>>,
    pub artboard_view_model: String,
    pub bind_view_model: String,
    pub interpolators: BTreeMap<String, u32>,
    pending_converters: Vec<PendingName>,
    pending_view_models: Vec<PendingName>,
    pending_enums: Vec<PendingName>,
    pending_interpolators: Vec<PendingName>,
    pending_list_instances: Vec<PendingListInstance>,
}

#[derive(Clone)]
pub struct VmProperty {
    pub name: String,
    pub nested: Option<String>,
}

struct PendingName {
    object: usize,
    key: u16,
    name: String,
    node: RmlNode,
}

struct PendingListInstance {
    object: usize,
    view_model: String,
    instance: String,
    node: RmlNode,
}

pub fn is_bind_node(node: &RmlNode) -> bool {
    matches!(node.name.as_str(), "DataBind" | "DataBindContext")
}

pub fn is_file_root(name: &str) -> bool {
    matches!(
        name,
        "ViewModel"
            | "DataEnum"
            | "DataEnumCustom"
            | "DataConverterStringPad"
            | "DataConverterStringTrim"
            | "DataConverterToString"
            | "DataConverterStringRemoveZeros"
            | "DataConverterStringTemplate"
            | "DataConverterRounder"
            | "DataConverterOperation"
            | "DataConverterRangeMapper"
            | "DataConverterInterpolator"
            | "DataConverterFormula"
            | "DataConverterToNumber"
            | "DataConverterBooleanNegate"
            | "DataConverterNumberToList"
            | "DataConverterListToLength"
            | "DataConverterTrigger"
            | "DataConverterGroup"
    )
}

pub fn compile_file_roots(roots: &[RmlNode], file: &mut RivFile, ctx: &mut Ctx) {
    for root in roots {
        if root.name == "DataEnum" || root.name == "DataEnumCustom" {
            compile_enum(root, file, ctx);
        }
    }
    for root in roots {
        if root.name == "ViewModel" {
            compile_view_model(root, file, ctx);
        }
    }
    for root in roots {
        if is_file_interpolator(&root.name) {
            compile_file_interpolator(root, file, ctx);
        }
    }
    for root in roots {
        if is_file_root(&root.name) && root.name != "ViewModel" && !root.name.starts_with("DataEnum")
        {
            compile_converter(root, file, ctx);
        }
    }
    resolve_data_pending(file, ctx);
}

fn is_file_interpolator(name: &str) -> bool {
    matches!(
        name,
        "CubicInterpolator" | "CubicValueInterpolator" | "ElasticInterpolator"
    )
}

fn compile_file_interpolator(node: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
    let index = ctx.data.interpolators.len() as u32;
    let type_key = match node.name.as_str() {
        "CubicValueInterpolator" => 138,
        "ElasticInterpolator" => 174,
        _ => 139,
    };
    let mut object = RivObject::new(type_key);
    if node.name == "ElasticInterpolator" {
        let easing = match node.attrs.get("easing").map(String::as_str) {
            Some("easeOut") => 1,
            Some("easeInOut") => 2,
            _ => 0,
        };
        set_uint(&mut object, 405, easing);
        set_float(&mut object, 406, parse_f32(node, "amplitude", 1.0, ctx.diagnostics));
        set_float(&mut object, 407, parse_f32(node, "period", 1.0, ctx.diagnostics));
    } else {
        set_float(&mut object, 63, parse_f32(node, "x1", 0.42, ctx.diagnostics));
        set_float(&mut object, 64, parse_f32(node, "y1", 0.0, ctx.diagnostics));
        set_float(&mut object, 65, parse_f32(node, "x2", 0.58, ctx.diagnostics));
        set_float(&mut object, 66, parse_f32(node, "y2", 1.0, ctx.diagnostics));
    }
    if let Some(name) = node.attrs.get("name") {
        set_bytes(&mut object, PROP_COMPONENT_NAME, name.clone().into_bytes());
        ctx.data.interpolators.insert(name.clone(), index);
    }
    file.objects.push(object);
}

pub fn bind_artboard(node: &RmlNode, artboard_object: usize, file: &mut RivFile, ctx: &mut Ctx) {
    ctx.data.artboard_view_model = node.attrs.get("viewModel").cloned().unwrap_or_default();
    if let Some(name) = node.attrs.get("viewModel") {
        if let Some(id) = ctx.data.view_models.get(name).copied() {
            set_uint(&mut file.objects[artboard_object], PROP_ARTBOARD_VIEW_MODEL, u64::from(id));
        } else {
            ctx.diagnostics.push(Diagnostic::error(
                "rml.ref",
                node.file.clone(),
                node.line,
                node.column,
                format!("no view model named {name}"),
            ));
        }
    }
    compile_bind_children(node, "Artboard", file, ctx);
}

pub fn compile_bind_children(node: &RmlNode, target: &str, file: &mut RivFile, ctx: &mut Ctx) {
    for child in &node.children {
        if is_bind_node(child) {
            compile_bind(child, target, file, ctx);
        }
    }
}

pub fn compile_artboard_child(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) -> bool {
    match node.name.as_str() {
        "DataBind" | "DataBindContext" => true,
        "CustomPropertyGroup" => {
            let index = emit_component(node, 548, parent_id, next_index, file, ctx);
            compile_bind_children(node, "CustomPropertyGroup", file, ctx);
            for child in &node.children {
                if !is_bind_node(child) {
                    compile_artboard_child(child, index, next_index, file, ctx);
                }
            }
            true
        }
        "CustomPropertyNumber" => {
            emit_custom(node, 127, parent_id, next_index, file, ctx, |object, node, ctx| {
                set_float(object, 243, parse_f32(node, "propertyValue", 0.0, ctx.diagnostics));
            });
            true
        }
        "CustomPropertyString" => {
            emit_custom(node, 130, parent_id, next_index, file, ctx, |object, node, _| {
                let value = node.attrs.get("propertyValue").cloned().unwrap_or_default();
                set_bytes(object, 246, value.into_bytes());
            });
            true
        }
        "CustomPropertyBoolean" => {
            emit_custom(node, 129, parent_id, next_index, file, ctx, |object, node, _| {
                set_bool(object, 245, truthy(node, "propertyValue"));
            });
            true
        }
        "CustomPropertyColor" => {
            emit_custom(node, 592, parent_id, next_index, file, ctx, |object, node, ctx| {
                if let Some(value) = parse_color(node.attrs.get("propertyValue").map(String::as_str).unwrap_or("FF1D1D1D"))
                {
                    set_color(object, 836, value);
                } else {
                    ctx.diagnostics.push(Diagnostic::error(
                        "rml.color",
                        node.file.clone(),
                        node.line,
                        node.column,
                        "invalid propertyValue color",
                    ));
                }
            });
            true
        }
        "CustomPropertyTrigger" => {
            emit_custom(node, 613, parent_id, next_index, file, ctx, |_, _, _| {});
            true
        }
        "CustomPropertyEnum" => {
            let object_index = file.objects.len();
            emit_custom(node, 616, parent_id, next_index, file, ctx, |object, node, _| {
                if let Some(value) = node.attrs.get("propertyValue") {
                    set_uint(object, 872, value.parse().unwrap_or(0));
                }
            });
            if let Some(name) = node.attrs.get("enum") {
                ctx.data.pending_enums.push(PendingName {
                    object: object_index,
                    key: 873,
                    name: name.clone(),
                    node: node.clone(),
                });
            }
            true
        }
        "ViewModelInstance" => {
            let index = emit_component(node, 437, parent_id, next_index, file, ctx);
            if let Some(name) = node.attrs.get("viewModel") {
                if let Some(id) = ctx.data.view_models.get(name).copied() {
                    let object_index = file.objects.len() - 1;
                    set_uint(
                        &mut file.objects[object_index],
                        PROP_INSTANCE_VIEW_MODEL,
                        u64::from(id),
                    );
                }
            }
            let view_model = node
                .attrs
                .get("viewModel")
                .cloned()
                .unwrap_or_else(|| ctx.data.artboard_view_model.clone());
            for child in &node.children {
                compile_instance_value(child, Some(index), next_index, file, ctx, true, &view_model);
            }
            true
        }
        "BindableProperty"
        | "BindablePropertyString"
        | "BindablePropertyBoolean"
        | "BindablePropertyNumber"
        | "BindablePropertyEnum"
        | "BindablePropertyColor"
        | "BindablePropertyTrigger"
        | "BindablePropertyInteger"
        | "BindablePropertyAsset"
        | "BindablePropertyList"
        | "BindablePropertyId"
        | "BindablePropertyArtboard"
        | "BindablePropertyViewModel" => {
            compile_bindable(node, file, ctx);
            true
        }
        "ListenerInputTypeViewModel" | "ListenerViewModelChange" | "TransitionViewModelCondition" => {
            false
        }
        _ => false,
    }
}

pub fn compile_listener_extras(node: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
    for child in &node.children {
        match child.name.as_str() {
            "ListenerInputTypeViewModel" => {
                let mut input = RivObject::new(660);
                let path = resolve_path(
                    child.attrs.get("path").map(String::as_str).unwrap_or(""),
                    ctx,
                );
                set_uint(&mut input, 965, 11);
                set_bytes(&mut input, 963, riv_format::data::encode_path(&path));
                file.objects.push(input);
            }
            "ListenerViewModelChange" => compile_view_model_change(child, file, ctx),
            name if name.starts_with("BindableProperty") => compile_bindable(child, file, ctx),
            _ => {}
        }
    }
}

pub fn compile_transition_extras(node: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
    if node.name != "TransitionViewModelCondition" {
        return;
    }
    let mut condition = RivObject::new(482);
    if let Some(op) = node.attrs.get("opValue").or_else(|| node.attrs.get("op")) {
        set_uint(&mut condition, 650, parse_op(op));
    }
    file.objects.push(condition);
    for child in &node.children {
        compile_comparator(child, file, ctx);
    }
}

fn compile_view_model_change(node: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
    for child in &node.children {
        if child.name.starts_with("BindableProperty") {
            compile_bindable(child, file, ctx);
        }
    }
    let mut action = RivObject::new(487);
    if let Some(value) = node.attrs.get("value") {
        set_uint(&mut action, 453, value.parse().unwrap_or(0));
    }
    file.objects.push(action);
}

fn compile_bindable(node: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
    let (type_key, value_key, kind) = match node.name.as_str() {
        "BindablePropertyString" => (471, 635, "string"),
        "BindablePropertyBoolean" => (472, 634, "bool"),
        "BindablePropertyNumber" => (473, 636, "float"),
        "BindablePropertyEnum" => (474, 637, "uint"),
        "BindablePropertyColor" => (475, 638, "color"),
        "BindablePropertyTrigger" => (503, 686, "uint"),
        "BindablePropertyInteger" => (567, 686, "uint"),
        "BindablePropertyAsset" => (588, 824, "uint"),
        "BindablePropertyList" => (590, 835, "bytes"),
        "BindablePropertyId" => (596, 823, "uint"),
        "BindablePropertyArtboard" => (597, 846, "uint"),
        "BindablePropertyViewModel" => (662, 577, "uint"),
        _ => (9, 0, "none"),
    };
    let mut object = RivObject::new(type_key);
    if let Some(value) = node.attrs.get("propertyValue").or_else(|| node.attrs.get("value")) {
        match kind {
            "string" => set_bytes(&mut object, value_key, value.clone().into_bytes()),
            "bool" => set_bool(&mut object, value_key, value != "false" && value != "0"),
            "float" => set_float(&mut object, value_key, value.parse().unwrap_or(0.0)),
            "color" => {
                if let Some(color) = parse_color(value) {
                    set_color(&mut object, value_key, color);
                }
            }
            "uint" => set_uint(&mut object, value_key, value.parse().unwrap_or(0)),
            _ => {}
        }
    }
    file.objects.push(object);
    compile_bind_children(node, &node.name, file, ctx);
    for child in &node.children {
        if child.name.starts_with("BindableProperty") {
            compile_bindable(child, file, ctx);
        } else if child.name == "DataBind" || child.name == "DataBindContext" {
            // already compiled immediately after the bindable target
        } else if child.name.starts_with("Transition") {
            compile_comparator(child, file, ctx);
        }
    }
}

fn compile_comparator(node: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
    match node.name.as_str() {
        "TransitionPropertyViewModelComparator" => {
            for child in &node.children {
                if child.name.starts_with("BindableProperty") {
                    compile_bindable(child, file, ctx);
                }
            }
            file.objects.push(RivObject::new(479));
        }
        "TransitionValueBooleanComparator" => {
            let mut object = RivObject::new(481);
            set_bool(&mut object, 647, truthy(node, "value"));
            file.objects.push(object);
        }
        "TransitionValueColorComparator" => {
            let mut object = RivObject::new(483);
            if let Some(color) = parse_color(node.attrs.get("value").map(String::as_str).unwrap_or("FF000000"))
            {
                set_color(&mut object, 651, color);
            }
            file.objects.push(object);
        }
        "TransitionValueNumberComparator" => {
            let mut object = RivObject::new(484);
            set_float(&mut object, 652, parse_f32(node, "value", 0.0, ctx.diagnostics));
            file.objects.push(object);
        }
        "TransitionValueEnumComparator" => {
            let mut object = RivObject::new(485);
            set_uint(&mut object, 653, node.attrs.get("value").and_then(|v| v.parse().ok()).unwrap_or(0));
            file.objects.push(object);
        }
        "TransitionValueStringComparator" => {
            let mut object = RivObject::new(486);
            let value = node.attrs.get("value").cloned().unwrap_or_default();
            set_bytes(&mut object, 654, value.into_bytes());
            file.objects.push(object);
        }
        "TransitionValueTriggerComparator" => {
            file.objects.push(RivObject::new(505));
        }
        "TransitionValueAssetComparator" => {
            file.objects.push(RivObject::new(602));
        }
        "TransitionValueArtboardComparator" => {
            file.objects.push(RivObject::new(630));
        }
        _ => {}
    }
}

fn compile_enum(node: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
    let type_key = if node.name == "DataEnumCustom" { 438 } else { 510 };
    let index = ctx.data.enums.len() as u32;
    let mut object = RivObject::new(type_key);
    if let Some(name) = node.attrs.get("name") {
        if node.name == "DataEnumCustom" {
            set_bytes(&mut object, 572, name.clone().into_bytes());
        }
        ctx.data.enums.insert(name.clone(), index);
    }
    file.objects.push(object);
    let mut values = Vec::new();
    for child in &node.children {
        if child.name != "DataEnumValue" {
            continue;
        }
        let mut value = RivObject::new(445);
        let key = child
            .attrs
            .get("key")
            .or_else(|| child.attrs.get("name"))
            .cloned()
            .unwrap_or_default();
        let label = child.attrs.get("value").cloned().unwrap_or_else(|| key.clone());
        set_bytes(&mut value, 578, key.clone().into_bytes());
        set_bytes(&mut value, 579, label.into_bytes());
        file.objects.push(value);
        values.push(key);
    }
    if let Some(name) = node.attrs.get("name") {
        ctx.data.enum_values.insert(name.clone(), values);
    }
}

fn compile_view_model(node: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
    let index = ctx.data.view_models.len() as u32;
    let name = node.attrs.get("name").cloned().unwrap_or_default();
    let vm_type = match node.attrs.get("viewModelType").map(String::as_str) {
        Some("global") => 2,
        Some("textInput") => 1,
        Some(other) => other.parse().unwrap_or(0),
        None => 0,
    };
    file.objects
        .push(view_model_object(if name.is_empty() { None } else { Some(&name) }, vm_type));
    if !name.is_empty() {
        ctx.data.view_models.insert(name.clone(), index);
    }
    let mut properties = Vec::new();
    for child in &node.children {
        if child.name.starts_with("ViewModelProperty") {
            compile_vm_property(child, file, ctx, &mut properties);
        }
    }
    if !name.is_empty() {
        ctx.data.properties.insert(name.clone(), properties);
        ctx.data.instances.entry(name.clone()).or_default();
    }
    for child in &node.children {
        if child.name == "ViewModelInstance" {
            compile_file_instance(child, &name, file, ctx);
        }
    }
}

fn compile_vm_property(
    node: &RmlNode,
    file: &mut RivFile,
    ctx: &mut Ctx,
    properties: &mut Vec<VmProperty>,
) {
    let type_key = match node.name.as_str() {
        "ViewModelPropertyNumber" => 431,
        "ViewModelPropertyString" => 443,
        "ViewModelPropertyBoolean" => 448,
        "ViewModelPropertyColor" => 440,
        "ViewModelPropertyTrigger" => 502,
        "ViewModelPropertyEnum" => 509,
        "ViewModelPropertyEnumCustom" => 439,
        "ViewModelPropertyList" => 434,
        "ViewModelPropertyViewModel" => 436,
        "ViewModelPropertyArtboard" => 598,
        "ViewModelPropertyAssetImage" => 585,
        "ViewModelPropertyAssetFont" => 1034,
        "ViewModelPropertyAssetBlob" => 1043,
        "ViewModelPropertySymbolListIndex" => 564,
        _ => return,
    };
    let object_index = file.objects.len();
    let mut object = RivObject::new(type_key);
    let prop_name = node.attrs.get("name").cloned().unwrap_or_default();
    if !prop_name.is_empty() {
        set_bytes(&mut object, PROP_VIEW_MODEL_NAME, prop_name.clone().into_bytes());
    }
    if let Some(props) = node.attrs.get("componentProps") {
        set_uint(&mut object, PROP_COMPONENT_PROPS, component_props(props));
    }
    file.objects.push(object);
    if node.name == "ViewModelPropertyViewModel" {
        if let Some(nested) = node.attrs.get("viewModel") {
            ctx.data.pending_view_models.push(PendingName {
                object: object_index,
                key: 565,
                name: nested.clone(),
                node: node.clone(),
            });
        }
    }
    if node.name == "ViewModelPropertyEnumCustom" {
        if let Some(name) = node.attrs.get("enum") {
            ctx.data.pending_enums.push(PendingName {
                object: object_index,
                key: 574,
                name: name.clone(),
                node: node.clone(),
            });
        }
    }
    properties.push(VmProperty {
        name: prop_name,
        nested: node.attrs.get("viewModel").cloned(),
    });
}

fn compile_file_instance(node: &RmlNode, view_model: &str, file: &mut RivFile, ctx: &mut Ctx) {
    let mut object = RivObject::new(437);
    if let Some(name) = node.attrs.get("name") {
        set_bytes(&mut object, PROP_COMPONENT_NAME, name.clone().into_bytes());
        ctx.data
            .instances
            .entry(view_model.to_string())
            .or_default()
            .push(name.clone());
    } else {
        ctx.data
            .instances
            .entry(view_model.to_string())
            .or_default()
            .push(String::new());
    }
    if let Some(id) = ctx.data.view_models.get(view_model).copied() {
        set_uint(&mut object, PROP_INSTANCE_VIEW_MODEL, u64::from(id));
    }
    file.objects.push(object);
    let mut next_index = 0;
    for child in &node.children {
        compile_instance_value(child, None, &mut next_index, file, ctx, false, view_model);
    }
}

fn compile_instance_value(
    node: &RmlNode,
    parent_id: Option<u64>,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
    artboard_child: bool,
    view_model: &str,
) {
    if node.name == "ViewModelInstanceListItem" {
        let object = RivObject::new(427);
        let object_index = file.objects.len();
        file.objects.push(object);
        if let Some(name) = node.attrs.get("viewModel") {
            ctx.data.pending_view_models.push(PendingName {
                object: object_index,
                key: 549,
                name: name.clone(),
                node: node.clone(),
            });
            if let Some(instance) = node.attrs.get("viewModelInstance") {
                ctx.data.pending_list_instances.push(PendingListInstance {
                    object: object_index,
                    view_model: name.clone(),
                    instance: instance.clone(),
                    node: node.clone(),
                });
            }
        } else if let Some(instance) = node.attrs.get("viewModelInstance") {
            ctx.data.pending_list_instances.push(PendingListInstance {
                object: object_index,
                view_model: String::new(),
                instance: instance.clone(),
                node: node.clone(),
            });
        }
        return;
    }
    let type_key = match node.name.as_str() {
        "ViewModelInstanceNumber" => 442,
        "ViewModelInstanceString" => 433,
        "ViewModelInstanceBoolean" => 449,
        "ViewModelInstanceColor" => 426,
        "ViewModelInstanceTrigger" => 501,
        "ViewModelInstanceEnum" => 432,
        "ViewModelInstanceList" => 441,
        "ViewModelInstanceViewModel" => 444,
        "ViewModelInstanceArtboard" => 599,
        "ViewModelInstanceAssetImage" => 587,
        "ViewModelInstanceAssetFont" => 1035,
        "ViewModelInstanceAssetBlob" => 1044,
        "ViewModelInstanceSymbolListIndex" => 566,
        _ => return,
    };
    let mut object = RivObject::new(type_key);
    if artboard_child {
        let index = *next_index;
        *next_index += 1;
        if let Some(parent) = parent_id {
            object.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent));
        }
        if let Some(name) = node.attrs.get("name") {
            ctx.names.insert(name.clone(), index);
            ctx.object_ids.insert(name.clone(), index);
        }
    }
    if let Some(name) = node.attrs.get("name") {
        set_bytes(&mut object, PROP_COMPONENT_NAME, name.clone().into_bytes());
        if let Some(property_id) = property_index(ctx, view_model, name) {
            set_uint(&mut object, PROP_INSTANCE_PROPERTY, property_id as u64);
        }
    }
    write_instance_value(&mut object, node, ctx);
    file.objects.push(object);
    let previous = ctx.data.bind_view_model.clone();
    ctx.data.bind_view_model = view_model.to_string();
    compile_bind_children(node, &node.name, file, ctx);
    ctx.data.bind_view_model = previous;
    if node.name == "ViewModelInstanceList" {
        for child in &node.children {
            compile_instance_value(child, parent_id, next_index, file, ctx, artboard_child, view_model);
        }
    }
}

fn write_instance_value(object: &mut RivObject, node: &RmlNode, ctx: &mut Ctx) {
    let Some(value) = node.attrs.get("propertyValue") else {
        return;
    };
    match node.name.as_str() {
        "ViewModelInstanceNumber" => set_float(object, 575, value.parse().unwrap_or(0.0)),
        "ViewModelInstanceString" => set_bytes(object, 561, value.clone().into_bytes()),
        "ViewModelInstanceBoolean" => set_bool(object, 593, value != "false" && value != "0"),
        "ViewModelInstanceColor" => {
            if let Some(color) = parse_color(value) {
                set_color(object, 555, color);
            }
        }
        "ViewModelInstanceEnum" => {
            if let Ok(index) = value.parse::<u64>() {
                set_uint(object, 560, index);
            } else {
                set_uint(object, 560, enum_value_index(ctx, value));
            }
        }
        "ViewModelInstanceViewModel" => set_uint(object, 577, value.parse().unwrap_or(0)),
        "ViewModelInstanceArtboard" => {
            if let Some(id) = ctx.artboards.get(value).copied() {
                set_uint(object, 846, id);
            }
        }
        "ViewModelInstanceSymbolListIndex" => set_uint(object, 814, value.parse().unwrap_or(0)),
        "ViewModelInstanceAssetImage" | "ViewModelInstanceAssetFont" | "ViewModelInstanceAssetBlob" => {
            if let Some(slot) = ctx.assets.get(value) {
                set_uint(object, 824, slot.index);
            }
        }
        _ => {}
    }
}

fn compile_converter(node: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
    if node.name == "DataConverterScript" || node.name.contains("Scripted") {
        ctx.diagnostics.push(Diagnostic::error(
            "data.script_converter",
            node.file.clone(),
            node.line,
            node.column,
            "script converters stay out of scope",
        ));
        return;
    }
    let type_key = converter_type(&node.name);
    if type_key == 0 || type_key == TYPE_SCRIPT_CONVERTER {
        return;
    }
    let index = ctx.data.converters.len() as u32;
    let mut object = converter_object(type_key, node.attrs.get("name").map(String::as_str));
    write_converter_attrs(&mut object, node, ctx);
    let object_index = file.objects.len();
    file.objects.push(object);
    if let Some(name) = node.attrs.get("name") {
        ctx.data.converters.insert(name.clone(), index);
    }
    if node.name == "DataConverterNumberToList" {
        if let Some(name) = node.attrs.get("viewModel") {
            ctx.data.pending_view_models.push(PendingName {
                object: object_index,
                key: 816,
                name: name.clone(),
                node: node.clone(),
            });
        }
    }
    if let Some(name) = node.attrs.get("interpolator") {
        ctx.data.pending_interpolators.push(PendingName {
            object: object_index,
            key: if node.name == "DataConverterRangeMapper" { 714 } else { 758 },
            name: name.clone(),
            node: node.clone(),
        });
    }
    for child in &node.children {
        compile_converter_child(child, file, ctx);
    }
}

fn compile_converter_child(node: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
    match node.name.as_str() {
        "DataConverterOperationValue" => {
            let mut object = RivObject::new(500);
            set_float(&mut object, 681, parse_f32(node, "operationValue", 0.0, ctx.diagnostics));
            file.objects.push(object);
        }
        "DataConverterGroupItem" => {
            let object_index = file.objects.len();
            file.objects.push(RivObject::new(498));
            if let Some(name) = node.attrs.get("converter") {
                ctx.data.pending_converters.push(PendingName {
                    object: object_index,
                    key: 679,
                    name: name.clone(),
                    node: node.clone(),
                });
            }
        }
        "StringTemplateArgumentString" | "StringTemplateArgument" => {
            let mut object = RivObject::new(if node.name == "StringTemplateArgument" { 156 } else { 157 });
            if let Some(name) = node.attrs.get("name") {
                set_bytes(&mut object, 481, name.clone().into_bytes());
            }
            if let Some(value) = node.attrs.get("propertyValue") {
                set_bytes(&mut object, 482, value.clone().into_bytes());
            }
            file.objects.push(object);
            compile_bind_children(node, &node.name, file, ctx);
        }
        "StringTemplateArgumentNumber" => {
            let mut object = RivObject::new(176);
            if let Some(name) = node.attrs.get("name") {
                set_bytes(&mut object, 481, name.clone().into_bytes());
            }
            set_float(&mut object, 483, parse_f32(node, "propertyValue", 0.0, ctx.diagnostics));
            file.objects.push(object);
            compile_bind_children(node, &node.name, file, ctx);
        }
        "FormulaTokenInput" => file.objects.push(RivObject::new(545)),
        "FormulaTokenArgumentSeparator" => file.objects.push(RivObject::new(538)),
        "FormulaTokenParenthesis" => file.objects.push(RivObject::new(539)),
        "FormulaTokenParenthesisOpen" => file.objects.push(RivObject::new(544)),
        "FormulaTokenParenthesisClose" => file.objects.push(RivObject::new(540)),
        "FormulaTokenOperation" => {
            let mut object = RivObject::new(541);
            set_uint(&mut object, 775, operation_type(node.attrs.get("operationType").map(String::as_str)));
            file.objects.push(object);
        }
        "FormulaTokenFunction" => {
            let mut object = RivObject::new(542);
            set_uint(
                &mut object,
                776,
                node.attrs
                    .get("functionType")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0),
            );
            file.objects.push(object);
        }
        "FormulaTokenValue" => {
            let mut object = RivObject::new(543);
            set_float(&mut object, 777, parse_f32(node, "operationValue", 1.0, ctx.diagnostics));
            file.objects.push(object);
        }
        "FormulaToken" => file.objects.push(RivObject::new(537)),
        _ => {}
    }
}

fn write_converter_attrs(object: &mut RivObject, node: &RmlNode, ctx: &mut Ctx) {
    match node.name.as_str() {
        "DataConverterStringPad" => {
            if node.attrs.contains_key("length") {
                set_uint(object, 743, parse_f32(node, "length", 1.0, ctx.diagnostics) as u64);
            }
            if let Some(text) = node.attrs.get("text") {
                set_bytes(object, 744, text.clone().into_bytes());
            }
            if let Some(pad) = node.attrs.get("padType") {
                set_uint(object, 745, if pad == "end" { 1 } else { pad.parse().unwrap_or(0) });
            }
        }
        "DataConverterStringTrim" => {
            if let Some(trim) = node.attrs.get("trimType") {
                let value = match trim.as_str() {
                    "start" => 0,
                    "end" => 1,
                    "all" => 2,
                    other => other.parse().unwrap_or(1),
                };
                set_uint(object, 746, value);
            }
        }
        "DataConverterToString" => {
            if node.attrs.contains_key("decimals") {
                set_uint(object, 765, parse_f32(node, "decimals", 0.0, ctx.diagnostics) as u64);
            }
            if let Some(format) = node.attrs.get("colorFormat") {
                set_bytes(object, 766, format.clone().into_bytes());
            }
        }
        "DataConverterRounder" => {
            if node.attrs.contains_key("decimals") {
                set_uint(object, 669, parse_f32(node, "decimals", 0.0, ctx.diagnostics) as u64);
            }
        }
        "DataConverterOperation" => {
            set_uint(
                object,
                682,
                operation_type(node.attrs.get("operationType").map(String::as_str)),
            );
        }
        "DataConverterRangeMapper" => {
            for (attr, key) in [
                ("minInput", 716),
                ("maxInput", 717),
                ("minOutput", 718),
                ("maxOutput", 719),
            ] {
                if node.attrs.contains_key(attr) {
                    set_float(object, key, parse_f32(node, attr, 0.0, ctx.diagnostics));
                }
            }
            let mut flags = 0u64;
            if truthy(node, "clamp") {
                flags |= 1;
            }
            if truthy(node, "reverse") {
                flags |= 2;
            }
            if truthy(node, "modulo") {
                flags |= 4;
            }
            if flags != 0 {
                set_uint(object, 715, flags);
            }
        }
        "DataConverterInterpolator" => {
            if node.attrs.contains_key("duration") {
                set_float(object, 756, parse_f32(node, "duration", 1.0, ctx.diagnostics));
            }
        }
        "DataConverterFormula" => {
            if let Some(mode) = node.attrs.get("randomMode") {
                let value = match mode.as_str() {
                    "once" => 0,
                    "sourceChange" => 1,
                    "always" => 2,
                    other => other.parse().unwrap_or(0),
                };
                set_uint(object, 887, value);
            }
        }
        _ => {}
    }
}

fn compile_bind(node: &RmlNode, target: &str, file: &mut RivFile, ctx: &mut Ctx) {
    let property = node.attrs.get("property").map(String::as_str).unwrap_or("");
    let Some(property_key) = bind_property_key(target, property) else {
        ctx.diagnostics.push(Diagnostic::error(
            "rml.bind",
            node.file.clone(),
            node.line,
            node.column,
            format!("unknown bind property {property} on {target}"),
        ));
        return;
    };
    let path = resolve_path(node.attrs.get("path").map(String::as_str).unwrap_or(""), ctx);
    if path.is_empty() {
        ctx.diagnostics.push(Diagnostic::error(
            "rml.bind",
            node.file.clone(),
            node.line,
            node.column,
            "bind path did not resolve",
        ));
        return;
    }
    let mut flags = 0u32;
    match node.attrs.get("direction").map(String::as_str) {
        Some("toSource") => flags |= FLAG_TO_SOURCE,
        Some("twoWay") => flags |= FLAG_TWO_WAY,
        _ => {}
    }
    if truthy(node, "once") {
        flags |= FLAG_ONCE;
    }
    if node.attrs.get("prefer").map(String::as_str) == Some("source") {
        flags |= FLAG_SOURCE_TO_TARGET_FIRST;
    }
    if truthy(node, "relative") {
        flags |= FLAG_NAME_BASED;
    }
    let converter = node.attrs.get("converter").and_then(|name| {
        let found = ctx.data.converters.get(name).copied();
        if found.is_none() {
            ctx.diagnostics.push(Diagnostic::error(
                "rml.ref",
                node.file.clone(),
                node.line,
                node.column,
                format!("no converter named {name}"),
            ));
        }
        found.map(u64::from)
    });
    file.objects
        .push(data_bind_context(u32::from(property_key), flags, &path, converter));
}

fn resolve_path(path: &str, ctx: &Ctx) -> Vec<u32> {
    if path.is_empty() {
        return Vec::new();
    }
    let segments: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    if segments.is_empty() {
        return Vec::new();
    }
    let mut ids = Vec::new();
    let mut vm_name = if !ctx.data.bind_view_model.is_empty() {
        ctx.data.bind_view_model.clone()
    } else {
        ctx.data.artboard_view_model.clone()
    };
    let mut start = 0usize;
    if let Some(id) = ctx.data.view_models.get(segments[0]).copied() {
        vm_name = segments[0].to_string();
        ids.push(id);
        start = 1;
    } else if let Some(id) = ctx.data.view_models.get(&vm_name).copied() {
        ids.push(id);
    } else if ctx.data.view_models.len() == 1 {
        let (name, id) = ctx.data.view_models.iter().next().unwrap();
        vm_name = name.clone();
        ids.push(*id);
    } else {
        return Vec::new();
    }
    for (offset, segment) in segments[start..].iter().enumerate() {
        let Some(props) = ctx.data.properties.get(&vm_name) else {
            return Vec::new();
        };
        let Some(index) = props.iter().position(|prop| prop.name == *segment) else {
            return Vec::new();
        };
        ids.push(index as u32);
        if offset + 1 < segments.len() - start {
            if let Some(nested) = props[index].nested.clone() {
                vm_name = nested;
            }
        }
    }
    ids
}

fn resolve_data_pending(file: &mut RivFile, ctx: &mut Ctx) {
    let converters = std::mem::take(&mut ctx.data.pending_converters);
    for item in converters {
        if let Some(id) = ctx.data.converters.get(&item.name).copied() {
            set_uint(&mut file.objects[item.object], item.key, u64::from(id));
        } else {
            ctx.diagnostics.push(Diagnostic::error(
                "rml.ref",
                item.node.file,
                item.node.line,
                item.node.column,
                format!("no converter named {}", item.name),
            ));
        }
    }
    let view_models = std::mem::take(&mut ctx.data.pending_view_models);
    for item in view_models {
        if let Some(id) = ctx.data.view_models.get(&item.name).copied() {
            set_uint(&mut file.objects[item.object], item.key, u64::from(id));
        } else {
            ctx.diagnostics.push(Diagnostic::error(
                "rml.ref",
                item.node.file,
                item.node.line,
                item.node.column,
                format!("no view model named {}", item.name),
            ));
        }
    }
    let interpolators = std::mem::take(&mut ctx.data.pending_interpolators);
    for item in interpolators {
        if let Some(id) = ctx.data.interpolators.get(&item.name).copied() {
            set_uint(&mut file.objects[item.object], item.key, u64::from(id));
        } else {
            ctx.diagnostics.push(Diagnostic::error(
                "rml.ref",
                item.node.file,
                item.node.line,
                item.node.column,
                format!("no interpolator named {}", item.name),
            ));
        }
    }
    let enums = std::mem::take(&mut ctx.data.pending_enums);
    for item in enums {
        if let Some(id) = ctx.data.enums.get(&item.name).copied() {
            set_uint(&mut file.objects[item.object], item.key, u64::from(id));
        } else {
            ctx.diagnostics.push(Diagnostic::error(
                "rml.ref",
                item.node.file,
                item.node.line,
                item.node.column,
                format!("no enum named {}", item.name),
            ));
        }
    }
}

pub fn resolve_list_item_instances(file: &mut RivFile, ctx: &mut Ctx) {
    let items = std::mem::take(&mut ctx.data.pending_list_instances);
    for item in items {
        let index = ctx
            .data
            .instances
            .get(&item.view_model)
            .and_then(|instances| instances.iter().position(|name| name == &item.instance));
        if let Some(index) = index {
            set_uint(&mut file.objects[item.object], 550, index as u64);
        } else {
            ctx.diagnostics.push(Diagnostic::error(
                "rml.ref",
                item.node.file,
                item.node.line,
                item.node.column,
                format!(
                    "no view model instance named {} on {}",
                    item.instance,
                    if item.view_model.is_empty() {
                        "the list item view model"
                    } else {
                        &item.view_model
                    }
                ),
            ));
        }
    }
}

fn emit_component(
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
    if let Some(name) = node.attrs.get("name") {
        set_bytes(&mut object, PROP_COMPONENT_NAME, name.clone().into_bytes());
        ctx.names.insert(name.clone(), index);
        ctx.object_ids.insert(name.clone(), index);
    }
    object.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    file.objects.push(object);
    index
}

fn emit_custom(
    node: &RmlNode,
    type_key: u16,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
    write: impl FnOnce(&mut RivObject, &RmlNode, &mut Ctx),
) {
    let index = *next_index;
    *next_index += 1;
    let mut object = RivObject::new(type_key);
    if let Some(name) = node.attrs.get("name") {
        set_bytes(&mut object, PROP_COMPONENT_NAME, name.clone().into_bytes());
        ctx.names.insert(name.clone(), index);
        ctx.object_ids.insert(name.clone(), index);
    }
    object.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    write(&mut object, node, ctx);
    file.objects.push(object);
    compile_bind_children(node, &node.name, file, ctx);
}

fn property_index(ctx: &Ctx, view_model: &str, name: &str) -> Option<usize> {
    ctx.data
        .properties
        .get(view_model)
        .and_then(|props| props.iter().position(|prop| prop.name == name))
        .or_else(|| {
            ctx.data.properties.values().find_map(|props| {
                props.iter().position(|prop| prop.name == name)
            })
        })
}

fn enum_value_index(ctx: &Ctx, value: &str) -> u64 {
    ctx.data
        .enum_values
        .values()
        .find_map(|values| values.iter().position(|item| item == value))
        .unwrap_or(0) as u64
}

fn bind_property_key(target: &str, property: &str) -> Option<u16> {
    if let Ok(key) = property.parse::<u16>() {
        return Some(key);
    }
    Some(match (target, property) {
        ("Rectangle" | "Ellipse" | "Triangle" | "Polygon" | "Star", "width") => 20,
        ("Rectangle" | "Ellipse" | "Triangle" | "Polygon" | "Star", "height") => 21,
        ("Rectangle" | "Ellipse" | "Triangle" | "Polygon" | "Star", "originX") => 123,
        ("Rectangle" | "Ellipse" | "Triangle" | "Polygon" | "Star", "originY") => 124,
        ("SolidColor", "colorValue" | "color") => 37,
        ("GradientStop", "colorValue" | "color") => 38,
        ("GradientStop", "position") => 39,
        (_, "x") => 13,
        (_, "y") => 14,
        (_, "rotation") => 15,
        (_, "scaleX") => 16,
        (_, "scaleY") => 17,
        (_, "opacity") => 18,
        ("Artboard" | "LayoutComponent", "width") => 7,
        ("Artboard" | "LayoutComponent", "height") => 8,
        ("TextValueRun", "text") => 268,
        ("Text", "width") => 285,
        ("Text", "height") => 286,
        ("Image", "asset") => 206,
        ("TextStylePaint", "font") => 279,
        ("NestedArtboard", "artboard") => 197,
        ("CustomPropertyNumber", "propertyValue") => 243,
        ("CustomPropertyBoolean", "propertyValue") => 245,
        ("CustomPropertyString", "propertyValue") => 246,
        ("CustomPropertyColor", "propertyValue") => 836,
        ("CustomPropertyEnum", "propertyValue") => 872,
        ("ViewModelInstanceNumber", "propertyValue") => 575,
        ("ViewModelInstanceString", "propertyValue") => 561,
        ("ViewModelInstanceBoolean", "propertyValue") => 593,
        ("ViewModelInstanceColor", "propertyValue") => 555,
        ("ViewModelInstanceEnum", "propertyValue") => 560,
        ("ViewModelInstanceViewModel", "propertyValue") => 577,
        ("ViewModelInstanceArtboard", "propertyValue") => 846,
        ("ViewModelInstanceAssetImage" | "ViewModelInstanceAssetFont" | "ViewModelInstanceAssetBlob", "propertyValue") => 824,
        ("ViewModelInstanceSymbolListIndex", "propertyValue") => 814,
        ("StringTemplateArgumentString", "propertyValue") => 482,
        ("StringTemplateArgumentNumber", "propertyValue") => 483,
        ("CustomPropertyTrigger", "propertyValue") => 870,
        ("BindablePropertyNumber", "propertyValue") => 636,
        ("BindablePropertyString", "propertyValue") => 635,
        ("BindablePropertyBoolean", "propertyValue") => 634,
        ("BindablePropertyColor", "propertyValue") => 638,
        ("BindablePropertyEnum", "propertyValue") => 637,
        ("BindablePropertyTrigger" | "BindablePropertyInteger", "propertyValue") => 686,
        ("BindablePropertyAsset", "propertyValue") => 823,
        ("BindablePropertyId", "propertyValue") => 823,
        ("BindablePropertyArtboard", "propertyValue") => 846,
        ("BindablePropertyViewModel", "propertyValue") => 577,
        _ => return None,
    })
}

fn converter_type(name: &str) -> u16 {
    match name {
        "DataConverterStringPad" => 530,
        "DataConverterStringTrim" => 532,
        "DataConverterToString" => 490,
        "DataConverterStringRemoveZeros" => 531,
        "DataConverterStringTemplate" => 177,
        "DataConverterRounder" => 489,
        "DataConverterOperation" => 516,
        "DataConverterRangeMapper" => 519,
        "DataConverterInterpolator" => 534,
        "DataConverterFormula" => 536,
        "DataConverterToNumber" => 617,
        "DataConverterBooleanNegate" => 535,
        "DataConverterNumberToList" => 568,
        "DataConverterListToLength" => 591,
        "DataConverterTrigger" => 504,
        "DataConverterGroup" => 499,
        _ => 0,
    }
}

fn component_props(value: &str) -> u64 {
    match value {
        "input" => 1,
        "output" => 2,
        "both" => 3,
        "none" => 0,
        other => other.parse().unwrap_or(0),
    }
}

fn operation_type(value: Option<&str>) -> u64 {
    match value {
        None | Some("add") => 0,
        Some("subtract") => 1,
        Some("multiply") => 2,
        Some("divide") => 3,
        Some("modulo") => 4,
        Some("squareRoot") => 5,
        Some("power") => 6,
        Some(other) => other.parse().unwrap_or(0),
    }
}

fn parse_op(value: &str) -> u64 {
    match value {
        "equal" => 0,
        "notEqual" => 1,
        "lessThan" => 2,
        "lessThanOrEqual" => 3,
        "greaterThan" => 4,
        "greaterThanOrEqual" => 5,
        other => other.parse().unwrap_or(0),
    }
}

fn truthy(node: &RmlNode, key: &str) -> bool {
    matches!(
        node.attrs.get(key).map(String::as_str),
        Some("true") | Some("1") | Some("yes")
    )
}

fn parse_color(raw: &str) -> Option<u32> {
    let hex = raw.trim().trim_start_matches('#');
    match hex.len() {
        6 => u32::from_str_radix(&format!("FF{hex}"), 16).ok(),
        8 => u32::from_str_radix(hex, 16).ok(),
        _ => None,
    }
}
