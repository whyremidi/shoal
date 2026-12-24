use crate::diagnostic::Diagnostic;
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct RmlNode {
    pub name: String,
    pub attrs: BTreeMap<String, String>,
    pub children: Vec<RmlNode>,
    pub file: String,
    pub line: u32,
    pub column: u32,
}

#[derive(Clone, Debug)]
pub struct ParsedScene {
    pub roots: Vec<RmlNode>,
    pub diagnostics: Vec<Diagnostic>,
}

const KNOWN_TYPES: &[&str] = &[
    "Rive",
    "Artboard",
    "Shape",
    "Rectangle",
    "Fill",
    "SolidColor",
    "Node",
    "Group",
    "Solo",
    "Ellipse",
    "Triangle",
    "Polygon",
    "Star",
    "PointsPath",
    "StraightVertex",
    "CubicDetachedVertex",
    "CubicAsymmetricVertex",
    "Stroke",
    "LinearGradient",
    "RadialGradient",
    "AngularGradient",
    "GradientStop",
    "PaintImage",
    "ClippingShape",
    "TrimPath",
    "DashPath",
    "Dash",
    "Feather",
    "BitmapCache",
    "LayerMask",
    "GroupEffect",
    "TargetEffect",
    "DrawRules",
    "DrawTarget",
    "NestedArtboard",
    "Image",
    "NSlicer",
    "Axis",
    "Text",
    "TextValueRun",
    "TextStylePaint",
    "TextModifierGroup",
    "TextModifierRange",
    "TextFollowPathModifier",
    "TextInput",
    "TextInputText",
    "TextInputCursor",
    "Svg",
    "Psd",
    "LinearAnimation",
    "KeyedObject",
    "KeyedProperty",
    "KeyFrameDouble",
    "KeyFrameId",
    "CubicInterpolator",
    "CubicValueInterpolator",
    "ElasticInterpolator",
    "StateMachine",
    "StateMachineNumber",
    "StateMachineBool",
    "StateMachineTrigger",
    "StateMachineLayer",
    "EntryState",
    "AnyState",
    "ExitState",
    "AnimationState",
    "BlendState1DInput",
    "BlendAnimation1D",
    "BlendStateDirect",
    "BlendAnimationDirect",
    "StateTransition",
    "TransitionBoolCondition",
    "TransitionNumberCondition",
    "TransitionTriggerCondition",
    "StateMachineListener",
    "ListenerInputType",
    "ListenerInputTypeKeyboard",
    "KeyboardInput",
    "ListenerInputTypeGamepad",
    "GamepadInput",
    "ListenerInputTypeEvent",
    "ListenerBoolChange",
    "ListenerNumberChange",
    "ListenerTriggerChange",
    "ListenerAlignTarget",
    "ListenerFireEvent",
    "RootBone",
    "Bone",
    "Skin",
    "Tendon",
    "Weight",
    "IKConstraint",
    "DistanceConstraint",
    "TransformConstraint",
    "TranslationConstraint",
    "ScaleConstraint",
    "RotationConstraint",
    "FollowPathConstraint",
    "Mesh",
    "MeshVertex",
    "Joystick",
    "NestedLinearAnimation",
    "NestedStateMachine",
    "Event",
    "OpenUrlEvent",
    "AudioEvent",
    "AudioAsset",
    "BlobAsset",
    "KeyFrameCallback",
    "CustomPropertyNumber",
    "CustomPropertyString",
    "CustomPropertyBoolean",
    "CustomPropertyColor",
    "CustomPropertyTrigger",
    "CustomPropertyEnum",
    "FocusData",
    "LayoutComponent",
    "LayoutComponentStyle",
    "LayoutSizingStyle",
    "LayoutNodeStyle",
    "LayoutParticipant",
    "NestedArtboardLayout",
    "NestedArtboardLeaf",
    "ArtboardComponentList",
    "ArtboardComponentListOverride",
    "ArtboardListMapRule",
    "ForegroundLayoutDrawable",
    "ListPath",
    "ScrollConstraint",
    "ScrollBarConstraint",
    "ScrollPhysics",
    "ClampedScrollPhysics",
    "ElasticScrollPhysics",
    "DraggableConstraint",
    "GridTrack",
    "GridItemPlacement",
    "KeyFrameUint",
    "ViewModel",
    "ViewModelInstance",
    "ViewModelPropertyNumber",
    "ViewModelPropertyString",
    "ViewModelPropertyBoolean",
    "ViewModelPropertyColor",
    "ViewModelPropertyTrigger",
    "ViewModelPropertyEnum",
    "ViewModelPropertyEnumCustom",
    "ViewModelPropertyList",
    "ViewModelPropertyViewModel",
    "ViewModelPropertyArtboard",
    "ViewModelPropertyAssetImage",
    "ViewModelPropertyAssetFont",
    "ViewModelPropertyAssetBlob",
    "ViewModelPropertySymbolListIndex",
    "ViewModelInstanceNumber",
    "ViewModelInstanceString",
    "ViewModelInstanceBoolean",
    "ViewModelInstanceColor",
    "ViewModelInstanceTrigger",
    "ViewModelInstanceEnum",
    "ViewModelInstanceList",
    "ViewModelInstanceListItem",
    "ViewModelInstanceViewModel",
    "ViewModelInstanceArtboard",
    "ViewModelInstanceAssetImage",
    "ViewModelInstanceAssetFont",
    "ViewModelInstanceAssetBlob",
    "ViewModelInstanceSymbolListIndex",
    "DataEnum",
    "DataEnumCustom",
    "DataEnumValue",
    "DataBind",
    "DataBindContext",
    "DataBindPath",
    "CustomPropertyGroup",
    "CustomPropertyNumber",
    "CustomPropertyString",
    "CustomPropertyBoolean",
    "CustomPropertyColor",
    "CustomPropertyTrigger",
    "CustomPropertyEnum",
    "DataConverterStringPad",
    "DataConverterStringTrim",
    "DataConverterToString",
    "DataConverterStringRemoveZeros",
    "DataConverterStringTemplate",
    "DataConverterRounder",
    "DataConverterOperation",
    "DataConverterOperationValue",
    "DataConverterRangeMapper",
    "DataConverterInterpolator",
    "DataConverterFormula",
    "DataConverterToNumber",
    "DataConverterBooleanNegate",
    "DataConverterNumberToList",
    "DataConverterListToLength",
    "DataConverterTrigger",
    "DataConverterGroup",
    "DataConverterGroupItem",
    "StringTemplateArgument",
    "StringTemplateArgumentString",
    "StringTemplateArgumentNumber",
    "FormulaToken",
    "FormulaTokenArgumentSeparator",
    "FormulaTokenParenthesis",
    "FormulaTokenParenthesisClose",
    "FormulaTokenOperation",
    "FormulaTokenFunction",
    "FormulaTokenValue",
    "FormulaTokenParenthesisOpen",
    "FormulaTokenInput",
    "BindableProperty",
    "BindablePropertyString",
    "BindablePropertyBoolean",
    "BindablePropertyNumber",
    "BindablePropertyEnum",
    "BindablePropertyColor",
    "BindablePropertyTrigger",
    "BindablePropertyInteger",
    "BindablePropertyAsset",
    "BindablePropertyList",
    "BindablePropertyId",
    "BindablePropertyArtboard",
    "BindablePropertyViewModel",
    "ListenerInputTypeViewModel",
    "ListenerViewModelChange",
    "TransitionViewModelCondition",
    "TransitionPropertyViewModelComparator",
    "TransitionValueBooleanComparator",
    "TransitionValueColorComparator",
    "TransitionValueNumberComparator",
    "TransitionValueEnumComparator",
    "TransitionValueStringComparator",
    "TransitionValueTriggerComparator",
    "TransitionValueAssetComparator",
    "TransitionValueArtboardComparator",
    "SemanticData",
    "ListenerInputTypeSemantic",
    "SemanticInput",
    "FocusActionTarget",
    "FocusActionTraversal",
    "FocusActionClear",
    "TransitionFocusCondition",
    "TransitionPropertyComponentComparator",
];

pub fn authored_type(name: &str) -> bool {
    KNOWN_TYPES.contains(&name)
}

pub fn parse_project_rml(project: &Path) -> ParsedScene {
    let mut files = Vec::new();
    collect_rml(&project.join("scene"), &mut files);
    files.sort();
    let mut scene = ParsedScene {
        roots: Vec::new(),
        diagnostics: Vec::new(),
    };
    if files.is_empty() {
        scene.diagnostics.push(Diagnostic::error(
            "scene.missing",
            project.join("scene").display().to_string(),
            1,
            1,
            "project has no scene/*.rml files",
        ));
        return scene;
    }
    for file in files {
        parse_file(&file, &mut scene);
    }
    scene
}

fn collect_rml(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rml(&path, out);
        } else if path.extension().and_then(|s| s.to_str()) == Some("rml") {
            out.push(path);
        }
    }
}

fn parse_file(path: &Path, scene: &mut ParsedScene) {
    let file = path.display().to_string();
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) => {
            scene.diagnostics.push(Diagnostic::error(
                "rml.read",
                file,
                1,
                1,
                err.to_string(),
            ));
            return;
        }
    };
    let mut reader = Reader::from_str(&text);
    reader.config_mut().trim_text(true);
    let mut stack: Vec<RmlNode> = Vec::new();
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let node = node_from_event(&reader, &text, &file, e.name().as_ref(), e.attributes(), scene);
                stack.push(node);
            }
            Ok(Event::Empty(e)) => {
                let node = node_from_event(&reader, &text, &file, e.name().as_ref(), e.attributes(), scene);
                push_node(&mut stack, node, scene);
            }
            Ok(Event::End(_)) => {
                if let Some(node) = stack.pop() {
                    push_node(&mut stack, node, scene);
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(err) => {
                let pos = reader.buffer_position() as usize;
                let (line, column) = line_col(&text, pos);
                scene.diagnostics.push(Diagnostic::error(
                    "rml.xml",
                    file.clone(),
                    line,
                    column,
                    err.to_string(),
                ));
                break;
            }
        }
        buf.clear();
    }
    if !stack.is_empty() {
        scene.diagnostics.push(Diagnostic::error(
            "rml.unclosed",
            file,
            1,
            1,
            "unclosed RML element",
        ));
    }
}

fn node_from_event<'a, I>(
    reader: &Reader<&[u8]>,
    text: &str,
    file: &str,
    name_bytes: &[u8],
    attributes: I,
    scene: &mut ParsedScene,
) -> RmlNode
where
    I: Iterator<Item = Result<quick_xml::events::attributes::Attribute<'a>, quick_xml::events::attributes::AttrError>>,
{
    let name = String::from_utf8_lossy(name_bytes).into_owned();
    let pos = reader.buffer_position() as usize;
    let (line, column) = line_col(text, pos);
    if !KNOWN_TYPES.contains(&name.as_str()) {
        scene.diagnostics.push(Diagnostic::warning(
            "rml.unknown_type",
            file,
            line,
            column,
            format!("unknown RML type {name} is preserved as a warning"),
        ));
    }
    let mut attrs = BTreeMap::new();
    for attr in attributes.flatten() {
        let key = String::from_utf8_lossy(attr.key.as_ref()).into_owned();
        let value = attr
            .unescape_value()
            .map(|v| v.into_owned())
            .unwrap_or_default();
        if !known_attr(&name, &key) {
            scene.diagnostics.push(Diagnostic::warning(
                "rml.unknown_attr",
                file,
                line,
                column,
                format!("unknown attribute {key} on {name} is not dropped silently"),
            ));
        }
        attrs.insert(key, value);
    }
    RmlNode {
        name,
        attrs,
        children: Vec::new(),
        file: file.to_string(),
        line,
        column,
    }
}

fn known_attr(ty: &str, key: &str) -> bool {
    if matches!(key, "id" | "name") && ty != "Rive" {
        return true;
    }
    matches!(
        (ty, key),
        ("Rive", "version" | "kind")
            | ("Artboard", "width" | "height" | "originX" | "originY" | "defaultStateMachine" | "style" | "clip" | "fractionalWidth" | "fractionalHeight" | "viewModel")
            | (
                "Shape" | "Node" | "Group" | "Solo" | "Image" | "Text" | "NestedArtboard" | "TextInput",
                "x" | "y" | "rotation" | "scaleX" | "scaleY" | "opacity"
            )
            | (
                "Rectangle" | "Ellipse" | "Triangle",
                "width" | "height" | "originX" | "originY" | "cornerRadius"
            )
            | ("Polygon" | "Star", "width" | "height" | "originX" | "originY" | "points" | "cornerRadius" | "innerRadius")
            | ("PointsPath", "isClosed")
            | ("StraightVertex", "x" | "y" | "radius")
            | ("CubicDetachedVertex", "x" | "y" | "inRotation" | "inDistance" | "outRotation" | "outDistance")
            | ("CubicAsymmetricVertex", "x" | "y" | "rotation" | "inDistance" | "outDistance")
            | ("Fill", "fillRule" | "blendMode" | "isVisible" | "additiveAmount")
            | ("Stroke", "thickness" | "cap" | "join" | "position" | "blendMode" | "isVisible" | "additiveAmount")
            | ("SolidColor", "colorValue" | "color")
            | ("LinearGradient" | "RadialGradient" | "AngularGradient", "startX" | "startY" | "endX" | "endY" | "opacity")
            | ("GradientStop", "colorValue" | "color" | "position")
            | ("PaintImage", "asset" | "artboard")
            | ("ClippingShape", "source" | "fillRule" | "isVisible")
            | ("TrimPath", "start" | "end" | "offset" | "mode")
            | ("DashPath", "offset")
            | ("Dash", "length")
            | ("Feather", "strength" | "offsetX" | "offsetY" | "inner" | "space")
            | ("BitmapCache", "resolution" | "cacheFlags")
            | ("LayerMask", "source" | "maskFlags" | "resolution")
            | ("TargetEffect", "target")
            | ("DrawRules", "target")
            | ("DrawTarget", "target" | "placement")
            | ("KeyFrameId", "frame" | "value")
            | ("KeyFrameCallback", "frame")
            | ("NestedArtboard", "artboard" | "width" | "height" | "isStateful")
            | ("Image", "asset" | "originX" | "originY" | "embed")
            | ("NSlicer", "asset")
            | ("Axis", "offset" | "normalized" | "axis")
            | ("Text", "width" | "height" | "originX" | "originY" | "align" | "convert" | "direction" | "language")
            | ("TextStylePaint", "embed")
            | ("TextValueRun", "text" | "style" | "language")
            | ("TextStylePaint", "font" | "fontSize" | "language")
            | ("TextModifierGroup", "opacity" | "x" | "y")
            | ("TextModifierRange", "modifyFrom" | "modifyTo" | "strength")
            | ("TextFollowPathModifier", "target" | "start" | "end" | "strength")
            | ("TextInput", "text" | "width" | "height" | "font" | "fontSize")
            | ("Svg" | "Psd", "asset" | "x" | "y")
            | ("Solo", "active")
            | ("LinearAnimation", "fps" | "duration" | "speed" | "loop" | "workStart" | "workEnd" | "enableWorkArea")
            | ("KeyedObject", "object")
            | ("KeyedProperty", "property")
            | ("KeyFrameDouble", "frame" | "value" | "interpolation" | "interpolator")
            | ("KeyFrameUint", "frame" | "value" | "interpolation" | "interpolator")
            | ("CubicInterpolator" | "CubicValueInterpolator", "x1" | "y1" | "x2" | "y2")
            | ("ElasticInterpolator", "easing" | "amplitude" | "period")
            | ("StateMachineNumber" | "StateMachineBool", "value")
            | ("AnimationState", "animation")
            | ("BlendState1DInput", "input")
            | ("BlendAnimation1D", "animation" | "value")
            | ("BlendAnimationDirect", "animation" | "input" | "mix")
            | ("StateTransition", "to" | "duration" | "exitTime" | "durationIsPercentage" | "exitTimeIsPercentage" | "interpolator")
            | ("TransitionBoolCondition" | "TransitionTriggerCondition", "input" | "value")
            | ("TransitionNumberCondition", "input" | "op" | "value")
            | ("StateMachineListener", "target" | "listener" | "key" | "phase" | "kind" | "index" | "event")
            | ("ListenerBoolChange" | "ListenerNumberChange" | "ListenerTriggerChange", "input" | "value")
            | ("ListenerAlignTarget", "target" | "preserveOffset")
            | ("ListenerFireEvent" | "ListenerInputTypeEvent", "event")
            | ("RootBone", "x" | "y" | "length" | "rotation")
            | ("Bone", "length" | "rotation")
            | ("Tendon", "bone")
            | ("Weight", "weights" | "bones")
            | ("IKConstraint", "target" | "strength" | "parentBoneCount" | "invert")
            | ("DistanceConstraint", "target" | "strength" | "distance")
            | ("TransformConstraint" | "TranslationConstraint" | "ScaleConstraint" | "RotationConstraint", "target" | "strength")
            | ("FollowPathConstraint", "target" | "strength" | "distance" | "orient")
            | ("Mesh", "triangles")
            | ("MeshVertex", "x" | "y" | "u" | "v")
            | ("Joystick", "x" | "y" | "width" | "height" | "originX" | "originY" | "xAnimation" | "yAnimation" | "handleSource")
            | ("NestedLinearAnimation", "animation" | "artboard" | "mix")
            | ("NestedStateMachine", "animation" | "artboard")
            | ("FocusData", "canFocus" | "canTouch" | "canTraverse" | "edgeBehavior")
            | (
                "SemanticData",
                "role"
                    | "label"
                    | "value"
                    | "hint"
                    | "headingLevel"
                    | "target"
                    | "expandable"
                    | "selectable"
                    | "checkable"
                    | "toggleable"
                    | "requirable"
                    | "enablable"
                    | "focusable"
                    | "expanded"
                    | "selected"
                    | "checked"
                    | "toggled"
                    | "required"
                    | "disabled"
                    | "focused"
                    | "hidden"
                    | "liveRegion"
                    | "readOnly"
                    | "modal"
                    | "obscured"
                    | "multiline"
            )
            | ("FocusActionTarget", "target")
            | ("FocusActionTraversal", "traversalKind")
            | ("SemanticInput", "actionType")
            | ("TransitionFocusCondition", "opValue" | "op")
            | ("TransitionPropertyComponentComparator", "object" | "objectId")
            | (
                "LayoutComponent",
                "style" | "clip" | "width" | "height" | "fractionalWidth" | "fractionalHeight" | "x" | "y"
            )
            | (
                "LayoutComponentStyle",
                "layoutType"
                    | "flexDirection"
                    | "flexWrap"
                    | "direction"
                    | "layoutAlignment"
                    | "padding"
                    | "paddingUnits"
                    | "paddingLeft"
                    | "paddingRight"
                    | "paddingTop"
                    | "paddingBottom"
                    | "paddingLeftUnits"
                    | "paddingRightUnits"
                    | "paddingTopUnits"
                    | "paddingBottomUnits"
                    | "marginLeft"
                    | "marginRight"
                    | "marginTop"
                    | "marginBottom"
                    | "marginLeftUnits"
                    | "marginRightUnits"
                    | "marginTopUnits"
                    | "marginBottomUnits"
                    | "gap"
                    | "gapUnits"
                    | "gapHorizontal"
                    | "gapVertical"
                    | "gapHorizontalUnits"
                    | "gapVerticalUnits"
                    | "borderLeft"
                    | "borderRight"
                    | "borderTop"
                    | "borderBottom"
                    | "borderLeftUnits"
                    | "borderRightUnits"
                    | "borderTopUnits"
                    | "borderBottomUnits"
                    | "positionType"
                    | "positionLeft"
                    | "positionRight"
                    | "positionTop"
                    | "positionBottom"
                    | "positionLeftUnits"
                    | "positionRightUnits"
                    | "positionTopUnits"
                    | "positionBottomUnits"
                    | "cornerRadius"
                    | "cornerRadiusTL"
                    | "cornerRadiusTR"
                    | "cornerRadiusBL"
                    | "cornerRadiusBR"
                    | "animationStyle"
                    | "interpolation"
                    | "interpolationTime"
                    | "interpolator"
                    | "layoutWidthScaleType"
                    | "layoutHeightScaleType"
                    | "widthUnits"
                    | "heightUnits"
                    | "minWidth"
                    | "maxWidth"
                    | "minHeight"
                    | "maxHeight"
                    | "minWidthUnits"
                    | "maxWidthUnits"
                    | "minHeightUnits"
                    | "maxHeightUnits"
                    | "hugUnbounded"
            )
            | (
                "LayoutSizingStyle" | "LayoutNodeStyle" | "LayoutParticipant",
                "layoutWidthScaleType"
                    | "layoutHeightScaleType"
                    | "widthUnits"
                    | "heightUnits"
                    | "minWidth"
                    | "maxWidth"
                    | "minHeight"
                    | "maxHeight"
                    | "minWidthUnits"
                    | "maxWidthUnits"
                    | "minHeightUnits"
                    | "maxHeightUnits"
                    | "hugUnbounded"
                    | "width"
                    | "height"
                    | "fractionalWidth"
                    | "fractionalHeight"
            )
            | (
                "NestedArtboardLayout" | "NestedArtboardLeaf",
                "artboard"
                    | "x"
                    | "y"
                    | "width"
                    | "height"
                    | "isStateful"
                    | "instanceWidth"
                    | "instanceHeight"
                    | "instanceWidthScaleType"
                    | "instanceHeightScaleType"
                    | "fit"
                    | "fitToLayoutParent"
                    | "alignmentX"
                    | "alignmentY"
            )
            | ("ArtboardComponentList" | "ListPath", "listSource" | "x" | "y")
            | (
                "ArtboardComponentListOverride",
                "artboard"
                    | "viewModel"
                    | "instanceWidth"
                    | "instanceHeight"
                    | "instanceWidthUnits"
                    | "instanceHeightUnits"
                    | "instanceWidthScaleType"
                    | "instanceHeightScaleType"
            )
            | ("ArtboardListMapRule", "artboard" | "viewModel")
            | ("ForegroundLayoutDrawable", "x" | "y")
            | (
                "ScrollConstraint",
                "scrollOffsetX"
                    | "scrollOffsetY"
                    | "scrollPercentX"
                    | "scrollPercentY"
                    | "snap"
                    | "physics"
                    | "physicsType"
                    | "virtualize"
                    | "infinite"
                    | "interactive"
            )
            | ("ScrollBarConstraint", "scrollConstraint" | "autoSize")
            | ("ElasticScrollPhysics", "friction" | "speedMultiplier" | "elasticFactor")
            | ("DraggableConstraint", "direction")
            | ("GridTrack", "collection" | "trackValue" | "trackMaxValue" | "trackType" | "trackMaxType")
            | ("GridItemPlacement", "gridColumn" | "gridRow" | "gridColumnSpan" | "gridRowSpan")
            | ("AudioAsset", "asset" | "volume" | "embed")
            | ("BlobAsset", "asset" | "embed")
            | ("AudioEvent", "asset")
            | ("OpenUrlEvent", "url" | "target")
            | ("ViewModel", "viewModelType")
            | ("ViewModelInstance" | "ViewModelPropertyViewModel" | "ViewModelInstanceListItem" | "DataConverterNumberToList", "viewModel")
            | ("ViewModelInstanceListItem", "viewModelInstance")
            | ("ViewModelPropertyEnumCustom" | "CustomPropertyEnum", "enum")
            | (
                "ViewModelPropertyNumber"
                    | "ViewModelPropertyString"
                    | "ViewModelPropertyBoolean"
                    | "ViewModelPropertyColor"
                    | "ViewModelPropertyTrigger"
                    | "ViewModelPropertyEnum"
                    | "ViewModelPropertyEnumCustom"
                    | "ViewModelPropertyList"
                    | "ViewModelPropertyViewModel"
                    | "ViewModelPropertyArtboard"
                    | "ViewModelPropertyAssetImage"
                    | "ViewModelPropertyAssetFont"
                    | "ViewModelPropertyAssetBlob"
                    | "ViewModelPropertySymbolListIndex",
                "componentProps"
            )
            | (
                "ViewModelInstanceNumber"
                    | "ViewModelInstanceString"
                    | "ViewModelInstanceBoolean"
                    | "ViewModelInstanceColor"
                    | "ViewModelInstanceEnum"
                    | "ViewModelInstanceViewModel"
                    | "ViewModelInstanceArtboard"
                    | "ViewModelInstanceAssetImage"
                    | "ViewModelInstanceAssetFont"
                    | "ViewModelInstanceAssetBlob"
                    | "ViewModelInstanceSymbolListIndex"
                    | "CustomPropertyNumber"
                    | "CustomPropertyString"
                    | "CustomPropertyBoolean"
                    | "CustomPropertyColor"
                    | "CustomPropertyTrigger"
                    | "CustomPropertyEnum"
                    | "StringTemplateArgument"
                    | "StringTemplateArgumentString"
                    | "StringTemplateArgumentNumber"
                    | "BindableProperty"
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
                    | "BindablePropertyViewModel",
                "propertyValue" | "value"
            )
            | ("DataEnumValue", "key" | "value")
            | ("DataBind" | "DataBindContext", "property" | "path" | "converter" | "direction" | "prefer" | "once" | "relative")
            | ("DataBindPath", "path" | "isRelative")
            | ("DataConverterStringPad", "length" | "text" | "padType")
            | ("DataConverterStringTrim", "trimType")
            | ("DataConverterToString", "decimals" | "colorFormat")
            | ("DataConverterRounder", "decimals")
            | ("DataConverterOperation" | "FormulaTokenOperation", "operationType")
            | ("DataConverterOperationValue" | "FormulaTokenValue", "operationValue")
            | ("DataConverterRangeMapper", "minInput" | "maxInput" | "minOutput" | "maxOutput" | "clamp" | "reverse" | "modulo" | "interpolator")
            | ("DataConverterInterpolator", "duration" | "interpolator")
            | ("DataConverterFormula", "randomMode")
            | ("FormulaTokenFunction", "functionType")
            | ("DataConverterGroupItem", "converter")
            | ("ListenerInputTypeViewModel", "path")
            | ("ListenerViewModelChange", "value")
            | ("TransitionViewModelCondition", "opValue" | "op")
            | (
                "TransitionValueBooleanComparator"
                    | "TransitionValueColorComparator"
                    | "TransitionValueNumberComparator"
                    | "TransitionValueEnumComparator"
                    | "TransitionValueStringComparator",
                "value"
            )
    )
}

fn push_node(stack: &mut [RmlNode], node: RmlNode, scene: &mut ParsedScene) {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
    } else if node.name == "Rive" {
        scene.roots.extend(node.children);
        if node.attrs.get("version").map(String::as_str) != Some("1") {
            scene.diagnostics.push(Diagnostic::error(
                "rml.version",
                node.file,
                node.line,
                node.column,
                "Rive root requires version=\"1\"",
            ));
        }
    } else {
        scene.roots.push(node);
    }
}

fn line_col(text: &str, offset: usize) -> (u32, u32) {
    let offset = offset.min(text.len());
    let mut line = 1u32;
    let mut column = 1u32;
    for b in text[..offset].bytes() {
        if b == b'\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    (line, column)
}
