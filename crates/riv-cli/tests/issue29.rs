//! Issue 29 acceptance checks: `semantics` can read a tree from a fixture,
//! focus traversal moves with keyboard, and touch drive hits a target.
//!
//! These tests also cover authored semantics, focus actions, and reduced-motion
//! property preservation. They do not implement those features. A full
//! screen-reader product and automatic reduced-motion application stay out of
//! scope.

use riv_format::{read_riv, splash_findings, PropertyValue};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const TYPE_FOCUS_DATA: u16 = 653;
const TYPE_SEMANTIC_DATA: u16 = 668;
const TYPE_LISTENER_INPUT_SEMANTIC: u16 = 669;
const TYPE_SEMANTIC_INPUT: u16 = 670;
const TYPE_FOCUS_ACTION_TARGET: u16 = 652;
const TYPE_FOCUS_ACTION_TRAVERSAL: u16 = 672;
const TYPE_FOCUS_ACTION_CLEAR: u16 = 1037;
const TYPE_TRANSITION_FOCUS_CONDITION: u16 = 1038;
const TYPE_COMPONENT_COMPARATOR: u16 = 667;
const TYPE_VIEW_MODEL_BOOL: u16 = 448;
const TYPE_VIEW_MODEL_INSTANCE_BOOL: u16 = 449;

const PROP_SEMANTIC_ROLE: u16 = 982;
const PROP_SEMANTIC_LABEL: u16 = 983;
const PROP_FOCUS_FLAGS: u16 = 1033;
const PROP_CAN_TRAVERSE: u16 = 955;
const PROP_EDGE_BEHAVIOR: u16 = 956;
const PROP_VM_NAME: u16 = 557;
const PROP_INSTANCE_BOOL: u16 = 593;

const FOCUSABLE: u64 = 64;
const HIDDEN: u64 = 256;

const PLAY_MARK: (u8, u8, u8) = (34, 170, 102);
const PAUSE_MARK: (u8, u8, u8) = (34, 102, 204);
const DOT: (u8, u8, u8) = (51, 102, 255);

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_shoal"))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> PathBuf {
    repo_root().join("fixtures").join(name)
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shoal-issue29-{label}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(args: &[&str]) -> Output {
    Command::new(bin()).args(args).output().unwrap()
}

fn json_output(output: &Output, command: &str) -> serde_json::Value {
    let stdout = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(stdout.trim()).unwrap_or_else(|err| {
        panic!(
            "{command} must write one JSON object: {err}; stdout={stdout}; stderr={}",
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn json_ok(output: &Output, command: &str) -> serde_json::Value {
    let json = json_output(output, command);
    assert_eq!(
        json["ok"],
        true,
        "{command} failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(json["command"], command);
    json
}

fn diagnostic_blob(json: &serde_json::Value) -> String {
    json["diagnostics"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|item| {
            format!(
                "{}: {}",
                item["code"].as_str().unwrap_or(""),
                item["message"].as_str().unwrap_or("")
            )
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn assert_authored(project: &Path, names: &[&str]) {
    let verify = run(&["verify", project.to_str().unwrap(), "--format=json"]);
    let json = json_output(&verify, "verify");
    let diagnostics = json["diagnostics"].as_array().cloned().unwrap_or_default();
    assert!(
        verify.status.success() && json["ok"] == true,
        "verify failed for {}: {} {}",
        project.display(),
        diagnostic_blob(&json),
        String::from_utf8_lossy(&verify.stderr)
    );
    for name in names {
        assert!(
            diagnostics.iter().all(|item| {
                let code = item["code"].as_str().unwrap_or("");
                let message = item["message"].as_str().unwrap_or("");
                code != "rml.unknown_type" && code != "rml.uncompiled" && !message.contains(name)
            }),
            "{name} must compile as a known authored type in {}: {}",
            project.display(),
            diagnostic_blob(&json)
        );
    }
}

fn export_file(project: &Path, output: &Path) -> riv_format::RivFile {
    let exported = run(&[
        "export",
        project.to_str().unwrap(),
        "--output",
        output.to_str().unwrap(),
        "--format=json",
    ]);
    assert!(
        exported.status.success(),
        "export failed: {} {}",
        String::from_utf8_lossy(&exported.stdout),
        String::from_utf8_lossy(&exported.stderr)
    );
    json_ok(&exported, "export");
    let bytes = fs::read(output).unwrap();
    assert!(bytes.starts_with(b"RIVE"));
    let again = output.with_extension("again.riv");
    let second = run(&[
        "export",
        project.to_str().unwrap(),
        "--output",
        again.to_str().unwrap(),
    ]);
    assert!(second.status.success());
    assert_eq!(
        bytes,
        fs::read(&again).unwrap(),
        "export must stay deterministic"
    );
    let file = read_riv(&bytes).expect("exported .riv");
    assert!(
        splash_findings(&file).is_empty(),
        "export must stay splash-free"
    );
    file
}

fn type_keys(file: &riv_format::RivFile) -> BTreeSet<u16> {
    file.objects.iter().map(|object| object.type_key).collect()
}

fn object_label(object: &riv_format::RivObject) -> Option<String> {
    object
        .name()
        .map(str::to_string)
        .or_else(|| {
            object
                .property(PROP_VM_NAME)
                .and_then(|property| property.value.as_str())
                .map(str::to_string)
        })
        .or_else(|| {
            object
                .property(PROP_SEMANTIC_LABEL)
                .and_then(|property| property.value.as_str())
                .map(str::to_string)
        })
}

fn schema_props(name: &str) -> Vec<String> {
    let schema = run(&["schema", name, "--format=json"]);
    assert!(schema.status.success());
    let json = json_ok(&schema, "schema");
    let types = json["result"]["types"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        types.len(),
        1,
        "schema {name} should return one type: {types:?}"
    );
    types[0]["properties"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|item| item["name"].as_str().unwrap_or("").to_string())
        .collect()
}

fn read_png(path: &Path) -> (u32, u32, Vec<u8>) {
    let bytes = fs::read(path).unwrap();
    assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
    let decoder = png::Decoder::new(std::io::Cursor::new(&bytes));
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut pixels).unwrap();
    pixels.truncate(info.buffer_size());
    (info.width, info.height, pixels)
}

fn pixel(pixels: &[u8], width: u32, x: u32, y: u32) -> (u8, u8, u8) {
    let i = ((y * width + x) * 4) as usize;
    (pixels[i], pixels[i + 1], pixels[i + 2])
}

fn near(got: (u8, u8, u8), expected: (u8, u8, u8)) -> bool {
    got.0.abs_diff(expected.0) <= 12
        && got.1.abs_diff(expected.1) <= 12
        && got.2.abs_diff(expected.2) <= 12
}

fn drive(path: &Path, script: &Path, output: &Path) -> (Output, serde_json::Value) {
    let result = run(&[
        "drive",
        path.to_str().unwrap(),
        "--script",
        script.to_str().unwrap(),
        "--output",
        output.to_str().unwrap(),
        "--format=json",
    ]);
    let json = json_output(&result, "drive");
    (result, json)
}

fn screenshot(path: &Path, output: &Path, extra: &[&str]) -> Output {
    let mut args = vec![
        "screenshot",
        path.to_str().unwrap(),
        "--output",
        output.to_str().unwrap(),
        "--format=json",
    ];
    args.extend_from_slice(extra);
    run(&args)
}

fn semantics(path: &Path) -> serde_json::Value {
    let output = run(&["semantics", path.to_str().unwrap(), "--format=json"]);
    assert!(
        output.status.success(),
        "semantics should read the fixture tree: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    json_ok(&output, "semantics")
}

fn node_by_label<'a>(json: &'a serde_json::Value, label: &str) -> &'a serde_json::Value {
    json["result"]["nodes"]
        .as_array()
        .unwrap_or_else(|| panic!("semantics nodes missing: {json}"))
        .iter()
        .find(|node| node["label"].as_str() == Some(label))
        .unwrap_or_else(|| panic!("semantics tree missing label {label}: {json}"))
}

fn mark_visible(png: &Path, expected: (u8, u8, u8), x: u32, y: u32) -> bool {
    let (width, _height, pixels) = read_png(png);
    near(pixel(&pixels, width, x, y), expected)
}

fn focused_label_from_pixels(png: &Path) -> Option<&'static str> {
    let play = mark_visible(png, PLAY_MARK, 100, 100);
    let pause = mark_visible(png, PAUSE_MARK, 300, 100);
    match (play, pause) {
        (true, false) => Some("Play"),
        (false, true) => Some("Pause"),
        _ => None,
    }
}

#[test]
fn semantics_and_focus_export_from_fixture() {
    let project = fixture("semantics-focus");
    assert_authored(
        &project,
        &[
            "SemanticData",
            "FocusData",
            "FocusActionTarget",
            "FocusActionTraversal",
            "FocusActionClear",
            "TransitionFocusCondition",
            "ListenerInputTypeSemantic",
            "SemanticInput",
        ],
    );

    let focus_props = schema_props("FocusData");
    for name in ["canFocus", "canTouch", "canTraverse", "edgeBehavior"] {
        assert!(
            focus_props.iter().any(|prop| prop == name),
            "schema FocusData must list {name}, got {focus_props:?}"
        );
    }
    let semantic_schema = run(&["schema", "SemanticData", "--format=json"]);
    let semantic_json = json_ok(&semantic_schema, "schema");
    assert_eq!(semantic_json["result"]["types"][0]["type_key"], 668);
    let semantic_props = schema_props("SemanticData");
    for name in ["role", "label", "value", "hint", "headingLevel"] {
        assert!(
            semantic_props.iter().any(|prop| prop == name),
            "schema SemanticData must list {name}, got {semantic_props:?}"
        );
    }

    let dir = temp_dir("export");
    let file = export_file(&project, &dir.join("semantics-focus.riv"));
    let keys = type_keys(&file);
    for (name, key) in [
        ("SemanticData", TYPE_SEMANTIC_DATA),
        ("FocusData", TYPE_FOCUS_DATA),
        ("FocusActionTarget", TYPE_FOCUS_ACTION_TARGET),
        ("FocusActionTraversal", TYPE_FOCUS_ACTION_TRAVERSAL),
        ("FocusActionClear", TYPE_FOCUS_ACTION_CLEAR),
        ("TransitionFocusCondition", TYPE_TRANSITION_FOCUS_CONDITION),
        (
            "TransitionPropertyComponentComparator",
            TYPE_COMPONENT_COMPARATOR,
        ),
        ("ListenerInputTypeSemantic", TYPE_LISTENER_INPUT_SEMANTIC),
        ("SemanticInput", TYPE_SEMANTIC_INPUT),
    ] {
        assert!(
            keys.contains(&key),
            "export missing {name} ({key}): {keys:?}"
        );
    }

    let labels: BTreeSet<String> = file
        .objects
        .iter()
        .filter(|object| object.type_key == TYPE_SEMANTIC_DATA)
        .filter_map(|object| {
            object
                .property(PROP_SEMANTIC_LABEL)
                .and_then(|property| property.value.as_str())
                .map(str::to_string)
        })
        .collect();
    assert!(
        labels.contains("Play"),
        "exported SemanticData labels: {labels:?}"
    );
    assert!(
        labels.contains("Pause"),
        "exported SemanticData labels: {labels:?}"
    );
    assert!(
        file.objects.iter().any(|object| {
            object.type_key == TYPE_SEMANTIC_DATA
                && object
                    .property(PROP_SEMANTIC_ROLE)
                    .and_then(|property| property.value.as_uint())
                    == Some(1)
        }),
        "button role must export as SemanticData role 1"
    );
    assert!(
        file.objects.iter().any(|object| {
            object.type_key == TYPE_FOCUS_DATA
                && (object.property(PROP_CAN_TRAVERSE).is_some()
                    || object.property(PROP_FOCUS_FLAGS).is_some()
                    || object.property(PROP_EDGE_BEHAVIOR).is_some())
        }),
        "Phase 4 FocusData must write traversal flags or edgeBehavior"
    );
}

#[test]
fn semantics_reads_tree_from_fixture() {
    let project = fixture("semantics-focus");
    assert_authored(&project, &["SemanticData"]);
    let dir = temp_dir("tree");
    let riv = dir.join("semantics-focus.riv");
    export_file(&project, &riv);

    let probe = run(&["semantics", project.to_str().unwrap(), "--format=json"]);
    assert_ne!(
        probe.status.code(),
        Some(2),
        "semantics must be a known command: stdout={} stderr={}",
        String::from_utf8_lossy(&probe.stdout),
        String::from_utf8_lossy(&probe.stderr)
    );

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping semantics tree playback: MIT runtime is not linked");
        return;
    }

    for path in [project.as_path(), riv.as_path()] {
        let json = semantics(path);
        let result = &json["result"];
        assert_eq!(result["artboard"], "Main");
        assert!(result["nodes"].as_array().is_some(), "{json}");
        assert!(result.get("root").is_some(), "{json}");
        assert!(result.get("time").is_some(), "{json}");

        let play = node_by_label(&json, "Play");
        let pause = node_by_label(&json, "Pause");
        assert_eq!(play["role"], "button");
        assert_eq!(pause["role"], "button");
        assert_eq!(play["hint"], "Start playback");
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
            assert!(
                play.get(field).is_some(),
                "Play node missing {field}: {play}"
            );
        }
        let play_traits = play["traitFlags"].as_u64().unwrap_or(0);
        assert_eq!(
            play_traits & FOCUSABLE,
            FOCUSABLE,
            "Play must be focusable, traits={play_traits}"
        );
        assert!(
            play["maxX"].as_f64().unwrap_or(0.0) > play["minX"].as_f64().unwrap_or(0.0),
            "Play bounds must be artboard pixels: {play}"
        );
        let labels: Vec<&str> = result["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|node| node["label"].as_str())
            .collect();
        assert!(
            !labels.contains(&"Secret"),
            "hidden semantic nodes stay out of the tree: {labels:?}"
        );
        let hidden_present = result["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|node| node["stateFlags"].as_u64().unwrap_or(0) & HIDDEN == HIDDEN);
        assert!(!hidden_present, "hidden nodes stay out of the tree: {json}");
    }
}

#[test]
fn focus_traversal_moves_with_keyboard() {
    let project = fixture("semantics-focus");
    assert_authored(
        &project,
        &["FocusData", "TransitionFocusCondition", "SemanticData"],
    );
    let dir = temp_dir("traverse");
    let riv = dir.join("semantics-focus.riv");
    export_file(&project, &riv);

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping keyboard focus traversal: MIT runtime is not linked");
        return;
    }

    let rest = dir.join("rest.png");
    let first = dir.join("tab1.png");
    let second = dir.join("tab2.png");
    let rest_shot = screenshot(&project, &rest, &[]);
    assert!(
        rest_shot.status.success(),
        "rest screenshot failed: {}",
        String::from_utf8_lossy(&rest_shot.stderr)
    );
    assert_eq!(
        focused_label_from_pixels(&rest),
        None,
        "fixture starts with neither Play nor Pause focused"
    );

    let script = dir.join("tab.txt");
    fs::write(&script, "key down tab\nkey up tab\n").unwrap();
    let (drive1, json1) = drive(&project, &script, &first);
    assert!(
        drive1.status.success() && json1["ok"] == true,
        "first Tab should drive keyboard focus: stdout={} stderr={}",
        String::from_utf8_lossy(&drive1.stdout),
        String::from_utf8_lossy(&drive1.stderr)
    );
    let after_first = focused_label_from_pixels(&first)
        .unwrap_or_else(|| panic!("first Tab must focus Play or Pause"));

    fs::write(
        &script,
        "key down tab\nkey up tab\nkey down tab\nkey up tab\n",
    )
    .unwrap();
    let (drive2, json2) = drive(&project, &script, &second);
    assert!(
        drive2.status.success() && json2["ok"] == true,
        "second Tab should move focus: stdout={} stderr={}",
        String::from_utf8_lossy(&drive2.stdout),
        String::from_utf8_lossy(&drive2.stderr)
    );
    let after_second = focused_label_from_pixels(&second)
        .unwrap_or_else(|| panic!("second Tab must leave a focused button"));
    assert_ne!(
        after_first, after_second,
        "keyboard traversal must move focus from {after_first} to the other button"
    );

    let tree = semantics(&project);
    assert!(
        tree["result"]["nodes"].as_array().is_some(),
        "keyboard traversal fixture must still expose a semantics tree: {tree}"
    );
}

#[test]
fn touch_drive_hits_target() {
    let project = fixture("semantics-focus");
    assert_authored(&project, &["FocusData", "SemanticData"]);
    let dir = temp_dir("touch");
    let riv = dir.join("semantics-focus.riv");
    export_file(&project, &riv);

    let script = dir.join("touch.txt");
    fs::write(&script, "touch down 1 100 100\ntouch up 1 100 100\n").unwrap();
    let probe = run(&[
        "drive",
        project.to_str().unwrap(),
        "--script",
        script.to_str().unwrap(),
        "--output",
        dir.join("touch-probe.png").to_str().unwrap(),
        "--format=json",
    ]);
    assert_ne!(
        probe.status.code(),
        Some(2),
        "touch drive lines must be valid Phase 4 input: stdout={} stderr={}",
        String::from_utf8_lossy(&probe.stdout),
        String::from_utf8_lossy(&probe.stderr)
    );

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping touch drive: MIT runtime is not linked");
        return;
    }
    let frame = dir.join("touch.png");
    let (output, json) = drive(&project, &script, &frame);
    assert_ne!(
        output.status.code(),
        Some(2),
        "touch drive lines must be valid Phase 4 input: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.status.success() && json["ok"] == true,
        "touch drive should hit the Play target: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(json["command"], "drive");
    assert_eq!(json["result"]["hit"], true, "touch must set hit: {json}");
    let hit_name = json["result"]["hitName"].as_str().unwrap_or("");
    assert!(
        hit_name == "PlayFill" || hit_name == "Play" || hit_name == "PlayMark",
        "touch hitName should name the Play target, got {hit_name:?}"
    );

    fs::write(&script, "touch down 1 10 10\ntouch up 1 10 10\n").unwrap();
    let miss_frame = dir.join("touch-miss.png");
    let (miss, miss_json) = drive(&project, &script, &miss_frame);
    assert!(
        miss.status.success() && miss_json["ok"] == true,
        "touch miss should still complete: {miss_json}"
    );
    assert_eq!(
        miss_json["result"]["hit"], false,
        "touch outside the buttons must not report a hit: {miss_json}"
    );
}

#[test]
fn focus_actions_move_and_clear_focus() {
    let project = fixture("semantics-focus");
    assert_authored(
        &project,
        &[
            "FocusActionTarget",
            "FocusActionTraversal",
            "FocusActionClear",
        ],
    );
    let dir = temp_dir("actions");
    export_file(&project, &dir.join("semantics-focus.riv"));

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping focus actions: MIT runtime is not linked");
        return;
    }

    let click = dir.join("click.txt");
    fs::write(
        &click,
        "pointer down 100 100\npointer up 100 100\ntime 0.05\n",
    )
    .unwrap();
    let after_click = dir.join("after-click.png");
    let (clicked, click_json) = drive(&project, &click, &after_click);
    assert!(
        clicked.status.success() && click_json["ok"] == true,
        "click should run FocusActionTarget: {click_json}"
    );
    assert_eq!(
        focused_label_from_pixels(&after_click),
        Some("Play"),
        "FocusActionTarget must focus Play"
    );

    fs::write(
        &click,
        "pointer down 100 100\npointer up 100 100\npointer down 300 100\npointer up 300 100\ntime 0.05\n",
    )
    .unwrap();
    let after_next = dir.join("after-next.png");
    let (traversed, traverse_json) = drive(&project, &click, &after_next);
    assert!(
        traversed.status.success() && traverse_json["ok"] == true,
        "click should run FocusActionTraversal: {traverse_json}"
    );
    assert_eq!(
        focused_label_from_pixels(&after_next),
        Some("Pause"),
        "FocusActionTraversal next must move focus from Play to Pause"
    );

    fs::write(
        &click,
        "pointer down 100 100\npointer up 100 100\nkey down escape\nkey up escape\ntime 0.05\n",
    )
    .unwrap();
    let after_clear = dir.join("after-clear.png");
    let (cleared, clear_json) = drive(&project, &click, &after_clear);
    assert!(
        cleared.status.success() && clear_json["ok"] == true,
        "escape should run FocusActionClear: {clear_json}"
    );
    assert_eq!(
        focused_label_from_pixels(&after_clear),
        None,
        "FocusActionClear must remove focus"
    );
}

#[test]
fn reduced_motion_property_is_preserved_without_runtime_application() {
    let project = fixture("reduced-motion");
    assert_authored(
        &project,
        &[
            "ViewModelPropertyBoolean",
            "ViewModelInstanceBoolean",
            "SemanticData",
            "FocusData",
        ],
    );
    let dir = temp_dir("motion");
    let riv = dir.join("reduced-motion.riv");
    let file = export_file(&project, &riv);
    let keys = type_keys(&file);
    assert!(
        keys.contains(&TYPE_VIEW_MODEL_BOOL),
        "export must keep ViewModelPropertyBoolean: {keys:?}"
    );
    assert!(
        keys.contains(&TYPE_VIEW_MODEL_INSTANCE_BOOL),
        "export must keep ViewModelInstanceBoolean: {keys:?}"
    );
    assert!(
        file.objects
            .iter()
            .any(|object| { object_label(object).as_deref() == Some("prefersReducedMotion") }),
        "prefersReducedMotion must survive export"
    );
    let instance = file
        .objects
        .iter()
        .find(|object| object.type_key == TYPE_VIEW_MODEL_INSTANCE_BOOL)
        .expect("reduced-motion instance value");
    match instance
        .property(PROP_INSTANCE_BOOL)
        .map(|property| &property.value)
    {
        Some(PropertyValue::Bool(true)) | Some(PropertyValue::Uint(1)) => {}
        other => panic!("prefersReducedMotion instance must stay true, got {other:?}"),
    }
    assert!(
        keys.contains(&TYPE_SEMANTIC_DATA),
        "reduced-motion fixture must also keep SemanticData"
    );

    let imported = dir.join("imported");
    let import = run(&[
        "import",
        riv.to_str().unwrap(),
        "--project",
        imported.to_str().unwrap(),
        "--format=json",
    ]);
    assert!(
        import.status.success(),
        "import failed: {}",
        String::from_utf8_lossy(&import.stderr)
    );
    json_ok(&import, "import");
    let round = export_file(&imported, &dir.join("round.riv"));
    assert!(
        round
            .objects
            .iter()
            .any(|object| { object_label(object).as_deref() == Some("prefersReducedMotion") }),
        "import must preserve the reduced-motion property"
    );
    assert!(
        type_keys(&round).contains(&TYPE_SEMANTIC_DATA),
        "import must preserve SemanticData beside the reduced-motion property"
    );

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping reduced-motion playback: MIT runtime is not linked");
        return;
    }

    let start = dir.join("t0.png");
    let later = dir.join("t05.png");
    let shot0 = screenshot(&project, &start, &["--animation", "slide", "--time", "0"]);
    let shot1 = screenshot(&project, &later, &["--animation", "slide", "--time", "0.5"]);
    assert!(shot0.status.success() && shot1.status.success());
    json_ok(&shot0, "screenshot");
    json_ok(&shot1, "screenshot");
    assert_ne!(
        fs::read(&start).unwrap(),
        fs::read(&later).unwrap(),
        "runtime must not apply reduced motion on its own when prefersReducedMotion is true"
    );
    let (width, _height, pixels) = read_png(&later);
    let moved = (0..width).any(|x| near(pixel(&pixels, width, x, 100), DOT));
    assert!(moved, "slide animation must still draw the moving dot");
}
