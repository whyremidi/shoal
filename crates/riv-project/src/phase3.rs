use crate::compile::{
    compile_child as compile_any_child, parse_f32, property_key, remember, set_name, set_uint, Ctx,
    Pending,
};
use crate::diagnostic::Diagnostic;
use crate::rml::RmlNode;
use riv_format::{FieldKind, PropertyValue, RivFile, RivObject, PROP_PARENT_ID};

const TYPE_KEYED_OBJECT: u16 = 25;
const TYPE_KEYED_PROPERTY: u16 = 26;
const TYPE_KEYFRAME_DOUBLE: u16 = 30;
const TYPE_LINEAR_ANIMATION: u16 = 31;
const TYPE_CUBIC_VALUE: u16 = 138;
const TYPE_CUBIC: u16 = 139;
const TYPE_ELASTIC: u16 = 174;
const TYPE_STATE_MACHINE: u16 = 53;
const TYPE_SM_NUMBER: u16 = 56;
const TYPE_SM_LAYER: u16 = 57;
const TYPE_SM_TRIGGER: u16 = 58;
const TYPE_SM_BOOL: u16 = 59;
const TYPE_ANIMATION_STATE: u16 = 61;
const TYPE_ANY_STATE: u16 = 62;
const TYPE_ENTRY_STATE: u16 = 63;
const TYPE_EXIT_STATE: u16 = 64;
const TYPE_TRANSITION: u16 = 65;
const TYPE_TRIGGER_CONDITION: u16 = 68;
const TYPE_NUMBER_CONDITION: u16 = 70;
const TYPE_BOOL_CONDITION: u16 = 71;
const TYPE_BLEND_DIRECT: u16 = 73;
const TYPE_BLEND_1D_ANIM: u16 = 75;
const TYPE_BLEND_1D: u16 = 76;
const TYPE_BLEND_DIRECT_ANIM: u16 = 77;
const TYPE_BONE: u16 = 40;
const TYPE_ROOT_BONE: u16 = 41;
const TYPE_SKIN: u16 = 43;
const TYPE_TENDON: u16 = 44;
const TYPE_WEIGHT: u16 = 45;
const TYPE_IK: u16 = 81;
const TYPE_DISTANCE: u16 = 82;
const TYPE_TRANSFORM: u16 = 83;
const TYPE_TRANSLATION: u16 = 87;
const TYPE_SCALE: u16 = 88;
const TYPE_ROTATION: u16 = 89;
const TYPE_FOLLOW: u16 = 165;
const TYPE_JOYSTICK: u16 = 148;
const TYPE_MESH: u16 = 109;
const TYPE_MESH_VERTEX: u16 = 108;
const TYPE_NESTED_LINEAR: u16 = 97;
const TYPE_NESTED_MACHINE: u16 = 95;
const TYPE_LISTENER: u16 = 654;
const TYPE_LISTENER_INPUT: u16 = 658;
const TYPE_LISTENER_KEYBOARD: u16 = 665;
const TYPE_KEYBOARD_INPUT: u16 = 664;
const TYPE_LISTENER_GAMEPAD: u16 = 973;
const TYPE_GAMEPAD_INPUT: u16 = 974;
const TYPE_LISTENER_EVENT: u16 = 659;
const TYPE_BOOL_CHANGE: u16 = 117;
const TYPE_NUMBER_CHANGE: u16 = 118;
const TYPE_TRIGGER_CHANGE: u16 = 115;
const TYPE_ALIGN: u16 = 126;
const TYPE_FIRE_EVENT: u16 = 168;
const TYPE_FOCUS: u16 = 653;

pub fn compile_animation(node: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
    let mut animation = RivObject::new(TYPE_LINEAR_ANIMATION);
    let name = node.attrs.get("name").cloned().unwrap_or_default();
    if !name.is_empty() {
        animation.set(55, FieldKind::Bytes, PropertyValue::Bytes(name.clone().into_bytes()));
    }
    ctx.animations.push(name);
    animation.set(56, FieldKind::Uint, PropertyValue::Uint(parse_f32(node, "fps", 60.0, ctx.diagnostics) as u64));
    animation.set(57, FieldKind::Uint, PropertyValue::Uint(parse_f32(node, "duration", 60.0, ctx.diagnostics) as u64));
    animation.set(58, FieldKind::Float, PropertyValue::Float(parse_f32(node, "speed", 1.0, ctx.diagnostics)));
    let loop_value = match node.attrs.get("loop").map(String::as_str) {
        Some("oneshot") | Some("oneShot") => 0,
        Some("pingpong") | Some("pingPong") => 2,
        _ => 1,
    };
    animation.set(59, FieldKind::Uint, PropertyValue::Uint(loop_value));
    if node.attrs.contains_key("workStart") {
        animation.set(60, FieldKind::Uint, PropertyValue::Uint(parse_f32(node, "workStart", 0.0, ctx.diagnostics) as u64));
    }
    if node.attrs.contains_key("workEnd") {
        animation.set(61, FieldKind::Uint, PropertyValue::Uint(parse_f32(node, "workEnd", 0.0, ctx.diagnostics) as u64));
    }
    if node.attrs.get("enableWorkArea").map(String::as_str) == Some("true") {
        animation.set(62, FieldKind::Bool, PropertyValue::Bool(true));
    }
    file.objects.push(animation);
    for keyed in &node.children {
        if keyed.name != "KeyedObject" {
            continue;
        }
        let object = RivObject::new(TYPE_KEYED_OBJECT);
        let object_index = file.objects.len();
        file.objects.push(object);
        if let Some(name) = keyed.attrs.get("object") {
            ctx.pending.push(Pending::Id {
                object: object_index,
                key: 51,
                name: name.clone(),
                node: keyed.clone(),
            });
        }
        for property in &keyed.children {
            if property.name != "KeyedProperty" {
                continue;
            }
            let mut keyed_property = RivObject::new(TYPE_KEYED_PROPERTY);
            let property_name = property.attrs.get("property").map(String::as_str).unwrap_or("x");
            let Some(key) = property_key(property_name) else {
                ctx.diagnostics.push(Diagnostic::error(
                    "rml.property",
                    property.file.clone(),
                    property.line,
                    property.column,
                    format!("unknown property {property_name}"),
                ));
                continue;
            };
            keyed_property.set(53, FieldKind::Uint, PropertyValue::Uint(key as u64));
            file.objects.push(keyed_property);
            for frame in &property.children {
                if frame.name == "KeyFrameCallback" {
                    crate::audio::write_keyframe_callback(frame, file, ctx);
                    continue;
                }
                if frame.name == "KeyFrameId" {
                    let mut keyframe = RivObject::new(50);
                    keyframe.set(67, FieldKind::Uint, PropertyValue::Uint(parse_f32(frame, "frame", 0.0, ctx.diagnostics) as u64));
                    keyframe.set(68, FieldKind::Uint, PropertyValue::Uint(0));
                    keyframe.set(69, FieldKind::Uint, PropertyValue::Uint(u32::MAX as u64));
                    let object_index = file.objects.len();
                    file.objects.push(keyframe);
                    if let Some(name) = frame.attrs.get("value") {
                        ctx.pending.push(Pending::Id {
                            object: object_index,
                            key: 122,
                            name: name.clone(),
                            node: frame.clone(),
                        });
                    }
                    continue;
                }
                if frame.name == "KeyFrameUint" {
                    let mut keyframe = RivObject::new(450);
                    keyframe.set(67, FieldKind::Uint, PropertyValue::Uint(parse_f32(frame, "frame", 0.0, ctx.diagnostics) as u64));
                    let interpolation = frame.attrs.get("interpolation").map(String::as_str).unwrap_or("linear");
                    let hold = interpolation == "hold";
                    keyframe.set(68, FieldKind::Uint, PropertyValue::Uint(if hold { 0 } else { 1 }));
                    keyframe.set(69, FieldKind::Uint, PropertyValue::Uint(u32::MAX as u64));
                    keyframe.set(631, FieldKind::Uint, PropertyValue::Uint(parse_f32(frame, "value", 0.0, ctx.diagnostics) as u64));
                    file.objects.push(keyframe);
                    continue;
                }
                if frame.name != "KeyFrameDouble" {
                    continue;
                }
                let mut keyframe = RivObject::new(TYPE_KEYFRAME_DOUBLE);
                keyframe.set(67, FieldKind::Uint, PropertyValue::Uint(parse_f32(frame, "frame", 0.0, ctx.diagnostics) as u64));
                let interpolation = frame.attrs.get("interpolation").map(String::as_str).unwrap_or("linear");
                let hold = interpolation == "hold";
                keyframe.set(68, FieldKind::Uint, PropertyValue::Uint(if hold { 0 } else { 1 }));
                keyframe.set(69, FieldKind::Uint, PropertyValue::Uint(u32::MAX as u64));
                keyframe.set(70, FieldKind::Float, PropertyValue::Float(parse_f32(frame, "value", 0.0, ctx.diagnostics)));
                let object_index = file.objects.len();
                file.objects.push(keyframe);
                if !hold {
                    if let Some(interpolator) = frame.attrs.get("interpolator") {
                        ctx.pending.push(Pending::Id {
                            object: object_index,
                            key: 69,
                            name: interpolator.clone(),
                            node: frame.clone(),
                        });
                    }
                }
            }
        }
    }
}

pub fn compile_state_machine(node: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
    let mut machine = RivObject::new(TYPE_STATE_MACHINE);
    let name = node.attrs.get("name").cloned().unwrap_or_else(|| format!("Machine{}", ctx.machines.len()));
    machine.set(55, FieldKind::Bytes, PropertyValue::Bytes(name.clone().into_bytes()));
    ctx.machines.push(name.clone());
    file.objects.push(machine);

    let mut inputs = Vec::new();
    for child in &node.children {
        let type_key = match child.name.as_str() {
            "StateMachineNumber" => TYPE_SM_NUMBER,
            "StateMachineBool" => TYPE_SM_BOOL,
            "StateMachineTrigger" => TYPE_SM_TRIGGER,
            _ => continue,
        };
        let mut input = RivObject::new(type_key);
        let input_name = child.attrs.get("name").cloned().unwrap_or_default();
        if !input_name.is_empty() {
            input.set(138, FieldKind::Bytes, PropertyValue::Bytes(input_name.clone().into_bytes()));
        }
        if child.name == "StateMachineNumber" {
            input.set(140, FieldKind::Float, PropertyValue::Float(parse_f32(child, "value", 0.0, ctx.diagnostics)));
        }
        if child.name == "StateMachineBool" {
            let value = child.attrs.get("value").map(String::as_str) == Some("true");
            input.set(141, FieldKind::Bool, PropertyValue::Bool(value));
        }
        inputs.push(input_name);
        file.objects.push(input);
    }
    ctx.inputs.insert(name.clone(), inputs.clone());

    for child in &node.children {
        if child.name == "StateMachineLayer" {
            compile_layer(child, &name, &inputs, file, ctx);
        }
    }
    for child in &node.children {
        if child.name == "StateMachineListener" {
            compile_listener(child, &inputs, file, ctx);
        }
    }
}

fn compile_layer(node: &RmlNode, machine: &str, inputs: &[String], file: &mut RivFile, ctx: &mut Ctx) {
    let mut layer = RivObject::new(TYPE_SM_LAYER);
    let layer_name = node.attrs.get("name").cloned().unwrap_or_else(|| "Layer".into());
    layer.set(138, FieldKind::Bytes, PropertyValue::Bytes(layer_name.clone().into_bytes()));
    file.objects.push(layer);

    let states: Vec<&RmlNode> = node
        .children
        .iter()
        .filter(|child| {
            matches!(
                child.name.as_str(),
                "EntryState" | "AnyState" | "ExitState" | "AnimationState" | "BlendState1DInput" | "BlendStateDirect"
            )
        })
        .collect();
    let has_entry = states.iter().any(|state| state.name == "EntryState");
    let mut state_names = Vec::new();
    if !has_entry {
        state_names.push("Entry".to_string());
    }
    if !states.iter().any(|state| state.name == "AnyState") {
        state_names.push("Any".to_string());
    }
    if !states.iter().any(|state| state.name == "ExitState") {
        state_names.push("Exit".to_string());
    }
    for state in &states {
        state_names.push(state.attrs.get("name").cloned().unwrap_or_else(|| state.name.clone()));
    }
    ctx.states.insert(format!("{machine}/{layer_name}"), state_names.clone());

    if !has_entry {
        file.objects.push(RivObject::new(TYPE_ENTRY_STATE));
        if let Some(target) = states.iter().find(|state| state.name == "AnimationState" || state.name.starts_with("Blend")).and_then(|state| state.attrs.get("name").cloned()) {
            write_transition_to(file, &state_names, &target);
        }
    }
    if !states.iter().any(|state| state.name == "AnyState") {
        file.objects.push(RivObject::new(TYPE_ANY_STATE));
    }
    if !states.iter().any(|state| state.name == "ExitState") {
        file.objects.push(RivObject::new(TYPE_EXIT_STATE));
    }
    for state in states {
        compile_state(state, &state_names, inputs, machine, file, ctx);
    }
}

fn compile_state(
    node: &RmlNode,
    states: &[String],
    inputs: &[String],
    machine: &str,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let type_key = match node.name.as_str() {
        "EntryState" => TYPE_ENTRY_STATE,
        "AnyState" => TYPE_ANY_STATE,
        "ExitState" => TYPE_EXIT_STATE,
        "BlendState1DInput" => TYPE_BLEND_1D,
        "BlendStateDirect" => TYPE_BLEND_DIRECT,
        _ => TYPE_ANIMATION_STATE,
    };
    let mut state = RivObject::new(type_key);
    if let Some(name) = node.attrs.get("name") {
        state.set(138, FieldKind::Bytes, PropertyValue::Bytes(name.clone().into_bytes()));
    }
    let object_index = file.objects.len();
    file.objects.push(state);
    if node.name == "AnimationState" {
        if let Some(animation) = node.attrs.get("animation") {
            ctx.pending.push(Pending::Animation {
                object: object_index,
                key: 149,
                name: animation.clone(),
                artboard: ctx.artboard.clone(),
                node: node.clone(),
            });
        }
    }
    if node.name == "BlendState1DInput" {
        if let Some(input) = node.attrs.get("input") {
            if let Some(index) = inputs.iter().position(|name| name == input) {
                set_uint(file, object_index, 167, index as u64);
            } else {
                ctx.diagnostics.push(Diagnostic::error("rml.ref", node.file.clone(), node.line, node.column, format!("no input named {input}")));
            }
        }
    }
    for child in &node.children {
        match child.name.as_str() {
            "StateTransition" => compile_transition(child, states, inputs, file, ctx),
            "BlendAnimation1D" | "BlendAnimationDirect" => compile_blend_animation(child, inputs, machine, file, ctx),
            _ => {}
        }
    }
}

fn compile_transition(node: &RmlNode, states: &[String], inputs: &[String], file: &mut RivFile, ctx: &mut Ctx) {
    let mut transition = RivObject::new(TYPE_TRANSITION);
    let mut flags = 0u64;
    if node.attrs.contains_key("duration") {
        transition.set(158, FieldKind::Uint, PropertyValue::Uint(parse_f32(node, "duration", 0.0, ctx.diagnostics) as u64));
    }
    if node.attrs.get("durationIsPercentage").map(String::as_str) == Some("true") {
        flags |= 1 << 1;
    }
    if node.attrs.contains_key("exitTime") {
        flags |= 1 << 2;
        transition.set(160, FieldKind::Uint, PropertyValue::Uint(parse_f32(node, "exitTime", 0.0, ctx.diagnostics) as u64));
    }
    if node.attrs.get("exitTimeIsPercentage").map(String::as_str) == Some("true") {
        flags |= 1 << 3;
    }
    if flags != 0 {
        transition.set(152, FieldKind::Uint, PropertyValue::Uint(flags));
    }
    transition.set(151, FieldKind::Uint, PropertyValue::Uint(0));
    transition.set(349, FieldKind::Uint, PropertyValue::Uint(1));
    transition.set(350, FieldKind::Uint, PropertyValue::Uint(u32::MAX as u64));
    let object_index = file.objects.len();
    file.objects.push(transition);
    if let Some(target) = node.attrs.get("to") {
        if let Some(index) = states.iter().position(|name| name == target) {
            set_uint(file, object_index, 151, index as u64);
        } else {
            ctx.diagnostics.push(Diagnostic::error("rml.ref", node.file.clone(), node.line, node.column, format!("no state named {target}")));
        }
    }
    if let Some(interpolator) = node.attrs.get("interpolator") {
        ctx.pending.push(Pending::Id {
            object: object_index,
            key: 350,
            name: interpolator.clone(),
            node: node.clone(),
        });
    }
    for child in &node.children {
        compile_condition(child, inputs, file, ctx);
    }
}

fn write_transition_to(file: &mut RivFile, states: &[String], target: &str) {
    let mut transition = RivObject::new(TYPE_TRANSITION);
    let index = states.iter().position(|name| name == target).unwrap_or(0) as u64;
    transition.set(151, FieldKind::Uint, PropertyValue::Uint(index));
    transition.set(349, FieldKind::Uint, PropertyValue::Uint(1));
    transition.set(350, FieldKind::Uint, PropertyValue::Uint(u32::MAX as u64));
    file.objects.push(transition);
}

fn compile_condition(node: &RmlNode, inputs: &[String], file: &mut RivFile, ctx: &mut Ctx) {
    if node.name == "TransitionViewModelCondition" {
        crate::data::compile_transition_extras(node, file, ctx);
        return;
    }
    if node.name == "TransitionFocusCondition" {
        let mut condition = RivObject::new(1038);
        if let Some(op) = node.attrs.get("opValue").or_else(|| node.attrs.get("op")) {
            let value = match op.as_str() {
                "equal" => 0,
                "notEqual" => 1,
                "lessThanOrEqual" => 2,
                "greaterThanOrEqual" => 3,
                "lessThan" => 4,
                "greaterThan" => 5,
                other => other.parse().unwrap_or(0),
            };
            condition.set(650, FieldKind::Uint, PropertyValue::Uint(value));
        }
        file.objects.push(condition);
        for child in &node.children {
            if child.name != "TransitionPropertyComponentComparator" {
                continue;
            }
            let comparator = RivObject::new(667);
            let object_index = file.objects.len();
            file.objects.push(comparator);
            if let Some(name) = child.attrs.get("object").or_else(|| child.attrs.get("objectId")) {
                ctx.pending.push(Pending::Id {
                    object: object_index,
                    key: 977,
                    name: name.clone(),
                    node: child.clone(),
                });
            }
        }
        return;
    }
    let type_key = match node.name.as_str() {
        "TransitionBoolCondition" => TYPE_BOOL_CONDITION,
        "TransitionNumberCondition" => TYPE_NUMBER_CONDITION,
        "TransitionTriggerCondition" => TYPE_TRIGGER_CONDITION,
        _ => return,
    };
    let mut condition = RivObject::new(type_key);
    if let Some(input) = node.attrs.get("input") {
        if let Some(index) = inputs.iter().position(|name| name == input) {
            condition.set(155, FieldKind::Uint, PropertyValue::Uint(index as u64));
        } else {
            ctx.diagnostics.push(Diagnostic::error("rml.ref", node.file.clone(), node.line, node.column, format!("no input named {input}")));
        }
    }
    if node.name == "TransitionBoolCondition" {
        let op = if node.attrs.get("value").map(String::as_str) == Some("false") { 1 } else { 0 };
        condition.set(156, FieldKind::Uint, PropertyValue::Uint(op));
    }
    if node.name == "TransitionNumberCondition" {
        let op = match node.attrs.get("op").map(String::as_str) {
            Some("notEqual") => 1,
            Some("lessThanOrEqual") => 2,
            Some("greaterThanOrEqual") => 3,
            Some("lessThan") => 4,
            Some("greaterThan") => 5,
            _ => 0,
        };
        condition.set(156, FieldKind::Uint, PropertyValue::Uint(op));
        condition.set(157, FieldKind::Float, PropertyValue::Float(parse_f32(node, "value", 0.0, ctx.diagnostics)));
    }
    file.objects.push(condition);
}

fn compile_blend_animation(node: &RmlNode, inputs: &[String], machine: &str, file: &mut RivFile, ctx: &mut Ctx) {
    let type_key = if node.name == "BlendAnimationDirect" { TYPE_BLEND_DIRECT_ANIM } else { TYPE_BLEND_1D_ANIM };
    let mut blend = RivObject::new(type_key);
    if node.name == "BlendAnimation1D" {
        blend.set(166, FieldKind::Float, PropertyValue::Float(parse_f32(node, "value", 0.0, ctx.diagnostics)));
    }
    if node.name == "BlendAnimationDirect" {
        blend.set(297, FieldKind::Float, PropertyValue::Float(parse_f32(node, "mix", 1.0, ctx.diagnostics)));
        if let Some(input) = node.attrs.get("input") {
            if let Some(index) = inputs.iter().position(|name| name == input) {
                blend.set(168, FieldKind::Uint, PropertyValue::Uint(index as u64));
            }
        }
    }
    let object_index = file.objects.len();
    file.objects.push(blend);
    if let Some(animation) = node.attrs.get("animation") {
        ctx.pending.push(Pending::Animation {
            object: object_index,
            key: 165,
            name: animation.clone(),
            artboard: ctx.artboard.clone(),
            node: node.clone(),
        });
    }
    let _ = machine;
}

fn compile_listener(node: &RmlNode, inputs: &[String], file: &mut RivFile, ctx: &mut Ctx) {
    let listener = RivObject::new(TYPE_LISTENER);
    let object_index = file.objects.len();
    file.objects.push(listener);
    if let Some(target) = node.attrs.get("target") {
        ctx.pending.push(Pending::Id {
            object: object_index,
            key: 224,
            name: target.clone(),
            node: node.clone(),
        });
    }
    let kind = node.attrs.get("listener").map(String::as_str).unwrap_or("click");
    match kind {
        "keyboard" => {
            let mut listener_type = RivObject::new(TYPE_LISTENER_KEYBOARD);
            listener_type.set(965, FieldKind::Uint, PropertyValue::Uint(15));
            file.objects.push(listener_type);
            let mut input = RivObject::new(TYPE_KEYBOARD_INPUT);
            input.set(971, FieldKind::Uint, PropertyValue::Uint(key_code(node.attrs.get("key").map(String::as_str).unwrap_or("space"))));
            let phase = match node.attrs.get("phase").map(String::as_str) {
                Some("up") => 4,
                Some("repeat") => 2,
                Some("down") | None => 1,
                Some(other) => other.parse().unwrap_or(1),
            };
            input.set(972, FieldKind::Uint, PropertyValue::Uint(phase));
            file.objects.push(input);
        }
        "gamepad" => {
            let mut listener_type = RivObject::new(TYPE_LISTENER_GAMEPAD);
            listener_type.set(965, FieldKind::Uint, PropertyValue::Uint(17));
            file.objects.push(listener_type);
            let mut input = RivObject::new(TYPE_GAMEPAD_INPUT);
            let kind = match node.attrs.get("kind").map(String::as_str) {
                Some("axis") => 1,
                Some("connected") => 2,
                Some("disconnected") => 3,
                _ => 0,
            };
            input.set(1021, FieldKind::Uint, PropertyValue::Uint(kind));
            input.set(1018, FieldKind::Uint, PropertyValue::Uint(1));
            input.set(1019, FieldKind::Uint, PropertyValue::Uint(parse_f32(node, "index", 0.0, ctx.diagnostics) as u64));
            let phase = match node.attrs.get("phase").map(String::as_str) {
                Some("up") => 2,
                Some("all") => 3,
                _ => 1,
            };
            input.set(1020, FieldKind::Uint, PropertyValue::Uint(phase));
            file.objects.push(input);
        }
        "event" => {
            let mut input = RivObject::new(TYPE_LISTENER_EVENT);
            input.set(965, FieldKind::Uint, PropertyValue::Uint(5));
            let object_index = file.objects.len();
            file.objects.push(input);
            if let Some(event) = node.attrs.get("event") {
                ctx.pending.push(Pending::Id {
                    object: object_index,
                    key: 962,
                    name: event.clone(),
                    node: node.clone(),
                });
            }
        }
        other => {
            let view_model_input = node
                .children
                .iter()
                .any(|child| child.name == "ListenerInputTypeViewModel");
            if !view_model_input {
                let mut input = RivObject::new(TYPE_LISTENER_INPUT);
                input.set(965, FieldKind::Uint, PropertyValue::Uint(listener_type(other)));
                file.objects.push(input);
            }
        }
    }
    for child in &node.children {
        if child.name == "ListenerInputTypeSemantic" {
            let mut input = RivObject::new(669);
            input.set(965, FieldKind::Uint, PropertyValue::Uint(16));
            file.objects.push(input);
            for nested in &child.children {
                if nested.name != "SemanticInput" {
                    continue;
                }
                let mut semantic = RivObject::new(670);
                let action = match nested.attrs.get("actionType").map(String::as_str) {
                    Some("increase") => 1,
                    Some("decrease") => 2,
                    _ => 0,
                };
                semantic.set(1010, FieldKind::Uint, PropertyValue::Uint(action));
                file.objects.push(semantic);
            }
            continue;
        }
        compile_action(child, inputs, file, ctx);
    }
    crate::data::compile_listener_extras(node, file, ctx);
}

fn compile_action(node: &RmlNode, inputs: &[String], file: &mut RivFile, ctx: &mut Ctx) {
    let type_key = match node.name.as_str() {
        "ListenerBoolChange" => TYPE_BOOL_CHANGE,
        "ListenerNumberChange" => TYPE_NUMBER_CHANGE,
        "ListenerTriggerChange" => TYPE_TRIGGER_CHANGE,
        "ListenerAlignTarget" => TYPE_ALIGN,
        "ListenerFireEvent" => TYPE_FIRE_EVENT,
        "FocusActionTarget" => 652,
        "FocusActionTraversal" => 672,
        "FocusActionClear" => 1037,
        _ => return,
    };
    let mut action = RivObject::new(type_key);
    if let Some(input) = node.attrs.get("input") {
        if let Some(index) = inputs.iter().position(|name| name == input) {
            action.set(227, FieldKind::Uint, PropertyValue::Uint(index as u64));
        } else {
            ctx.diagnostics.push(Diagnostic::error("rml.ref", node.file.clone(), node.line, node.column, format!("no input named {input}")));
        }
    }
    if node.name == "ListenerBoolChange" {
        let value = match node.attrs.get("value").map(String::as_str) {
            Some("false") => 0,
            Some("toggle") => 2,
            _ => 1,
        };
        action.set(228, FieldKind::Uint, PropertyValue::Uint(value));
    }
    if node.name == "ListenerNumberChange" {
        action.set(229, FieldKind::Float, PropertyValue::Float(parse_f32(node, "value", 0.0, ctx.diagnostics)));
    }
    if node.name == "ListenerAlignTarget" {
        if node.attrs.get("preserveOffset").map(String::as_str) == Some("true") {
            action.set(541, FieldKind::Bool, PropertyValue::Bool(true));
        }
    }
    let object_index = file.objects.len();
    file.objects.push(action);
    if node.name == "ListenerAlignTarget" {
        if let Some(target) = node.attrs.get("target") {
            ctx.pending.push(Pending::Id { object: object_index, key: 240, name: target.clone(), node: node.clone() });
        }
    }
    if node.name == "ListenerFireEvent" {
        if let Some(event) = node.attrs.get("event") {
            ctx.pending.push(Pending::Id { object: object_index, key: 389, name: event.clone(), node: node.clone() });
        }
    }
    if node.name == "FocusActionTarget" {
        if let Some(target) = node.attrs.get("target") {
            ctx.pending.push(Pending::Id { object: object_index, key: 952, name: target.clone(), node: node.clone() });
        }
    }
    if node.name == "FocusActionTraversal" {
        let kind = match node.attrs.get("traversalKind").map(String::as_str) {
            Some("previous") => 1,
            Some("up") => 2,
            Some("down") => 3,
            Some("left") => 4,
            Some("right") => 5,
            _ => 0,
        };
        set_uint(file, object_index, 1011, kind);
    }
}

fn truthy_attr(node: &RmlNode, name: &str) -> bool {
    matches!(node.attrs.get(name).map(String::as_str), Some("true") | Some("1"))
}

fn semantic_role(name: Option<&str>) -> u64 {
    match name.unwrap_or("none") {
        "button" => 1,
        "link" => 2,
        "checkbox" => 3,
        "switchControl" => 4,
        "slider" => 5,
        "textField" => 6,
        "text" => 7,
        "image" => 8,
        "group" => 9,
        "list" => 10,
        "listItem" => 11,
        "tab" => 12,
        "tabList" => 13,
        "dialog" => 14,
        "alertDialog" => 15,
        "radioGroup" => 16,
        "radioButton" => 17,
        other => other.parse().unwrap_or(0),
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
        "CubicInterpolator" | "CubicValueInterpolator" => {
            let index = *next_index;
            *next_index += 1;
            let type_key = if node.name == "CubicInterpolator" { TYPE_CUBIC } else { TYPE_CUBIC_VALUE };
            let mut interpolator = RivObject::new(type_key);
            set_name(&mut interpolator, node);
            interpolator.set(63, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x1", 0.42, ctx.diagnostics)));
            interpolator.set(64, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y1", 0.0, ctx.diagnostics)));
            interpolator.set(65, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x2", 0.58, ctx.diagnostics)));
            interpolator.set(66, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y2", 1.0, ctx.diagnostics)));
            remember(&mut interpolator, node, index, ctx);
            file.objects.push(interpolator);
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            true
        }
        "ElasticInterpolator" => {
            let index = *next_index;
            *next_index += 1;
            let mut interpolator = RivObject::new(TYPE_ELASTIC);
            set_name(&mut interpolator, node);
            let easing = match node.attrs.get("easing").map(String::as_str) {
                Some("easeOut") => 1,
                Some("easeInOut") => 2,
                _ => 0,
            };
            interpolator.set(405, FieldKind::Uint, PropertyValue::Uint(easing));
            interpolator.set(406, FieldKind::Float, PropertyValue::Float(parse_f32(node, "amplitude", 1.0, ctx.diagnostics)));
            interpolator.set(407, FieldKind::Float, PropertyValue::Float(parse_f32(node, "period", 1.0, ctx.diagnostics)));
            remember(&mut interpolator, node, index, ctx);
            file.objects.push(interpolator);
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            true
        }
        "RootBone" | "Bone" => {
            let index = *next_index;
            *next_index += 1;
            let mut bone = RivObject::new(if node.name == "RootBone" { TYPE_ROOT_BONE } else { TYPE_BONE });
            set_name(&mut bone, node);
            bone.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            if node.name == "RootBone" {
                bone.set(90, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)));
                bone.set(91, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)));
            }
            bone.set(89, FieldKind::Float, PropertyValue::Float(parse_f32(node, "length", 0.0, ctx.diagnostics)));
            if node.attrs.contains_key("rotation") {
                bone.set(15, FieldKind::Float, PropertyValue::Float(parse_f32(node, "rotation", 0.0, ctx.diagnostics)));
            }
            remember(&mut bone, node, index, ctx);
            file.objects.push(bone);
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_any_child(child, index, next_index, file, ctx);
            }
            true
        }
        "Skin" => {
            let index = emit_component(node, TYPE_SKIN, parent_id, next_index, file, ctx);
            file.objects.last_mut().unwrap().set(104, FieldKind::Float, PropertyValue::Float(1.0));
            file.objects.last_mut().unwrap().set(107, FieldKind::Float, PropertyValue::Float(1.0));
            crate::data::compile_bind_children(node, "Skin", file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_any_child(child, index, next_index, file, ctx);
            }
            true
        }
        "Tendon" => {
            let mut tendon = RivObject::new(TYPE_TENDON);
            set_name(&mut tendon, node);
            tendon.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            tendon.set(96, FieldKind::Float, PropertyValue::Float(1.0));
            tendon.set(99, FieldKind::Float, PropertyValue::Float(1.0));
            let index = *next_index;
            *next_index += 1;
            remember(&mut tendon, node, index, ctx);
            let object_index = file.objects.len();
            file.objects.push(tendon);
            if let Some(bone) = node.attrs.get("bone") {
                ctx.pending.push(Pending::Id { object: object_index, key: 95, name: bone.clone(), node: node.clone() });
            }
            crate::data::compile_bind_children(node, "Tendon", file, ctx);
            true
        }
        "Weight" => {
            let mut weight = RivObject::new(TYPE_WEIGHT);
            set_name(&mut weight, node);
            weight.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            let (values, indices) = pack_weights(node);
            weight.set(102, FieldKind::Uint, PropertyValue::Uint(values));
            weight.set(103, FieldKind::Uint, PropertyValue::Uint(indices));
            *next_index += 1;
            file.objects.push(weight);
            crate::data::compile_bind_children(node, "Weight", file, ctx);
            true
        }
        "IKConstraint" | "DistanceConstraint" | "TransformConstraint" | "TranslationConstraint" | "ScaleConstraint" | "RotationConstraint" | "FollowPathConstraint" => {
            let type_key = match node.name.as_str() {
                "IKConstraint" => TYPE_IK,
                "DistanceConstraint" => TYPE_DISTANCE,
                "TransformConstraint" => TYPE_TRANSFORM,
                "TranslationConstraint" => TYPE_TRANSLATION,
                "ScaleConstraint" => TYPE_SCALE,
                "RotationConstraint" => TYPE_ROTATION,
                _ => TYPE_FOLLOW,
            };
            let mut constraint = RivObject::new(type_key);
            set_name(&mut constraint, node);
            constraint.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            constraint.set(172, FieldKind::Float, PropertyValue::Float(parse_f32(node, "strength", 1.0, ctx.diagnostics)));
            if node.name == "IKConstraint" {
                constraint.set(175, FieldKind::Uint, PropertyValue::Uint(parse_f32(node, "parentBoneCount", 1.0, ctx.diagnostics) as u64));
                if node.attrs.get("invert").map(String::as_str) == Some("true") {
                    constraint.set(174, FieldKind::Bool, PropertyValue::Bool(true));
                }
            }
            if node.name == "DistanceConstraint" {
                constraint.set(177, FieldKind::Float, PropertyValue::Float(parse_f32(node, "distance", 0.0, ctx.diagnostics)));
            }
            if node.name == "FollowPathConstraint" {
                constraint.set(363, FieldKind::Float, PropertyValue::Float(parse_f32(node, "distance", 0.0, ctx.diagnostics)));
                if node.attrs.get("orient").map(String::as_str) == Some("true") {
                    constraint.set(364, FieldKind::Bool, PropertyValue::Bool(true));
                }
            }
            let index = *next_index;
            *next_index += 1;
            remember(&mut constraint, node, index, ctx);
            let object_index = file.objects.len();
            file.objects.push(constraint);
            if let Some(target) = node.attrs.get("target") {
                ctx.pending.push(Pending::Id { object: object_index, key: 173, name: target.clone(), node: node.clone() });
            }
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            true
        }
        "Mesh" => {
            let index = *next_index;
            *next_index += 1;
            let mut mesh = RivObject::new(TYPE_MESH);
            set_name(&mut mesh, node);
            mesh.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            if let Some(triangles) = node.attrs.get("triangles") {
                mesh.set(223, FieldKind::Bytes, PropertyValue::Bytes(encode_triangles(triangles)));
            }
            remember(&mut mesh, node, index, ctx);
            file.objects.push(mesh);
            crate::data::compile_bind_children(node, "Mesh", file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_any_child(child, index, next_index, file, ctx);
            }
            true
        }
        "MeshVertex" => {
            let mut vertex = RivObject::new(TYPE_MESH_VERTEX);
            set_name(&mut vertex, node);
            vertex.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            vertex.set(24, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)));
            vertex.set(25, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)));
            vertex.set(215, FieldKind::Float, PropertyValue::Float(parse_f32(node, "u", 0.0, ctx.diagnostics)));
            vertex.set(216, FieldKind::Float, PropertyValue::Float(parse_f32(node, "v", 0.0, ctx.diagnostics)));
            let index = *next_index;
            *next_index += 1;
            remember(&mut vertex, node, index, ctx);
            file.objects.push(vertex);
            crate::data::compile_bind_children(node, "MeshVertex", file, ctx);
            for child in &node.children {
                if crate::data::is_bind_node(child) {
                    continue;
                }
                compile_any_child(child, index, next_index, file, ctx);
            }
            true
        }
        "Joystick" => {
            let mut joystick = RivObject::new(TYPE_JOYSTICK);
            set_name(&mut joystick, node);
            joystick.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            joystick.set(303, FieldKind::Float, PropertyValue::Float(parse_f32(node, "x", 0.0, ctx.diagnostics)));
            joystick.set(304, FieldKind::Float, PropertyValue::Float(parse_f32(node, "y", 0.0, ctx.diagnostics)));
            joystick.set(305, FieldKind::Float, PropertyValue::Float(parse_f32(node, "width", 100.0, ctx.diagnostics)));
            joystick.set(306, FieldKind::Float, PropertyValue::Float(parse_f32(node, "height", 100.0, ctx.diagnostics)));
            joystick.set(307, FieldKind::Float, PropertyValue::Float(parse_f32(node, "originX", 0.5, ctx.diagnostics)));
            joystick.set(308, FieldKind::Float, PropertyValue::Float(parse_f32(node, "originY", 0.5, ctx.diagnostics)));
            let index = *next_index;
            *next_index += 1;
            remember(&mut joystick, node, index, ctx);
            let object_index = file.objects.len();
            file.objects.push(joystick);
            if let Some(animation) = node.attrs.get("xAnimation") {
                ctx.pending.push(Pending::Animation { object: object_index, key: 301, name: animation.clone(), artboard: ctx.artboard.clone(), node: node.clone() });
            }
            if let Some(animation) = node.attrs.get("yAnimation") {
                ctx.pending.push(Pending::Animation { object: object_index, key: 302, name: animation.clone(), artboard: ctx.artboard.clone(), node: node.clone() });
            }
            if let Some(target) = node.attrs.get("handleSource") {
                ctx.pending.push(Pending::Id { object: object_index, key: 313, name: target.clone(), node: node.clone() });
            }
            crate::data::compile_bind_children(node, "Joystick", file, ctx);
            true
        }
        "NestedLinearAnimation" | "NestedStateMachine" => {
            let mut nested = RivObject::new(if node.name == "NestedLinearAnimation" { TYPE_NESTED_LINEAR } else { TYPE_NESTED_MACHINE });
            set_name(&mut nested, node);
            nested.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            if node.name == "NestedLinearAnimation" {
                nested.set(200, FieldKind::Float, PropertyValue::Float(parse_f32(node, "mix", 1.0, ctx.diagnostics)));
            }
            let index = *next_index;
            *next_index += 1;
            remember(&mut nested, node, index, ctx);
            let object_index = file.objects.len();
            file.objects.push(nested);
            let artboard = node.attrs.get("artboard").cloned().unwrap_or_else(|| ctx.nested_artboard.clone());
            if let Some(animation) = node.attrs.get("animation") {
                let pending = if node.name == "NestedLinearAnimation" {
                    Pending::NestedAnimation { object: object_index, key: 198, name: animation.clone(), artboard, node: node.clone() }
                } else {
                    Pending::NestedMachine { object: object_index, key: 198, name: animation.clone(), artboard, node: node.clone() }
                };
                ctx.pending.push(pending);
            }
            crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
            true
        }
        "FocusData" => {
            let index = *next_index;
            *next_index += 1;
            let mut focus = RivObject::new(TYPE_FOCUS);
            set_name(&mut focus, node);
            focus.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            let can_focus = node.attrs.get("canFocus").map(String::as_str) != Some("false");
            let can_touch = node.attrs.get("canTouch").map(String::as_str) != Some("false");
            let can_traverse = node.attrs.get("canTraverse").map(String::as_str) != Some("false");
            let mut flags = 0u64;
            if can_focus {
                flags |= 1;
            }
            if can_touch {
                flags |= 2;
            }
            if can_traverse {
                flags |= 4;
            }
            focus.set(953, FieldKind::Bool, PropertyValue::Bool(can_focus));
            focus.set(954, FieldKind::Bool, PropertyValue::Bool(can_touch));
            focus.set(955, FieldKind::Bool, PropertyValue::Bool(can_traverse));
            focus.set(1033, FieldKind::Uint, PropertyValue::Uint(flags));
            let edge = match node.attrs.get("edgeBehavior").map(String::as_str) {
                Some("closedLoop") => 1,
                Some("stop") => 2,
                _ => 0,
            };
            if node.attrs.contains_key("edgeBehavior") {
                focus.set(956, FieldKind::Uint, PropertyValue::Uint(edge));
            }
            remember(&mut focus, node, index, ctx);
            file.objects.push(focus);
            crate::data::compile_bind_children(node, "FocusData", file, ctx);
            true
        }
        "SemanticData" => {
            let index = *next_index;
            *next_index += 1;
            let mut semantic = RivObject::new(668);
            set_name(&mut semantic, node);
            semantic.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
            semantic.set(982, FieldKind::Uint, PropertyValue::Uint(semantic_role(node.attrs.get("role").map(String::as_str))));
            if let Some(label) = node.attrs.get("label") {
                semantic.set(983, FieldKind::Bytes, PropertyValue::Bytes(label.clone().into_bytes()));
            }
            if let Some(value) = node.attrs.get("value") {
                semantic.set(984, FieldKind::Bytes, PropertyValue::Bytes(value.clone().into_bytes()));
            }
            if let Some(hint) = node.attrs.get("hint") {
                semantic.set(985, FieldKind::Bytes, PropertyValue::Bytes(hint.clone().into_bytes()));
            }
            if let Some(level) = node.attrs.get("headingLevel") {
                semantic.set(986, FieldKind::Uint, PropertyValue::Uint(level.parse().unwrap_or(0)));
            }
            let mut traits = 0u64;
            for (name, bit) in [
                ("expandable", 1u64),
                ("selectable", 2),
                ("checkable", 4),
                ("toggleable", 8),
                ("requirable", 16),
                ("enablable", 32),
                ("focusable", 64),
            ] {
                if truthy_attr(node, name) {
                    traits |= bit;
                }
            }
            let mut states = 0u64;
            for (name, bit) in [
                ("expanded", 1u64),
                ("selected", 2),
                ("toggled", 16),
                ("required", 32),
                ("disabled", 64),
                ("focused", 128),
                ("hidden", 256),
                ("liveRegion", 512),
                ("readOnly", 1024),
                ("modal", 2048),
                ("obscured", 4096),
                ("multiline", 8192),
            ] {
                if truthy_attr(node, name) {
                    states |= bit;
                }
            }
            match node.attrs.get("checked").map(String::as_str) {
                Some("checked") | Some("true") => states |= 1 << 2,
                Some("mixed") => states |= 2 << 2,
                _ => {}
            }
            if traits != 0 {
                semantic.set(987, FieldKind::Uint, PropertyValue::Uint(traits));
            }
            if states != 0 {
                semantic.set(988, FieldKind::Uint, PropertyValue::Uint(states));
            }
            remember(&mut semantic, node, index, ctx);
            let object_index = file.objects.len();
            file.objects.push(semantic);
            if let Some(target) = node.attrs.get("target") {
                ctx.pending.push(Pending::Id {
                    object: object_index,
                    key: PROP_PARENT_ID,
                    name: target.clone(),
                    node: node.clone(),
                });
            }
            crate::data::compile_bind_children(node, "SemanticData", file, ctx);
            true
        }
        _ => false,
    }
}

fn emit_component(node: &RmlNode, type_key: u16, parent_id: u64, next_index: &mut u64, file: &mut RivFile, ctx: &mut Ctx) -> u64 {
    let index = *next_index;
    *next_index += 1;
    let mut object = RivObject::new(type_key);
    set_name(&mut object, node);
    object.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    remember(&mut object, node, index, ctx);
    file.objects.push(object);
    index
}

fn pack_weights(node: &RmlNode) -> (u64, u64) {
    let weights = parse_list(node.attrs.get("weights").map(String::as_str).unwrap_or("1"));
    let bones = parse_list(node.attrs.get("bones").map(String::as_str).unwrap_or("0"));
    let mut values = 0u64;
    let mut indices = 0u64;
    for i in 0..4 {
        let weight = weights.get(i).copied().unwrap_or(0.0);
        let bone = bones.get(i).copied().unwrap_or(0.0) as u64;
        let packed = (weight.clamp(0.0, 1.0) * 255.0).round() as u64;
        values |= packed << (i * 8);
        indices |= (bone & 0xff) << (i * 8);
    }
    (values, indices)
}

fn parse_list(raw: &str) -> Vec<f32> {
    raw.split(|c| c == ',' || c == ' ')
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse().ok())
        .collect()
}

fn encode_triangles(raw: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for part in raw.split(|c: char| c == ',' || c.is_whitespace()) {
        if part.is_empty() {
            continue;
        }
        if let Ok(value) = part.parse::<u64>() {
            write_varuint(&mut bytes, value);
        }
    }
    bytes
}

fn write_varuint(out: &mut Vec<u8>, mut value: u64) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

fn listener_type(name: &str) -> u64 {
    match name {
        "enter" => 0,
        "exit" => 1,
        "down" => 2,
        "up" => 3,
        "move" => 4,
        "event" => 5,
        _ => 6,
    }
}

fn key_code(name: &str) -> u64 {
    match name {
        "space" => 32,
        "enter" => 257,
        "tab" => 258,
        "escape" => 256,
        "left" => 263,
        "right" => 262,
        "up" => 265,
        "down" => 264,
        other if other.len() == 1 => other.chars().next().unwrap().to_ascii_uppercase() as u64,
        other => other.parse().unwrap_or(32),
    }
}
