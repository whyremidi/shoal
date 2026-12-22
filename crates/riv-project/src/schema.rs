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
            prop("style", 494, "id", false, false),
            prop("clip", 196, "bool", true, true),
            prop("fractionalWidth", 706, "float", true, true),
            prop("fractionalHeight", 707, "float", true, true),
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
    types.extend(phase4_layout_types());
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
    ]
}

fn phase4_layout_types() -> Vec<SchemaType> {
    vec![
        ty("LayoutComponent", 409, vec![
            prop("clip", 196, "bool", true, true),
            prop("width", 7, "float", true, true),
            prop("height", 8, "float", true, true),
            prop("style", 494, "id", false, false),
            prop("fractionalWidth", 706, "float", true, true),
            prop("fractionalHeight", 707, "float", true, true),
        ]),
        ty("LayoutComponentStyle", 420, vec![
            prop("layoutType", 1059, "uint", true, true),
            prop("flexDirection", 598, "uint", true, true),
            prop("direction", 599, "uint", true, true),
            prop("flexWrap", 604, "uint", true, true),
            prop("layoutAlignment", 632, "uint", true, true),
            prop("paddingLeft", 512, "float", true, true),
            prop("gapHorizontal", 498, "float", true, true),
            prop("gapVertical", 499, "float", true, true),
            prop("positionType", 597, "uint", true, true),
            prop("interpolator", 591, "id", false, false),
            prop("layoutWidthScaleType", 655, "uint", true, true),
            prop("layoutHeightScaleType", 656, "uint", true, true),
        ]),
        ty("LayoutSizingStyle", 1056, vec![
            prop("layoutWidthScaleType", 655, "uint", true, true),
            prop("layoutHeightScaleType", 656, "uint", true, true),
        ]),
        ty("LayoutNodeStyle", 1057, vec![
            prop("width", 1066, "float", true, true),
            prop("height", 1067, "float", true, true),
        ]),
        ty("LayoutParticipant", 1066, vec![
            prop("layoutWidthScaleType", 655, "uint", true, true),
            prop("layoutHeightScaleType", 656, "uint", true, true),
        ]),
        ty("NestedArtboardLayout", 452, vec![
            prop("artboard", 197, "id", false, false),
            prop("instanceWidth", 663, "float", true, true),
            prop("instanceHeight", 664, "float", true, true),
            prop("isStateful", 1014, "bool", false, false),
        ]),
        ty("NestedArtboardLeaf", 451, vec![
            prop("artboard", 197, "id", false, false),
            prop("fit", 538, "uint", true, false),
            prop("fitToLayoutParent", 1098, "bool", true, false),
            prop("isStateful", 1014, "bool", false, false),
        ]),
        ty("ScrollConstraint", 521, vec![
            prop("scrollOffsetX", 759, "float", true, true),
            prop("scrollOffsetY", 760, "float", true, true),
            prop("interactive", 891, "bool", false, false),
        ]),
        ty("ScrollBarConstraint", 522, vec![prop("scrollConstraint", 725, "id", false, false)]),
        ty("ScrollPhysics", 523, vec![]),
        ty("ClampedScrollPhysics", 524, vec![]),
        ty("ElasticScrollPhysics", 525, vec![]),
        ty("DraggableConstraint", 520, vec![prop("direction", 722, "uint", false, false)]),
        ty("ForegroundLayoutDrawable", 513, vec![]),
        ty("ArtboardComponentList", 559, vec![]),
        ty("ArtboardComponentListOverride", 606, vec![]),
        ty("ArtboardListMapRule", 648, vec![]),
        ty("ListPath", 619, vec![]),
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
