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
            prop("viewModel", 583, "id", false, false),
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
    types.extend(phase4_audio_types());
    types.extend(phase4_data_types());
    types.extend(phase5_gpu_types());
    types
}

fn phase5_gpu_types() -> Vec<SchemaType> {
    vec![
        ty("BitmapCache", 136, vec![
            prop("resolution", 417, "float", true, true),
            prop("cacheFlags", 418, "uint", false, false),
        ]),
        ty("LayerMask", 154, vec![
            prop("sourceId", 459, "id", false, false),
            prop("maskFlags", 460, "uint", false, false),
            prop("resolution", 458, "float", true, true),
        ]),
        ty("Feather", 533, vec![
            prop("space", 748, "uint", false, false),
            prop("strength", 749, "float", true, true),
            prop("offsetX", 750, "float", true, true),
            prop("offsetY", 751, "float", true, true),
            prop("inner", 752, "bool", false, false),
        ]),
    ]
}

fn phase4_data_types() -> Vec<SchemaType> {
    let vm_prop = |name: &str, key: u16| {
        ty(
            name,
            key,
            vec![
                prop("name", 557, "string", false, false),
                prop("componentProps", 957, "uint", false, false),
            ],
        )
    };
    vec![
        ty("ViewModel", 435, vec![
            prop("name", 557, "string", false, false),
            prop("viewModelType", 981, "uint", false, false),
        ]),
        ty("ViewModelInstance", 437, vec![
            prop("name", 4, "string", false, false),
            prop("viewModel", 566, "id", false, false),
        ]),
        vm_prop("ViewModelPropertyNumber", 431),
        vm_prop("ViewModelPropertyString", 443),
        vm_prop("ViewModelPropertyBoolean", 448),
        vm_prop("ViewModelPropertyColor", 440),
        vm_prop("ViewModelPropertyTrigger", 502),
        vm_prop("ViewModelPropertyEnum", 509),
        ty("ViewModelPropertyEnumCustom", 439, vec![
            prop("name", 557, "string", false, false),
            prop("componentProps", 957, "uint", false, false),
            prop("enum", 574, "id", false, false),
        ]),
        vm_prop("ViewModelPropertyList", 434),
        ty("ViewModelPropertyViewModel", 436, vec![
            prop("name", 557, "string", false, false),
            prop("componentProps", 957, "uint", false, false),
            prop("viewModel", 565, "id", false, false),
        ]),
        vm_prop("ViewModelPropertyArtboard", 598),
        vm_prop("ViewModelPropertyAssetImage", 585),
        vm_prop("ViewModelPropertyAssetFont", 1034),
        vm_prop("ViewModelPropertyAssetBlob", 1043),
        vm_prop("ViewModelPropertySymbolListIndex", 564),
        ty("ViewModelInstanceNumber", 442, vec![prop("propertyValue", 575, "float", false, true)]),
        ty("ViewModelInstanceString", 433, vec![prop("propertyValue", 561, "string", false, true)]),
        ty("ViewModelInstanceBoolean", 449, vec![prop("propertyValue", 593, "bool", false, true)]),
        ty("ViewModelInstanceColor", 426, vec![prop("propertyValue", 555, "color", false, true)]),
        ty("ViewModelInstanceTrigger", 501, vec![]),
        ty("ViewModelInstanceEnum", 432, vec![prop("propertyValue", 560, "uint", false, true)]),
        ty("ViewModelInstanceList", 441, vec![]),
        ty("ViewModelInstanceListItem", 427, vec![
            prop("viewModel", 549, "id", false, false),
            prop("viewModelInstance", 550, "id", false, false),
        ]),
        ty("ViewModelInstanceViewModel", 444, vec![prop("propertyValue", 577, "id", false, true)]),
        ty("ViewModelInstanceArtboard", 599, vec![prop("propertyValue", 846, "id", false, true)]),
        ty("ViewModelInstanceAssetImage", 587, vec![prop("propertyValue", 824, "id", false, true)]),
        ty("ViewModelInstanceAssetFont", 1035, vec![prop("propertyValue", 824, "id", false, true)]),
        ty("ViewModelInstanceAssetBlob", 1044, vec![prop("propertyValue", 824, "id", false, true)]),
        ty("ViewModelInstanceSymbolListIndex", 566, vec![prop("propertyValue", 814, "uint", false, true)]),
        ty("DataEnum", 510, vec![]),
        ty("DataEnumCustom", 438, vec![prop("name", 572, "string", false, false)]),
        ty("DataEnumValue", 445, vec![
            prop("key", 578, "string", false, false),
            prop("value", 579, "string", false, false),
        ]),
        ty("DataBind", 446, vec![
            prop("property", 586, "uint", false, false),
            prop("flags", 587, "uint", false, false),
            prop("converter", 660, "id", false, false),
        ]),
        ty("DataBindContext", 447, vec![
            prop("property", 586, "uint", false, false),
            prop("flags", 587, "uint", false, false),
            prop("converter", 660, "id", false, false),
            prop("path", 588, "bytes", false, false),
        ]),
        ty("DataBindPath", 643, vec![prop("path", 920, "bytes", false, false)]),
        ty("CustomPropertyGroup", 548, vec![prop("name", 4, "string", false, false)]),
        ty("CustomPropertyNumber", 127, vec![prop("propertyValue", 243, "float", true, true)]),
        ty("CustomPropertyString", 130, vec![prop("propertyValue", 246, "string", false, true)]),
        ty("CustomPropertyBoolean", 129, vec![prop("propertyValue", 245, "bool", true, true)]),
        ty("CustomPropertyColor", 592, vec![prop("propertyValue", 836, "color", true, true)]),
        ty("CustomPropertyTrigger", 613, vec![]),
        ty("CustomPropertyEnum", 616, vec![
            prop("propertyValue", 872, "uint", false, true),
            prop("enum", 873, "id", false, false),
        ]),
        ty("DataConverterStringPad", 530, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterStringTrim", 532, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterToString", 490, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterStringRemoveZeros", 531, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterStringTemplate", 177, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterRounder", 489, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterOperation", 516, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterOperationValue", 500, vec![prop("operationValue", 681, "float", false, false)]),
        ty("DataConverterRangeMapper", 519, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterInterpolator", 534, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterFormula", 536, vec![
            prop("name", 662, "string", false, false),
            prop("randomMode", 887, "uint", false, false),
        ]),
        ty("DataConverterToNumber", 617, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterBooleanNegate", 535, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterNumberToList", 568, vec![
            prop("name", 662, "string", false, false),
            prop("viewModel", 816, "id", false, false),
        ]),
        ty("DataConverterListToLength", 591, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterTrigger", 504, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterGroup", 499, vec![prop("name", 662, "string", false, false)]),
        ty("DataConverterGroupItem", 498, vec![prop("converter", 679, "id", false, false)]),
        ty("StringTemplateArgument", 156, vec![prop("name", 481, "string", false, false)]),
        ty("StringTemplateArgumentString", 157, vec![
            prop("name", 481, "string", false, false),
            prop("propertyValue", 482, "string", false, true),
        ]),
        ty("StringTemplateArgumentNumber", 176, vec![
            prop("name", 481, "string", false, false),
            prop("propertyValue", 483, "float", false, true),
        ]),
        ty("FormulaToken", 537, vec![]),
        ty("FormulaTokenArgumentSeparator", 538, vec![]),
        ty("FormulaTokenParenthesis", 539, vec![]),
        ty("FormulaTokenParenthesisClose", 540, vec![]),
        ty("FormulaTokenOperation", 541, vec![prop("operationType", 775, "uint", false, false)]),
        ty("FormulaTokenFunction", 542, vec![prop("functionType", 776, "uint", false, false)]),
        ty("FormulaTokenValue", 543, vec![prop("operationValue", 777, "float", false, false)]),
        ty("FormulaTokenParenthesisOpen", 544, vec![]),
        ty("FormulaTokenInput", 545, vec![]),
        ty("BindableProperty", 9, vec![]),
        ty("BindablePropertyString", 471, vec![prop("propertyValue", 635, "string", false, true)]),
        ty("BindablePropertyBoolean", 472, vec![prop("propertyValue", 634, "bool", false, true)]),
        ty("BindablePropertyNumber", 473, vec![prop("propertyValue", 636, "float", false, true)]),
        ty("BindablePropertyEnum", 474, vec![prop("propertyValue", 637, "uint", false, true)]),
        ty("BindablePropertyColor", 475, vec![prop("propertyValue", 638, "color", false, true)]),
        ty("BindablePropertyTrigger", 503, vec![prop("propertyValue", 686, "uint", false, true)]),
        ty("BindablePropertyInteger", 567, vec![prop("propertyValue", 686, "uint", false, true)]),
        ty("BindablePropertyAsset", 588, vec![prop("propertyValue", 823, "id", false, true)]),
        ty("BindablePropertyList", 590, vec![]),
        ty("BindablePropertyId", 596, vec![prop("propertyValue", 823, "id", false, true)]),
        ty("BindablePropertyArtboard", 597, vec![prop("propertyValue", 823, "id", false, true)]),
        ty("BindablePropertyViewModel", 662, vec![prop("propertyValue", 823, "id", false, true)]),
        ty("ListenerInputTypeViewModel", 660, vec![prop("path", 963, "bytes", false, false)]),
        ty("ListenerViewModelChange", 487, vec![]),
        ty("TransitionViewModelCondition", 482, vec![prop("opValue", 650, "uint", false, false)]),
        ty("TransitionPropertyViewModelComparator", 479, vec![]),
        ty("TransitionValueBooleanComparator", 481, vec![prop("value", 647, "bool", false, false)]),
        ty("TransitionValueColorComparator", 483, vec![prop("value", 651, "color", false, false)]),
        ty("TransitionValueNumberComparator", 484, vec![prop("value", 652, "float", false, false)]),
        ty("TransitionValueEnumComparator", 485, vec![prop("value", 653, "uint", false, false)]),
        ty("TransitionValueStringComparator", 486, vec![prop("value", 654, "string", false, false)]),
        ty("TransitionValueTriggerComparator", 505, vec![]),
        ty("TransitionValueAssetComparator", 602, vec![]),
        ty("TransitionValueArtboardComparator", 630, vec![]),
    ]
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
        ty("NestedArtboard", 92, vec![
            prop("artboard", 197, "string", false, false),
            prop("isStateful", 1014, "bool", false, false),
        ]),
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
        ty("FocusData", 653, vec![
            prop("canFocus", 953, "bool", false, false),
            prop("canTouch", 954, "bool", false, false),
            prop("canTraverse", 955, "bool", false, false),
            prop("edgeBehavior", 956, "uint", false, false),
        ]),
        ty("SemanticData", 668, vec![
            prop("role", 982, "uint", false, false),
            prop("label", 983, "string", false, false),
            prop("value", 984, "string", false, false),
            prop("hint", 985, "string", false, false),
            prop("headingLevel", 986, "uint", false, false),
        ]),
        ty("ListenerInputTypeSemantic", 669, vec![]),
        ty("SemanticInput", 670, vec![prop("actionType", 1010, "uint", false, false)]),
        ty("FocusActionTarget", 652, vec![prop("target", 952, "id", false, false)]),
        ty("FocusActionTraversal", 672, vec![prop("traversalKind", 1011, "uint", false, false)]),
        ty("FocusActionClear", 1037, vec![]),
        ty("TransitionFocusCondition", 1038, vec![prop("opValue", 650, "uint", false, false)]),
        ty("TransitionPropertyComponentComparator", 667, vec![prop("objectId", 977, "id", false, false)]),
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
