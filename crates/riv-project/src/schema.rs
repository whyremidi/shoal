use serde::Serialize;

#[derive(Clone, Debug)]
pub struct SchemaQuery {
    pub name: Option<String>,
    pub search: Option<String>,
    pub animatable: bool,
    pub bindable: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct SchemaProperty {
    pub name: String,
    pub key: u16,
    pub kind: String,
    pub animatable: bool,
    pub bindable: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct SchemaType {
    pub name: String,
    pub type_key: u16,
    pub properties: Vec<SchemaProperty>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SchemaResult {
    pub types: Vec<SchemaType>,
}

pub fn lookup_schema(query: &SchemaQuery) -> SchemaResult {
    let mut types = phase1_types();
    if let Some(search) = &query.search {
        let needle = search.to_ascii_lowercase();
        types.retain(|t| t.name.to_ascii_lowercase().contains(&needle));
    }
    if let Some(name) = &query.name {
        types.retain(|t| t.name.eq_ignore_ascii_case(name));
    }
    if query.animatable {
        for ty in &mut types {
            ty.properties.retain(|p| p.animatable);
        }
    }
    if query.bindable {
        for ty in &mut types {
            ty.properties.retain(|p| p.bindable);
        }
    }
    SchemaResult { types }
}

fn phase1_types() -> Vec<SchemaType> {
    let mut types = vec![
        ty("Artboard", 1, vec![
            prop("name", 4, "string", false, false),
            prop("width", 7, "float", true, true),
            prop("height", 8, "float", true, true),
            prop("originX", 11, "float", true, true),
            prop("originY", 12, "float", true, true),
            prop("defaultStateMachine", 236, "id", false, false),
        ]),
        ty("Shape", 3, vec![
            prop("name", 4, "string", false, false),
            prop("x", 13, "float", true, true),
            prop("y", 14, "float", true, true),
        ]),
        ty("Rectangle", 7, vec![
            prop("width", 20, "float", true, true),
            prop("height", 21, "float", true, true),
            prop("originX", 123, "float", true, true),
            prop("originY", 124, "float", true, true),
        ]),
        ty("Fill", 20, vec![
            prop("name", 4, "string", false, false),
            prop("fillRule", 40, "uint", false, false),
            prop("blendMode", 747, "uint", true, false),
            prop("isVisible", 41, "bool", true, false),
            prop("additiveAmount", 452, "uint", true, false),
        ]),
        ty("SolidColor", 18, vec![prop("colorValue", 37, "color", true, true)]),
    ];
    types.extend(phase2_types());
    types.extend(phase3_types());
    types
}

fn phase2_types() -> Vec<SchemaType> {
    vec![
        ty("Node", 2, positional()),
        ty("Group", 2, positional()),
        ty("Solo", 147, {
            let mut props = positional();
            props.push(prop("active", 296, "id", false, false));
            props
        }),
        ty("Ellipse", 4, vec![
            prop("width", 20, "float", true, true),
            prop("height", 21, "float", true, true),
        ]),
        ty("Triangle", 8, vec![
            prop("width", 20, "float", true, true),
            prop("height", 21, "float", true, true),
        ]),
        ty("Polygon", 51, vec![
            prop("width", 20, "float", true, true),
            prop("height", 21, "float", true, true),
            prop("points", 125, "uint", false, false),
        ]),
        ty("Star", 52, vec![
            prop("width", 20, "float", true, true),
            prop("height", 21, "float", true, true),
            prop("points", 125, "uint", false, false),
            prop("innerRadius", 127, "float", true, true),
        ]),
        ty("PointsPath", 16, vec![prop("isClosed", 32, "bool", false, false)]),
        ty("StraightVertex", 5, vec![
            prop("x", 24, "float", true, true),
            prop("y", 25, "float", true, true),
            prop("radius", 26, "float", true, false),
        ]),
        ty("CubicDetachedVertex", 6, vec![
            prop("x", 24, "float", true, true),
            prop("y", 25, "float", true, true),
            prop("inRotation", 84, "float", true, false),
            prop("inDistance", 85, "float", true, false),
            prop("outRotation", 86, "float", true, false),
            prop("outDistance", 87, "float", true, false),
        ]),
        ty("CubicAsymmetricVertex", 34, vec![
            prop("x", 24, "float", true, true),
            prop("y", 25, "float", true, true),
            prop("rotation", 79, "float", true, false),
            prop("inDistance", 80, "float", true, false),
            prop("outDistance", 81, "float", true, false),
        ]),
        ty("Stroke", 24, vec![
            prop("thickness", 47, "float", true, true),
            prop("cap", 48, "uint", false, false),
            prop("join", 49, "uint", false, false),
            prop("blendMode", 747, "uint", true, false),
            prop("isVisible", 41, "bool", true, false),
            prop("additiveAmount", 452, "uint", true, false),
        ]),
        ty("LinearGradient", 22, gradient_props()),
        ty("RadialGradient", 17, gradient_props()),
        ty("AngularGradient", 1089, gradient_props()),
        ty("GradientStop", 19, vec![
            prop("colorValue", 38, "color", true, true),
            prop("position", 39, "float", true, false),
        ]),
        ty("PaintImage", 113, vec![
            prop("asset", 415, "id", false, false),
            prop("artboard", 487, "id", false, false),
        ]),
        ty("ClippingShape", 42, vec![
            prop("source", 92, "id", false, false),
            prop("fillRule", 93, "uint", false, false),
            prop("isVisible", 94, "bool", false, false),
        ]),
        ty("TrimPath", 47, vec![
            prop("start", 114, "float", true, true),
            prop("end", 115, "float", true, true),
            prop("offset", 116, "float", true, true),
            prop("mode", 117, "uint", true, false),
        ]),
        ty("DashPath", 506, vec![prop("offset", 690, "float", true, false)]),
        ty("Dash", 507, vec![prop("length", 692, "float", true, false)]),
        ty("Feather", 533, vec![
            prop("strength", 749, "float", true, false),
            prop("space", 748, "uint", false, false),
            prop("offsetX", 750, "float", true, false),
            prop("offsetY", 751, "float", true, false),
            prop("inner", 752, "bool", false, false),
        ]),
        ty("GroupEffect", 645, vec![prop("name", 4, "string", false, false)]),
        ty("TargetEffect", 644, vec![prop("target", 922, "id", false, false)]),
        ty("DrawRules", 49, vec![prop("drawTargetId", 121, "id", true, false)]),
        ty("DrawTarget", 48, vec![
            prop("drawableId", 119, "id", false, false),
            prop("placementValue", 120, "uint", false, false),
        ]),
        ty("NestedArtboard", 92, vec![
            prop("artboard", 197, "id", false, false),
            prop("x", 13, "float", true, true),
            prop("y", 14, "float", true, true),
        ]),
        ty("Image", 100, vec![
            prop("asset", 206, "id", false, false),
            prop("x", 13, "float", true, true),
            prop("y", 14, "float", true, true),
        ]),
        ty("NSlicer", 493, vec![prop("name", 4, "string", false, false)]),
        ty("Axis", 492, vec![
            prop("offset", 675, "float", true, false),
            prop("normalized", 676, "bool", false, false),
        ]),
        ty("Text", 134, vec![
            prop("width", 285, "float", true, true),
            prop("height", 286, "float", true, true),
            prop("align", 281, "uint", true, true),
        ]),
        ty("TextValueRun", 135, vec![
            prop("text", 268, "string", false, false),
            prop("style", 272, "id", false, false),
        ]),
        ty("TextStylePaint", 137, vec![
            prop("font", 279, "id", false, false),
            prop("fontSize", 274, "float", true, true),
        ]),
        ty("TextModifierGroup", 159, positional()),
        ty("TextModifierRange", 158, vec![
            prop("modifyFrom", 327, "float", true, false),
            prop("modifyTo", 336, "float", true, false),
            prop("strength", 334, "float", true, false),
        ]),
        ty("TextFollowPathModifier", 547, vec![
            prop("target", 778, "id", false, false),
            prop("start", 783, "float", true, false),
            prop("end", 784, "float", true, false),
            prop("strength", 785, "float", true, false),
        ]),
        ty("TextInput", 569, vec![prop("text", 817, "string", false, false)]),
        ty("TextInputText", 572, vec![prop("name", 4, "string", false, false)]),
        ty("TextInputCursor", 571, vec![prop("name", 4, "string", false, false)]),
        ty("ImageAsset", 105, vec![
            prop("name", 203, "string", false, false),
            prop("assetId", 204, "uint", false, false),
        ]),
        ty("FontAsset", 141, vec![
            prop("name", 203, "string", false, false),
            prop("assetId", 204, "uint", false, false),
        ]),
        ty("FileAssetContents", 106, vec![prop("bytes", 212, "bytes", false, false)]),
        ty("LinearAnimation", 31, vec![
            prop("name", 55, "string", false, false),
            prop("fps", 56, "uint", false, false),
            prop("duration", 57, "uint", false, false),
            prop("speed", 58, "float", false, false),
            prop("loop", 59, "uint", false, false),
            prop("workStart", 60, "uint", false, false),
            prop("workEnd", 61, "uint", false, false),
            prop("enableWorkArea", 62, "bool", false, false),
        ]),
        ty("KeyedObject", 25, vec![prop("object", 51, "id", false, false)]),
        ty("KeyedProperty", 26, vec![prop("property", 53, "uint", false, false)]),
        ty("KeyFrameDouble", 30, vec![
            prop("frame", 67, "uint", false, false),
            prop("interpolation", 68, "uint", false, false),
            prop("interpolator", 69, "id", false, false),
            prop("value", 70, "float", false, false),
        ]),
    ]
}

fn phase3_types() -> Vec<SchemaType> {
    vec![
        ty("CubicInterpolator", 139, cubic_props()),
        ty("CubicValueInterpolator", 138, cubic_props()),
        ty("ElasticInterpolator", 174, vec![
            prop("easing", 405, "uint", false, false),
            prop("amplitude", 406, "float", false, false),
            prop("period", 407, "float", false, false),
        ]),
        ty("KeyFrameId", 50, vec![
            prop("frame", 67, "uint", false, false),
            prop("value", 122, "id", false, false),
        ]),
        ty("StateMachine", 53, vec![prop("name", 55, "string", false, false)]),
        ty("StateMachineBool", 59, vec![
            prop("name", 138, "string", false, false),
            prop("value", 141, "bool", false, true),
        ]),
        ty("StateMachineNumber", 56, vec![
            prop("name", 138, "string", false, false),
            prop("value", 140, "float", false, true),
        ]),
        ty("StateMachineTrigger", 58, vec![prop("name", 138, "string", false, false)]),
        ty("StateMachineLayer", 57, vec![prop("name", 138, "string", false, false)]),
        ty("EntryState", 63, vec![prop("name", 138, "string", false, false)]),
        ty("AnyState", 62, vec![prop("name", 138, "string", false, false)]),
        ty("ExitState", 64, vec![prop("name", 138, "string", false, false)]),
        ty("AnimationState", 61, vec![
            prop("name", 138, "string", false, false),
            prop("animation", 149, "id", false, false),
        ]),
        ty("BlendState1DInput", 76, vec![
            prop("name", 138, "string", false, false),
            prop("input", 167, "id", false, false),
        ]),
        ty("BlendAnimation1D", 75, vec![
            prop("animation", 165, "id", false, false),
            prop("value", 166, "float", false, false),
        ]),
        ty("BlendStateDirect", 73, vec![prop("name", 138, "string", false, false)]),
        ty("BlendAnimationDirect", 77, vec![
            prop("animation", 165, "id", false, false),
            prop("input", 168, "id", false, false),
            prop("mix", 297, "float", true, false),
        ]),
        ty("StateTransition", 65, vec![
            prop("to", 151, "id", false, false),
            prop("duration", 158, "uint", false, false),
            prop("exitTime", 160, "uint", false, false),
            prop("interpolator", 350, "id", false, false),
        ]),
        ty("TransitionBoolCondition", 71, vec![
            prop("input", 155, "id", false, false),
            prop("value", 156, "uint", false, false),
        ]),
        ty("TransitionNumberCondition", 70, vec![
            prop("input", 155, "id", false, false),
            prop("op", 156, "uint", false, false),
            prop("value", 157, "float", false, false),
        ]),
        ty("TransitionTriggerCondition", 68, vec![prop("input", 155, "id", false, false)]),
        ty("StateMachineListener", 654, vec![prop("target", 224, "id", false, false)]),
        ty("ListenerInputType", 658, vec![prop("listenerType", 965, "uint", false, false)]),
        ty("ListenerInputTypeKeyboard", 665, vec![prop("listenerType", 965, "uint", false, false)]),
        ty("KeyboardInput", 664, vec![
            prop("key", 971, "uint", false, false),
            prop("phase", 972, "uint", false, false),
        ]),
        ty("ListenerInputTypeGamepad", 973, vec![prop("listenerType", 965, "uint", false, false)]),
        ty("GamepadInput", 974, vec![
            prop("kind", 1021, "uint", false, false),
            prop("index", 1019, "uint", false, false),
            prop("phase", 1020, "uint", false, false),
        ]),
        ty("ListenerInputTypeEvent", 659, vec![prop("event", 962, "id", false, false)]),
        ty("ListenerBoolChange", 117, vec![
            prop("input", 227, "id", false, false),
            prop("value", 228, "uint", false, false),
        ]),
        ty("ListenerNumberChange", 118, vec![
            prop("input", 227, "id", false, false),
            prop("value", 229, "float", false, false),
        ]),
        ty("ListenerTriggerChange", 115, vec![prop("input", 227, "id", false, false)]),
        ty("ListenerAlignTarget", 126, vec![prop("target", 240, "id", false, false)]),
        ty("ListenerFireEvent", 168, vec![prop("event", 389, "id", false, false)]),
        ty("FocusData", 653, vec![prop("canFocus", 953, "bool", false, false)]),
        ty("Event", 128, vec![prop("name", 4, "string", false, false)]),
        ty("RootBone", 41, vec![
            prop("x", 90, "float", true, true),
            prop("y", 91, "float", true, true),
            prop("length", 89, "float", true, true),
            prop("rotation", 15, "float", true, true),
        ]),
        ty("Bone", 40, vec![
            prop("length", 89, "float", true, true),
            prop("rotation", 15, "float", true, true),
        ]),
        ty("Skin", 43, vec![prop("name", 4, "string", false, false)]),
        ty("Tendon", 44, vec![prop("bone", 95, "id", false, false)]),
        ty("Weight", 45, vec![
            prop("weights", 102, "uint", false, false),
            prop("bones", 103, "uint", false, false),
        ]),
        ty("IKConstraint", 81, vec![
            prop("target", 173, "id", false, false),
            prop("strength", 172, "float", true, true),
            prop("parentBoneCount", 175, "uint", false, false),
            prop("invert", 174, "bool", false, false),
        ]),
        ty("DistanceConstraint", 82, constraint_props(vec![prop("distance", 177, "float", true, false)])),
        ty("TransformConstraint", 83, constraint_props(vec![])),
        ty("TranslationConstraint", 87, constraint_props(vec![])),
        ty("ScaleConstraint", 88, constraint_props(vec![])),
        ty("RotationConstraint", 89, constraint_props(vec![])),
        ty("FollowPathConstraint", 165, constraint_props(vec![
            prop("distance", 363, "float", true, false),
            prop("orient", 364, "bool", false, false),
        ])),
        ty("Mesh", 109, vec![prop("triangles", 223, "bytes", false, false)]),
        ty("MeshVertex", 108, vec![
            prop("x", 24, "float", true, true),
            prop("y", 25, "float", true, true),
            prop("u", 215, "float", true, false),
            prop("v", 216, "float", true, false),
        ]),
        ty("Joystick", 148, vec![
            prop("x", 303, "float", true, true),
            prop("y", 304, "float", true, true),
            prop("width", 305, "float", true, true),
            prop("height", 306, "float", true, true),
            prop("originX", 307, "float", true, false),
            prop("originY", 308, "float", true, false),
            prop("xAnimation", 301, "id", false, false),
            prop("yAnimation", 302, "id", false, false),
            prop("handleSource", 313, "id", false, false),
        ]),
        ty("NestedLinearAnimation", 97, vec![
            prop("animation", 198, "id", false, false),
            prop("mix", 200, "float", true, false),
        ]),
        ty("NestedStateMachine", 95, vec![prop("animation", 198, "id", false, false)]),
    ]
}

fn positional() -> Vec<SchemaProperty> {
    vec![
        prop("name", 4, "string", false, false),
        prop("x", 13, "float", true, true),
        prop("y", 14, "float", true, true),
    ]
}

fn gradient_props() -> Vec<SchemaProperty> {
    vec![
        prop("startX", 42, "float", true, true),
        prop("startY", 33, "float", true, true),
        prop("endX", 34, "float", true, true),
        prop("endY", 35, "float", true, true),
    ]
}

fn cubic_props() -> Vec<SchemaProperty> {
    vec![
        prop("x1", 63, "float", false, false),
        prop("y1", 64, "float", false, false),
        prop("x2", 65, "float", false, false),
        prop("y2", 66, "float", false, false),
    ]
}

fn constraint_props(extra: Vec<SchemaProperty>) -> Vec<SchemaProperty> {
    let mut props = vec![
        prop("target", 173, "id", false, false),
        prop("strength", 172, "float", true, true),
    ];
    props.extend(extra);
    props
}

fn ty(name: &str, type_key: u16, properties: Vec<SchemaProperty>) -> SchemaType {
    SchemaType {
        name: name.into(),
        type_key,
        properties,
    }
}

fn prop(name: &str, key: u16, kind: &str, animatable: bool, bindable: bool) -> SchemaProperty {
    SchemaProperty {
        name: name.into(),
        key,
        kind: kind.into(),
        animatable,
        bindable,
    }
}
