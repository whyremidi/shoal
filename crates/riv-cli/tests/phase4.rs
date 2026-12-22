use riv_format::read_riv;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_shoal"))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn contract_path() -> PathBuf {
    repo_root().join("docs/interfaces/phase-4.md")
}

fn contract() -> String {
    let path = contract_path();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shoal-phase4-{label}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn section<'a>(doc: &'a str, heading: &str) -> &'a str {
    let start = doc
        .find(heading)
        .unwrap_or_else(|| panic!("missing heading {heading}"));
    let rest = &doc[start + heading.len()..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    &rest[..end]
}

fn json_block_after(doc: &str, heading: &str) -> serde_json::Value {
    let body = section(doc, heading);
    let fence = body
        .find("```json")
        .unwrap_or_else(|| panic!("missing JSON sample under {heading}"));
    let after = &body[fence + "```json".len()..];
    let end = after.find("```").expect("unterminated JSON sample");
    serde_json::from_str(after[..end].trim()).unwrap_or_else(|e| panic!("{heading} JSON: {e}"))
}

fn schema_type_rows(doc: &str) -> HashMap<String, u64> {
    let body = section(doc, "## Schema rows");
    let mut rows = HashMap::new();
    let mut in_table = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("| Type | type_key |") {
            in_table = true;
            continue;
        }
        if in_table && trimmed.starts_with("| ---") {
            continue;
        }
        if in_table {
            if !trimmed.starts_with('|') {
                break;
            }
            let cells: Vec<&str> = trimmed
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            assert_eq!(cells.len(), 2, "{trimmed}");
            let name = cells[0].trim_matches('`').to_string();
            let key: u64 = cells[1].parse().unwrap_or_else(|_| panic!("{trimmed}"));
            assert!(
                rows.insert(name.clone(), key).is_none(),
                "duplicate schema row {name}"
            );
        }
    }
    assert!(!rows.is_empty(), "schema type table is empty");
    rows
}

fn schema_property_rows(doc: &str) -> Vec<(String, String, u64, String)> {
    let body = section(doc, "## Schema rows");
    let mut rows = Vec::new();
    let mut in_table = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("| Type | Property | key | kind |") {
            in_table = true;
            continue;
        }
        if in_table && trimmed.starts_with("| ---") {
            continue;
        }
        if in_table {
            if !trimmed.starts_with('|') {
                break;
            }
            let cells: Vec<&str> = trimmed
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            assert_eq!(cells.len(), 4, "{trimmed}");
            let key: u64 = cells[2].parse().unwrap_or_else(|_| panic!("{trimmed}"));
            rows.push((
                cells[0].trim_matches('`').to_string(),
                cells[1].trim_matches('`').to_string(),
                key,
                cells[3].to_string(),
            ));
        }
    }
    assert!(!rows.is_empty(), "schema property table is empty");
    rows
}

fn backtick_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('`') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('`') else {
            break;
        };
        let name = &rest[..end];
        if name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            && name.chars().all(|c| c.is_ascii_alphanumeric())
        {
            names.push(name.to_string());
        }
        rest = &rest[end + 1..];
    }
    names
}

fn walk(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(path);
            }
        }
    }
    out
}

const REQUIRED_SCHEMA_ROWS: &[(&str, u64)] = &[
    ("LayoutComponent", 409),
    ("LayoutComponentStyle", 420),
    ("LayoutSizingStyle", 1056),
    ("LayoutNodeStyle", 1057),
    ("LayoutParticipant", 1066),
    ("NestedArtboardLayout", 452),
    ("NestedArtboardLeaf", 451),
    ("ArtboardComponentList", 559),
    ("ArtboardComponentListOverride", 606),
    ("ArtboardListMapRule", 648),
    ("ForegroundLayoutDrawable", 513),
    ("ListPath", 619),
    ("ScrollConstraint", 521),
    ("ScrollBarConstraint", 522),
    ("ScrollPhysics", 523),
    ("ClampedScrollPhysics", 524),
    ("ElasticScrollPhysics", 525),
    ("DraggableConstraint", 520),
    ("ViewModel", 435),
    ("ViewModelInstance", 437),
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
    ("ViewModelInstanceNumber", 442),
    ("ViewModelInstanceString", 433),
    ("ViewModelInstanceBoolean", 449),
    ("ViewModelInstanceColor", 426),
    ("ViewModelInstanceTrigger", 501),
    ("ViewModelInstanceEnum", 432),
    ("ViewModelInstanceList", 441),
    ("ViewModelInstanceListItem", 427),
    ("ViewModelInstanceViewModel", 444),
    ("ViewModelInstanceArtboard", 599),
    ("ViewModelInstanceAssetImage", 587),
    ("ViewModelInstanceAssetFont", 1035),
    ("ViewModelInstanceAssetBlob", 1044),
    ("ViewModelInstanceSymbolListIndex", 566),
    ("DataEnum", 510),
    ("DataEnumCustom", 438),
    ("DataEnumValue", 445),
    ("DataBind", 446),
    ("DataBindContext", 447),
    ("DataBindPath", 643),
    ("CustomPropertyGroup", 548),
    ("CustomPropertyNumber", 127),
    ("CustomPropertyString", 130),
    ("CustomPropertyBoolean", 129),
    ("CustomPropertyColor", 592),
    ("CustomPropertyTrigger", 613),
    ("CustomPropertyEnum", 616),
    ("DataConverterStringPad", 530),
    ("DataConverterStringTrim", 532),
    ("DataConverterToString", 490),
    ("DataConverterStringRemoveZeros", 531),
    ("DataConverterStringTemplate", 177),
    ("DataConverterRounder", 489),
    ("DataConverterOperation", 516),
    ("DataConverterOperationValue", 500),
    ("DataConverterRangeMapper", 519),
    ("DataConverterInterpolator", 534),
    ("DataConverterFormula", 536),
    ("DataConverterToNumber", 617),
    ("DataConverterBooleanNegate", 535),
    ("DataConverterNumberToList", 568),
    ("DataConverterListToLength", 591),
    ("DataConverterTrigger", 504),
    ("DataConverterGroup", 499),
    ("DataConverterGroupItem", 498),
    ("StringTemplateArgument", 156),
    ("StringTemplateArgumentString", 157),
    ("StringTemplateArgumentNumber", 176),
    ("FormulaToken", 537),
    ("FormulaTokenArgumentSeparator", 538),
    ("FormulaTokenParenthesis", 539),
    ("FormulaTokenParenthesisClose", 540),
    ("FormulaTokenOperation", 541),
    ("FormulaTokenFunction", 542),
    ("FormulaTokenValue", 543),
    ("FormulaTokenParenthesisOpen", 544),
    ("FormulaTokenInput", 545),
    ("BindableProperty", 9),
    ("BindablePropertyString", 471),
    ("BindablePropertyBoolean", 472),
    ("BindablePropertyNumber", 473),
    ("BindablePropertyEnum", 474),
    ("BindablePropertyColor", 475),
    ("BindablePropertyTrigger", 503),
    ("BindablePropertyInteger", 567),
    ("BindablePropertyAsset", 588),
    ("BindablePropertyList", 590),
    ("BindablePropertyId", 596),
    ("BindablePropertyArtboard", 597),
    ("BindablePropertyViewModel", 662),
    ("ListenerInputTypeViewModel", 660),
    ("ListenerViewModelChange", 487),
    ("TransitionViewModelCondition", 482),
    ("TransitionPropertyViewModelComparator", 479),
    ("TransitionValueBooleanComparator", 481),
    ("TransitionValueColorComparator", 483),
    ("TransitionValueNumberComparator", 484),
    ("TransitionValueEnumComparator", 485),
    ("TransitionValueStringComparator", 486),
    ("TransitionValueTriggerComparator", 505),
    ("TransitionValueAssetComparator", 602),
    ("TransitionValueArtboardComparator", 630),
    ("TransitionPropertyComponentComparator", 667),
    ("TransitionFocusCondition", 1038),
    ("AudioAsset", 406),
    ("BlobAsset", 649),
    ("Event", 128),
    ("OpenUrlEvent", 131),
    ("AudioEvent", 407),
    ("SemanticData", 668),
    ("ListenerInputTypeSemantic", 669),
    ("SemanticInput", 670),
    ("FocusData", 653),
    ("FocusActionTarget", 652),
    ("FocusActionTraversal", 672),
    ("FocusActionClear", 1037),
];

const REQUIRED_PROPERTY_KEYS: &[(&str, &str, u64, &str)] = &[
    ("Artboard", "viewModel", 583, "id"),
    ("Artboard", "style", 494, "id"),
    ("Artboard", "clip", 196, "bool"),
    ("Artboard", "fractionalWidth", 706, "float"),
    ("Artboard", "fractionalHeight", 707, "float"),
    ("NestedArtboard", "isStateful", 1014, "bool"),
    ("NestedArtboardLayout", "isStateful", 1014, "bool"),
    ("NestedArtboardLeaf", "isStateful", 1014, "bool"),
    ("LayoutComponent", "clip", 196, "bool"),
    ("LayoutComponent", "width", 7, "float"),
    ("LayoutComponent", "height", 8, "float"),
    ("LayoutComponent", "style", 494, "id"),
    ("LayoutComponentStyle", "layoutType", 1059, "uint"),
    ("LayoutComponentStyle", "flexDirection", 598, "uint"),
    ("LayoutComponentStyle", "direction", 599, "uint"),
    ("LayoutComponentStyle", "flexWrap", 604, "uint"),
    ("LayoutComponentStyle", "layoutAlignment", 632, "uint"),
    ("LayoutComponentStyle", "paddingLeft", 512, "float"),
    ("LayoutComponentStyle", "gapHorizontal", 498, "float"),
    ("LayoutComponentStyle", "gapVertical", 499, "float"),
    ("LayoutComponentStyle", "positionType", 597, "uint"),
    ("LayoutComponentStyle", "interpolator", 591, "id"),
    ("LayoutSizingStyle", "layoutWidthScaleType", 655, "uint"),
    ("LayoutSizingStyle", "layoutHeightScaleType", 656, "uint"),
    ("ScrollConstraint", "scrollOffsetX", 759, "float"),
    ("ScrollConstraint", "scrollOffsetY", 760, "float"),
    ("ViewModel", "name", 557, "string"),
    ("ViewModel", "viewModelType", 981, "uint"),
    ("ViewModelPropertyNumber", "componentProps", 957, "uint"),
    ("StringTemplateArgument", "name", 481, "string"),
    (
        "StringTemplateArgumentString",
        "propertyValue",
        482,
        "string",
    ),
    (
        "StringTemplateArgumentNumber",
        "propertyValue",
        483,
        "float",
    ),
    ("FormulaTokenValue", "operationValue", 777, "float"),
    ("FormulaTokenOperation", "operationType", 775, "uint"),
    ("FormulaTokenFunction", "functionType", 776, "uint"),
    ("DataConverterFormula", "randomMode", 887, "uint"),
    ("TransitionViewModelCondition", "opValue", 650, "uint"),
    ("TransitionValueNumberComparator", "value", 652, "float"),
    (
        "TransitionPropertyComponentComparator",
        "objectId",
        977,
        "id",
    ),
    ("BindablePropertyNumber", "propertyValue", 636, "float"),
    ("ViewModelInstance", "viewModel", 566, "id"),
    ("ViewModelInstanceNumber", "propertyValue", 575, "float"),
    ("ViewModelInstanceString", "propertyValue", 561, "string"),
    ("ViewModelInstanceBoolean", "propertyValue", 593, "bool"),
    ("ViewModelInstanceColor", "propertyValue", 555, "color"),
    ("DataBind", "property", 586, "uint"),
    ("DataBind", "flags", 587, "uint"),
    ("DataBind", "converter", 660, "id"),
    ("DataBindContext", "path", 588, "bytes"),
    ("AudioAsset", "volume", 530, "float"),
    ("AudioEvent", "asset", 408, "id"),
    ("OpenUrlEvent", "url", 248, "string"),
    ("SemanticData", "role", 982, "uint"),
    ("SemanticData", "label", 983, "string"),
    ("SemanticData", "value", 984, "string"),
    ("SemanticData", "hint", 985, "string"),
    ("FocusData", "canFocus", 953, "bool"),
    ("FocusData", "canTouch", 954, "bool"),
    ("FocusData", "canTraverse", 955, "bool"),
    ("FocusData", "edgeBehavior", 956, "uint"),
    ("SemanticInput", "actionType", 1010, "uint"),
];

#[test]
fn phase4_contract_exists_and_names_layout_data_audio_events_focus_and_semantics() {
    let path = contract_path();
    assert!(path.is_file(), "missing {}", path.display());
    let doc = contract();
    for heading in [
        "### Layout",
        "### Data binding",
        "### Audio and events",
        "### Accessibility and focus",
        "## Schema rows",
        "## `data-dump`",
        "## `semantics`",
        "## `render-audio`",
        "## `drive`",
    ] {
        assert!(doc.contains(heading), "contract missing {heading}");
    }
    for name in [
        "layout",
        "data binding",
        "audio",
        "event",
        "focus",
        "semantics",
    ] {
        assert!(
            doc.to_ascii_lowercase().contains(name),
            "contract does not name {name}"
        );
    }
    let layout = section(&doc, "### Layout");
    assert!(layout.contains("LayoutComponent"));
    assert!(layout.contains("ScrollConstraint"));
    let data = section(&doc, "### Data binding");
    assert!(data.contains("ViewModel"));
    assert!(data.contains("DataBind"));
    let audio = section(&doc, "### Audio and events");
    assert!(audio.contains("AudioAsset"));
    assert!(audio.contains("OpenUrlEvent"));
    assert!(audio.contains("AudioEvent"));
    let a11y = section(&doc, "### Accessibility and focus");
    assert!(a11y.contains("SemanticData"));
    assert!(a11y.contains("FocusData"));
    assert!(
        doc.contains("does not add `data-dump`, `semantics`, or `render-audio`"),
        "contract should freeze JSON without claiming those CLI commands exist yet"
    );
}

#[test]
fn phase4_schema_rows_and_type_keys_are_listed() {
    let doc = contract();
    let schema = section(&doc, "## `schema`");
    assert!(schema.contains("result.types"));
    assert!(schema.contains("type_key"));
    assert!(schema.contains("\"name\", \"key\", \"kind\", \"animatable\", \"bindable\""));

    let rows = schema_type_rows(&doc);
    for (name, key) in REQUIRED_SCHEMA_ROWS {
        let got = rows
            .get(*name)
            .unwrap_or_else(|| panic!("schema row missing {name}"));
        assert_eq!(*got, *key, "{name} type_key");
    }

    for heading in [
        "### Layout",
        "### Data binding",
        "### Audio and events",
        "### Accessibility and focus",
    ] {
        for name in backtick_names(section(&doc, heading)) {
            if REQUIRED_SCHEMA_ROWS
                .iter()
                .any(|(required, _)| *required == name)
                || rows.contains_key(&name)
            {
                assert!(
                    rows.contains_key(&name),
                    "{heading} names {name} without a schema row"
                );
            }
        }
    }

    let properties = schema_property_rows(&doc);
    for (ty, prop, key, kind) in REQUIRED_PROPERTY_KEYS {
        assert!(
            properties
                .iter()
                .any(|(t, p, k, kd)| t == ty && p == prop && k == key && kd == kind),
            "missing property key {ty}.{prop} = {key} ({kind})"
        );
    }
    assert!(doc.contains("`FocusData` stays type key 653"));
    assert!(doc.contains("`NestedArtboard` stays type key 92"));
}

#[test]
fn phase4_revised_contract_freezes_review_rows() {
    let doc = contract();
    let schema = section(&doc, "## `schema`");
    assert!(schema.contains(
        "Lookups of `Artboard`, `NestedArtboard`, and `FocusData` return the earlier row plus the Phase 4 properties named below"
    ));
    assert!(schema.contains("Every other Phase 1, Phase 2, and Phase 3 lookup stays unchanged"));
    assert!(schema.contains("| `Artboard` | Phase 1 | `style` 494, `clip` 196, `fractionalWidth` 706, `fractionalHeight` 707, `viewModel` 583 |"));
    assert!(schema.contains("| `NestedArtboard` | Phase 2 | `isStateful` 1014 |"));
    assert!(schema.contains(
        "| `FocusData` | Phase 3 | `canTouch` 954, `canTraverse` 955, `edgeBehavior` 956 |"
    ));
    assert!(schema.contains("`FocusData` keeps `canFocus` 953"));

    let data = section(&doc, "### Data binding");
    assert!(data.contains("A stateful component is a nested artboard with `isStateful` true"));
    assert!(data.contains("`componentProps` key 957"));
    assert!(data.contains("`StringTemplateArgument` 156"));
    assert!(data.contains("`StringTemplateArgumentString` 157"));
    assert!(data.contains("`StringTemplateArgumentNumber` 176"));
    for (name, key) in [
        ("FormulaToken", 537),
        ("FormulaTokenArgumentSeparator", 538),
        ("FormulaTokenParenthesis", 539),
        ("FormulaTokenParenthesisClose", 540),
        ("FormulaTokenOperation", 541),
        ("FormulaTokenFunction", 542),
        ("FormulaTokenValue", 543),
        ("FormulaTokenParenthesisOpen", 544),
        ("FormulaTokenInput", 545),
    ] {
        assert!(
            data.contains(&format!("| `{name}` | {key} |")),
            "formula token row missing {name} {key}"
        );
    }
    assert!(data
        .contains("An authored `ListenerViewModelChange` writes a typed bindable property child"));
    assert!(data.contains("`BindablePropertyNumber` 473"));
    assert!(data.contains("`TransitionPropertyViewModelComparator` 479"));
    assert!(data.contains("`TransitionValueNumberComparator` 484"));
    assert!(data.contains("`TransitionValueBooleanComparator` 481"));
    assert!(data.contains("`TransitionValueStringComparator` 486"));
    assert!(data.contains("`TransitionValueColorComparator` 483"));
    assert!(data.contains("`TransitionValueEnumComparator` 485"));
    assert!(data.contains("`TransitionValueTriggerComparator` 505"));
    assert!(data.contains("`TransitionValueAssetComparator` 602"));
    assert!(data.contains("`TransitionValueArtboardComparator` 630"));

    let a11y = section(&doc, "### Accessibility and focus");
    assert!(a11y.contains("`TransitionFocusCondition` type key 1038"));
    assert!(a11y.contains("`TransitionPropertyComponentComparator` 667"));

    let rows = schema_type_rows(&doc);
    assert_eq!(rows.get("TransitionFocusCondition"), Some(&1038));
    assert_eq!(
        rows.get("TransitionPropertyViewModelComparator"),
        Some(&479)
    );
    assert_eq!(rows.get("FormulaToken"), Some(&537));
    assert_eq!(rows.get("FormulaTokenInput"), Some(&545));
    assert_eq!(rows.get("StringTemplateArgument"), Some(&156));
    assert_eq!(rows.get("BindablePropertyNumber"), Some(&473));
}

#[test]
fn phase4_json_shapes_for_data_dump_semantics_and_render_audio_are_specified() {
    let doc = contract();

    let dump_cmd = section(&doc, "## `data-dump`");
    assert!(dump_cmd.contains("shoal data-dump <project-or-riv>"));
    assert!(dump_cmd.contains("[--artboard name]"));
    assert!(dump_cmd.contains("[--instance name]"));
    assert!(dump_cmd.contains("[--time seconds]"));
    assert!(dump_cmd.contains("`command` is `data-dump`"));
    let dump = json_block_after(&doc, "## `data-dump`");
    for field in ["artboard", "viewModel", "instance", "time", "values"] {
        assert!(dump.get(field).is_some(), "data-dump missing {field}");
    }
    let values = dump["values"].as_array().expect("data-dump values array");
    assert!(!values.is_empty());
    let types: Vec<&str> = values
        .iter()
        .map(|item| item["type"].as_str().expect("value type"))
        .collect();
    for expected in [
        "number", "string", "boolean", "color", "enum", "list", "image",
    ] {
        assert!(
            types.contains(&expected),
            "data-dump sample missing type {expected}"
        );
    }
    for item in values {
        assert!(item["path"].as_str().is_some());
        assert!(item.get("value").is_some());
    }
    for name in [
        "number",
        "string",
        "boolean",
        "color",
        "trigger",
        "enum",
        "image",
        "font",
        "blob",
        "artboard",
        "viewModel",
        "list",
    ] {
        assert!(
            dump_cmd.contains(&format!("`{name}`")),
            "data-dump type list missing {name}"
        );
    }

    let semantics_cmd = section(&doc, "## `semantics`");
    assert!(semantics_cmd.contains("shoal semantics <project-or-riv>"));
    assert!(semantics_cmd.contains("`command` is `semantics`"));
    let semantics = json_block_after(&doc, "## `semantics`");
    for field in ["artboard", "time", "root", "nodes"] {
        assert!(semantics.get(field).is_some(), "semantics missing {field}");
    }
    let nodes = semantics["nodes"]
        .as_array()
        .expect("semantics nodes array");
    assert!(!nodes.is_empty());
    let node = &nodes[0];
    for field in [
        "id",
        "parentId",
        "role",
        "label",
        "value",
        "hint",
        "headingLevel",
        "traitFlags",
        "stateFlags",
        "minX",
        "minY",
        "maxX",
        "maxY",
        "children",
    ] {
        assert!(node.get(field).is_some(), "semantics node missing {field}");
    }
    assert!(semantics_cmd.contains("expandable 1"));
    assert!(semantics_cmd.contains("focusable 64"));
    assert!(semantics_cmd.contains("multiline 8192"));

    let audio_cmd = section(&doc, "## `render-audio`");
    assert!(audio_cmd.contains("shoal render-audio <project-or-riv> --output out.wav"));
    assert!(audio_cmd.contains("[--sample-rate 48000]"));
    assert!(audio_cmd.contains("`command` is `render-audio`"));
    let audio = json_block_after(&doc, "## `render-audio`");
    for field in [
        "path",
        "sampleRate",
        "channels",
        "frames",
        "duration",
        "peak",
    ] {
        assert!(audio.get(field).is_some(), "render-audio missing {field}");
    }
    assert_eq!(audio["sampleRate"], 48000);
    assert_eq!(audio["channels"], 2);
    assert!(audio_cmd.contains("PCM 16-bit"));
}

#[test]
fn phase4_drive_shapes_for_touch_semantic_action_and_data_set_are_specified() {
    let doc = contract();
    let drive = section(&doc, "## `drive`");
    for line in [
        "touch down <id> <x> <y>",
        "touch move <id> <x> <y>",
        "touch up <id> <x> <y>",
        "touch cancel <id> <x> <y>",
        "semantic tap <id>",
        "semantic increase <id>",
        "semantic decrease <id>",
        "semantic focus <id>",
        "semantic clear",
        "data set <path> <value>",
        "data fire <path>",
    ] {
        assert!(drive.contains(line), "drive contract missing `{line}`");
    }
    assert!(drive.contains("Phase 2 and Phase 3 lines stay valid"));
    assert!(drive.contains("`path`, `width`, `height`, `hit`, `hitName`, `time`"));
    assert!(drive.contains("An unknown drive line stays exit 2"));
}

#[test]
fn earlier_phase_fixtures_still_parse() {
    let corpus = repo_root().join("testdata/corpus");
    let mut checked = 0usize;
    let mut failed = Vec::new();
    for path in walk(&corpus) {
        if path.extension().and_then(|s| s.to_str()) != Some("riv") {
            continue;
        }
        let bytes = fs::read(&path).unwrap();
        match read_riv(&bytes) {
            Ok(file) => {
                assert_eq!(file.header.major, 7, "{}", path.display());
                checked += 1;
            }
            Err(err) => failed.push(format!("{}: {err}", path.display())),
        }
    }
    assert!(checked > 20, "expected a public corpus, got {checked}");
    assert!(failed.is_empty(), "{}", failed.join("\n"));

    for root in ["examples", "fixtures"] {
        let dir = repo_root().join(root);
        for path in walk(&dir) {
            if path.file_name().and_then(|s| s.to_str()) != Some("shoal.toml") {
                continue;
            }
            let project = path.parent().unwrap();
            let verify = Command::new(bin())
                .args(["verify", project.to_str().unwrap(), "--format=json"])
                .output()
                .unwrap();
            let json: serde_json::Value =
                serde_json::from_slice(&verify.stdout).unwrap_or_else(|_| {
                    panic!(
                        "verify {} stdout: {}",
                        project.display(),
                        String::from_utf8_lossy(&verify.stdout)
                    )
                });
            assert_eq!(
                json["ok"],
                true,
                "{}: {}",
                project.display(),
                String::from_utf8_lossy(&verify.stdout)
            );
        }
    }

    let dir = temp_dir("starter");
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    let verify = Command::new(bin())
        .args(["verify", project.to_str().unwrap(), "--format=json"])
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&verify.stdout).unwrap();
    assert_eq!(json["ok"], true);
    assert_eq!(json["command"], "verify");

    let schema = Command::new(bin())
        .args(["schema", "StateMachine", "--format=json"])
        .output()
        .unwrap();
    assert!(schema.status.success());
    let schema_json: serde_json::Value = serde_json::from_slice(&schema.stdout).unwrap();
    assert_eq!(schema_json["ok"], true);
    assert_eq!(schema_json["result"]["types"][0]["name"], "StateMachine");

    let help = Command::new(bin()).arg("--help").output().unwrap();
    assert!(help.status.success());
    let text = String::from_utf8(help.stdout).unwrap();
    for later in ["data-dump", "semantics", "render-audio"] {
        assert!(
            !text
                .lines()
                .any(|line| line.trim_start().starts_with(later)),
            "Phase 4 command {later} is specified, not required to ship in this freeze:\n{text}"
        );
    }
}
