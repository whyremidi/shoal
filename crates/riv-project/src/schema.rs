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
            prop("blendMode", 747, "uint", true, false),
            prop("isVisible", 41, "bool", true, false),
            prop("additiveAmount", 452, "uint", true, false),
        ]),
        ty("SolidColor", 18, vec![prop("colorValue", 37, "color", true, true)]),
    ];
    types.extend(phase2_types());
    types.extend(phase3_types());
    types.extend(phase4_audio_types());
    types
}

fn phase2_types() -> Vec<SchemaType> {
    vec![
        ty("Ellipse", 4, vec![
            prop("width", 20, "float", true, true),
            prop("height", 21, "float", true, true),
        ]),
        ty("Triangle", 8, vec![
            prop("width", 20, "float", true, true),
            prop("height", 21, "float", true, true),
        ]),
        ty("Polygon", 51, vec![prop("points", 0, "uint", false, false)]),
        ty("Star", 52, vec![prop("points", 0, "uint", false, false)]),
        ty("Stroke", 24, vec![
            prop("thickness", 47, "float", true, true),
            prop("blendMode", 747, "uint", true, false),
            prop("isVisible", 41, "bool", true, false),
            prop("additiveAmount", 452, "uint", true, false),
        ]),
        ty("TrimPath", 47, vec![
            prop("start", 114, "float", true, true),
            prop("end", 115, "float", true, true),
            prop("offset", 116, "float", true, true),
            prop("mode", 117, "uint", true, false),
        ]),
        ty("GroupEffect", 645, vec![prop("name", 4, "string", false, false)]),
        ty("TargetEffect", 644, vec![prop("target", 922, "id", false, false)]),
        ty("LinearGradient", 22, vec![
            prop("startX", 42, "float", true, true),
            prop("endX", 0, "float", true, true),
        ]),
        ty("Image", 100, vec![prop("asset", 206, "string", false, false)]),
        ty("Text", 134, vec![
            prop("width", 285, "float", true, true),
            prop("height", 286, "float", true, true),
            prop("align", 281, "uint", true, true),
        ]),
        ty("TextValueRun", 135, vec![prop("text", 268, "string", false, false)]),
        ty("TextModifierRange", 158, vec![
            prop("modifyFrom", 327, "float", true, false),
            prop("modifyTo", 336, "float", true, false),
            prop("strength", 334, "float", true, false),
        ]),
        ty("TextInput", 569, vec![prop("text", 817, "string", false, false)]),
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
        ty("NestedArtboard", 92, vec![prop("artboard", 197, "string", false, false)]),
        ty("DrawRules", 49, vec![prop("drawTargetId", 121, "id", true, false)]),
        ty("DrawTarget", 48, vec![
            prop("drawableId", 119, "id", false, false),
            prop("placementValue", 120, "uint", false, false),
        ]),
    ]
}

fn phase3_types() -> Vec<SchemaType> {
    vec![
        ty("CubicInterpolator", 139, vec![
            prop("x1", 63, "float", false, false),
            prop("y1", 64, "float", false, false),
            prop("x2", 65, "float", false, false),
            prop("y2", 66, "float", false, false),
        ]),
        ty("CubicValueInterpolator", 138, vec![
            prop("x1", 63, "float", false, false),
            prop("y1", 64, "float", false, false),
            prop("x2", 65, "float", false, false),
            prop("y2", 66, "float", false, false),
        ]),
        ty("ElasticInterpolator", 174, vec![
            prop("amplitude", 406, "float", false, false),
            prop("period", 407, "float", false, false),
        ]),
        ty("StateMachine", 53, vec![prop("name", 55, "string", false, false)]),
        ty("StateMachineBool", 59, vec![prop("value", 141, "bool", false, true)]),
        ty("StateMachineNumber", 56, vec![prop("value", 140, "float", false, true)]),
        ty("StateMachineTrigger", 58, vec![prop("name", 138, "string", false, false)]),
        ty("StateMachineListener", 654, vec![prop("target", 224, "id", false, false)]),
        ty("FocusData", 653, vec![prop("canFocus", 953, "bool", false, false)]),
        ty("RootBone", 41, vec![
            prop("x", 90, "float", true, true),
            prop("y", 91, "float", true, true),
            prop("length", 89, "float", true, true),
        ]),
        ty("Bone", 40, vec![prop("length", 89, "float", true, true)]),
        ty("Joystick", 148, vec![
            prop("width", 305, "float", true, true),
            prop("height", 306, "float", true, true),
        ]),
        ty("Mesh", 109, vec![prop("triangles", 223, "bytes", false, false)]),
        ty("IKConstraint", 81, vec![prop("strength", 172, "float", true, true)]),
        ty("KeyFrameId", 50, vec![prop("value", 122, "id", false, false)]),
        ty("KeyFrameCallback", 171, vec![prop("frame", 67, "uint", false, false)]),
    ]
}

fn phase4_audio_types() -> Vec<SchemaType> {
    vec![
        ty("AudioAsset", 406, vec![
            prop("name", 203, "string", false, false),
            prop("volume", 530, "float", true, true),
        ]),
        ty("BlobAsset", 649, vec![prop("name", 203, "string", false, false)]),
        ty("Event", 128, vec![prop("name", 4, "string", false, false)]),
        ty("OpenUrlEvent", 131, vec![
            prop("name", 4, "string", false, false),
            prop("url", 248, "string", false, false),
            prop("target", 249, "uint", false, false),
        ]),
        ty("AudioEvent", 407, vec![
            prop("name", 4, "string", false, false),
            prop("asset", 408, "id", false, false),
        ]),
        ty("CustomPropertyNumber", 127, vec![prop("propertyValue", 243, "float", true, true)]),
        ty("CustomPropertyString", 130, vec![prop("propertyValue", 246, "string", true, true)]),
        ty("CustomPropertyBoolean", 129, vec![prop("propertyValue", 245, "bool", true, true)]),
        ty("CustomPropertyColor", 592, vec![prop("propertyValue", 836, "color", true, true)]),
        ty("CustomPropertyTrigger", 613, vec![prop("name", 4, "string", false, false)]),
        ty("CustomPropertyEnum", 616, vec![prop("propertyValue", 872, "uint", true, true)]),
    ]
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
