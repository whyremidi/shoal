//! Issue 34 acceptance checks: Luau and shader preservation, unsigned playback,
//! and signature diagnostics, against `docs/interfaces/phase-5.md`.
//!
//! Signature diagnostics are warnings. A missing, invalid, or present signature
//! never stops playback, `export`, or `test`. Tests that draw frames skip when
//! the MIT runtime is not linked.

use riv_format::{
    read_riv, write_riv, FieldKind, PropertyValue, RivFile, RivObject, PROP_SIGNATURE,
    TYPE_ARTBOARD, TYPE_FILE_ASSET_CONTENTS, TYPE_SCRIPT_ASSET, TYPE_SHADER_ASSET,
};
use riv_player::{signature_diagnostics, Player};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const LUAU: &[&str] = &["signature.luau"];
const SHADER: &[&str] = &["signature.shader"];
const LUAU_AND_SHADER: &[&str] = &["signature.luau", "signature.shader"];

/// Public MIT runtime assets whose Luau draws what is on screen.
const DRAWING_LUAU: &[&str] = &[
    "scripting_root_viewmodel",
    "script_layout_test",
    "quiet_script_rows",
];
const LUAU_WITH_SHADERS: &str = "luau_shader_signed";

const TYPE_SCRIPT_MODULE_ASSET: u16 = 1071;
const PROP_MODULE_LANGUAGE: u16 = 1087;
const SCRIPT_ASSET_ID_KEYS: &[u16] = &[848, 892, 912, 930, 931, 1015];
const SIGNATURE_BYTES: usize = 64;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_shoal"))
}

fn testdata(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata")
        .join(relative)
}

fn corpus(name: &str) -> RivFile {
    load(&testdata(&format!("corpus/{name}.riv")))
}

fn animascript(name: &str) -> RivFile {
    load(&testdata(&format!("animascript/{name}.riv")))
}

fn load(path: &Path) -> RivFile {
    let bytes = fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    read_riv(&bytes).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()))
}

fn temp_dir(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "shoal-issue34-{label}-{}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn run(args: &[&str]) -> Output {
    Command::new(bin()).args(args).output().unwrap()
}

fn json_ok(args: &[&str], context: &str) -> Value {
    let output = run(args);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    // Drawing a shader today also prints a GPU Canvas runtime log on stdout.
    let object = stdout
        .lines()
        .find(|line| line.starts_with('{'))
        .unwrap_or("");
    let json: Value = serde_json::from_str(object).unwrap_or_else(|e| {
        panic!("{context}: {args:?} must write a JSON object: {e}; stdout={stdout} stderr={stderr}")
    });
    assert_eq!(
        output.status.code(),
        Some(0),
        "{context}: {args:?} must exit 0: stdout={stdout} stderr={stderr}"
    );
    assert_eq!(json["ok"], true, "{context}: {args:?}: {stdout}");
    json
}

fn write_file(label: &str, file: &RivFile) -> PathBuf {
    let path = temp_dir(label).join("in.riv");
    fs::write(&path, write_riv(file)).unwrap();
    path
}

fn import_project(riv: &Path, context: &str) -> PathBuf {
    let project = temp_dir("project").join("proj");
    json_ok(
        &[
            "import",
            text(riv),
            "--project",
            text(&project),
            "--format=json",
        ],
        context,
    );
    project
}

/// Indexes of the `FileAssetContents` records that hold Luau or shader bytes.
fn code_contents(file: &RivFile) -> Vec<usize> {
    let mut owner = 0u16;
    let mut found = Vec::new();
    for (index, object) in file.objects.iter().enumerate() {
        if object.type_key != TYPE_FILE_ASSET_CONTENTS {
            owner = object.type_key;
        } else if owner == TYPE_SCRIPT_ASSET || owner == TYPE_SHADER_ASSET {
            found.push(index);
        }
    }
    found
}

fn without_signature(file: &RivFile) -> RivFile {
    let mut out = file.clone();
    for object in &mut out.objects {
        object.properties.retain(|p| p.key != PROP_SIGNATURE);
    }
    out
}

fn with_invalid_signature(file: &RivFile) -> RivFile {
    let mut out = without_signature(file);
    let last = *code_contents(&out).last().expect("Luau or shader contents");
    out.objects[last].set(
        PROP_SIGNATURE,
        FieldKind::Bytes,
        PropertyValue::Bytes(vec![0x11; SIGNATURE_BYTES]),
    );
    out
}

/// Sets the signed bit of each content header and inserts a signature that
/// cannot verify.
fn with_invalid_signed_header(file: &RivFile) -> RivFile {
    let mut out = without_signature(file);
    for index in code_contents(&out) {
        let property = out.objects[index]
            .properties
            .iter_mut()
            .find(|p| p.key == riv_format::PROP_FILE_BYTES)
            .expect("content bytes");
        let PropertyValue::Bytes(bytes) = &mut property.value else {
            panic!("content bytes must be a byte property");
        };
        assert_eq!(bytes[0] & 0x80, 0, "fixture header is already signed");
        bytes[0] |= 0x80;
        bytes.splice(1..1, [0x11; SIGNATURE_BYTES]);
    }
    out
}

fn signature_variants(file: &RivFile) -> Vec<(&'static str, RivFile)> {
    vec![
        ("as shipped", file.clone()),
        ("missing signature", without_signature(file)),
        ("invalid signature", with_invalid_signature(file)),
        ("invalid signed header", with_invalid_signed_header(file)),
    ]
}

/// Removes the bytes that belong to every asset of `owner` type.
fn without_contents_of(file: &RivFile, owner: u16) -> RivFile {
    let mut out = file.clone();
    let mut previous = 0u16;
    out.objects.retain(|object| {
        if object.type_key == TYPE_FILE_ASSET_CONTENTS {
            return previous != owner;
        }
        previous = object.type_key;
        true
    });
    out
}

/// The module, module bytes, and script record of a real AnimaScript file.
fn animascript_records() -> Vec<RivObject> {
    let file = animascript("animascript");
    let module = file
        .objects
        .iter()
        .position(|o| o.type_key == TYPE_SCRIPT_MODULE_ASSET)
        .expect("AnimaScript module");
    let records = file.objects[module..module + 3].to_vec();
    assert_eq!(
        records[0]
            .property(PROP_MODULE_LANGUAGE)
            .and_then(|p| p.value.as_uint()),
        Some(1)
    );
    assert_eq!(records[1].type_key, TYPE_FILE_ASSET_CONTENTS);
    assert_eq!(records[2].type_key, TYPE_SCRIPT_ASSET);
    records
}

/// Splices an AnimaScript module into a Luau file, before or after its Luau.
fn mixed_files(luau: &RivFile) -> Vec<(&'static str, RivFile)> {
    let records = animascript_records();

    let mut after = luau.clone();
    after.header.toc.clear();
    let artboard = after
        .objects
        .iter()
        .position(|o| o.type_key == TYPE_ARTBOARD)
        .expect("artboard");
    after
        .objects
        .splice(artboard..artboard, records.iter().cloned());

    // The module and its script are two file assets, so every later script
    // reference moves up by two when they lead the file.
    let mut before = luau.clone();
    before.header.toc.clear();
    for object in &mut before.objects {
        for property in &mut object.properties {
            if SCRIPT_ASSET_ID_KEYS.contains(&property.key) {
                if let PropertyValue::Uint(id) = &mut property.value {
                    *id += 2;
                }
            }
        }
    }
    before.objects.splice(1..1, records);

    vec![
        ("AnimaScript after Luau", after),
        ("AnimaScript before Luau", before),
    ]
}

fn signature_codes(diagnostics: &Value) -> Vec<String> {
    let mut codes: Vec<String> = diagnostics
        .as_array()
        .unwrap_or_else(|| panic!("diagnostics must be an array: {diagnostics}"))
        .iter()
        .filter_map(|d| d["code"].as_str())
        .filter(|code| code.starts_with("signature."))
        .map(str::to_string)
        .collect();
    codes.sort();
    codes.dedup();
    codes
}

fn assert_refusal_message(message: &str, context: &str) {
    let lower = message.to_ascii_lowercase();
    assert!(
        lower.contains("official") && lower.contains("refuse"),
        "{context}: message must say official runtimes refuse the content: {message}"
    );
    assert!(
        lower.contains("does not forge")
            || lower.contains("does not claim")
            || lower.contains("not forge or claim"),
        "{context}: message must say this stack does not forge or claim a signature: {message}"
    );
}

fn assert_signature_warnings(diagnostics: &Value, expected: &[&str], context: &str) {
    assert_eq!(
        signature_codes(diagnostics),
        expected,
        "{context}: {diagnostics}"
    );
    for diagnostic in diagnostics.as_array().unwrap() {
        let code = diagnostic["code"].as_str().unwrap_or_default();
        if !expected.contains(&code) {
            continue;
        }
        assert_eq!(diagnostic["severity"], "warning", "{context}: {diagnostic}");
        assert_refusal_message(diagnostic["message"].as_str().unwrap_or_default(), context);
    }
}

fn diagnostic_cases() -> Vec<(String, RivFile, &'static [&'static str])> {
    let mut cases = Vec::new();
    for (name, codes) in [
        ("scripting_root_viewmodel", LUAU),
        ("quiet_script_rows", LUAU),
        (LUAU_WITH_SHADERS, LUAU_AND_SHADER),
    ] {
        for (variant, file) in signature_variants(&corpus(name)) {
            cases.push((format!("{name}, {variant}"), file, codes));
        }
    }
    cases
}

fn screenshot(path: &Path, context: &str) -> (Vec<u8>, Value) {
    let png = temp_dir("frame").join("frame.png");
    let json = json_ok(
        &[
            "screenshot",
            text(path),
            "--output",
            text(&png),
            "--format=json",
        ],
        context,
    );
    (fs::read(&png).unwrap(), json)
}

fn runtime_linked(test: &str) -> bool {
    let linked = Player::runtime_linked();
    if !linked {
        eprintln!("skipping {test}: MIT runtime is not linked");
    }
    linked
}

#[test]
fn import_and_export_keep_luau_shader_and_signature_bytes() {
    for (context, file, _) in diagnostic_cases() {
        let input = write_file("preserve", &file);
        let project = import_project(&input, &context);
        let output = temp_dir("export").join("out.riv");
        let json = json_ok(
            &[
                "export",
                text(&project),
                "--output",
                text(&output),
                "--format=json",
            ],
            &context,
        );
        assert!(
            json["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .all(|d| d["severity"] != "error"),
            "{context}: signature diagnostics must not stop export: {json}"
        );
        assert_eq!(
            fs::read(&output).unwrap(),
            fs::read(&input).unwrap(),
            "{context}: export must write Luau, shader, and signature bytes unchanged"
        );
    }
}

#[test]
fn verify_warns_about_signatures_and_still_passes() {
    for (context, file, codes) in diagnostic_cases() {
        let project = import_project(&write_file("verify", &file), &context);
        let json = json_ok(&["verify", text(&project), "--format=json"], &context);
        assert_signature_warnings(&json["diagnostics"], codes, &context);
    }
}

#[test]
fn inspect_project_lists_signature_warnings_as_problems() {
    for (context, file, codes) in diagnostic_cases() {
        let project = import_project(&write_file("inspect-project", &file), &context);
        let json = json_ok(&["inspect", text(&project), "--format=json"], &context);
        assert_signature_warnings(&json["diagnostics"], codes, &context);
        assert_signature_warnings(&json["result"]["problems"], codes, &context);
    }
}

#[test]
fn inspect_riv_reports_signature_warnings_against_the_file() {
    for (context, file, codes) in diagnostic_cases() {
        let input = write_file("inspect-riv", &file);
        let json = json_ok(&["inspect", text(&input), "--format=json"], &context);
        assert_signature_warnings(&json["diagnostics"], codes, &context);
        assert_signature_warnings(&json["result"]["problems"], codes, &context);
        for diagnostic in json["diagnostics"].as_array().unwrap() {
            if codes.contains(&diagnostic["code"].as_str().unwrap_or_default()) {
                assert_eq!(diagnostic["file"], text(&input), "{context}: {diagnostic}");
                assert_eq!(diagnostic["line"], 1, "{context}: {diagnostic}");
                assert_eq!(diagnostic["column"], 1, "{context}: {diagnostic}");
            }
        }
    }
}

#[test]
fn player_host_says_official_runtimes_refuse_the_content() {
    for (context, file, codes) in diagnostic_cases() {
        let diagnostics: Vec<_> = signature_diagnostics(&file)
            .into_iter()
            .filter(|d| d.code.starts_with("signature."))
            .collect();
        let found: Vec<&str> = diagnostics.iter().map(|d| d.code.as_str()).collect();
        assert_eq!(found, codes, "{context}");
        for diagnostic in &diagnostics {
            assert_refusal_message(&diagnostic.message, &context);
        }
    }
}

/// Every surface that reports signature codes agrees on `expected`.
fn assert_reported_codes(file: &RivFile, expected: &[&str], context: &str) {
    let player: Vec<String> = signature_diagnostics(file)
        .into_iter()
        .map(|d| d.code)
        .filter(|code| code.starts_with("signature."))
        .collect();
    assert_eq!(player, expected, "{context}: player host");

    let input = write_file("codes", file);
    let inspect = json_ok(&["inspect", text(&input), "--format=json"], context);
    assert_eq!(
        signature_codes(&inspect["diagnostics"]),
        expected,
        "{context}: inspect .riv"
    );

    let project = temp_dir("codes-project").join("proj");
    let import = json_ok(
        &[
            "import",
            text(&input),
            "--project",
            text(&project),
            "--format=json",
        ],
        context,
    );
    let required: &[&str] = if expected.is_empty() {
        &[]
    } else {
        &["signature.required"]
    };
    assert_eq!(
        signature_codes(&import["diagnostics"]),
        required,
        "{context}: import"
    );
    for command in ["verify", "inspect"] {
        let json = json_ok(&[command, text(&project), "--format=json"], context);
        assert_eq!(
            signature_codes(&json["diagnostics"]),
            expected,
            "{context}: {command} project"
        );
    }
}

#[test]
fn animascript_needs_no_signature() {
    assert_reported_codes(&animascript("animascript"), &[], "AnimaScript only");
    assert_reported_codes(
        &animascript("animascript_shader_signed"),
        SHADER,
        "AnimaScript with a shader",
    );
}

#[test]
fn mixed_file_reports_its_luau() {
    for (order, file) in mixed_files(&corpus("scripting_root_viewmodel")) {
        assert_reported_codes(&file, LUAU, order);
    }
}

#[test]
fn script_asset_without_an_animascript_module_is_luau() {
    let source = animascript("animascript");

    let mut no_module = source.clone();
    let module = no_module
        .objects
        .iter()
        .position(|o| o.type_key == TYPE_SCRIPT_MODULE_ASSET)
        .unwrap();
    no_module.objects.drain(module..module + 2);
    assert_reported_codes(&no_module, LUAU, "ScriptAsset with no module");

    let mut luau_module = source;
    luau_module.objects[module].set(
        PROP_MODULE_LANGUAGE,
        FieldKind::Uint,
        PropertyValue::Uint(0),
    );
    assert_reported_codes(&luau_module, LUAU, "ScriptAsset with a language 0 module");
}

#[test]
fn files_without_luau_or_shaders_get_no_signature_codes() {
    let project = temp_dir("starter").join("proj");
    json_ok(&["create", text(&project), "--format=json"], "starter");
    for command in ["verify", "inspect"] {
        let json = json_ok(&[command, text(&project), "--format=json"], "starter");
        assert!(signature_codes(&json["diagnostics"]).is_empty(), "{json}");
    }
    let output = temp_dir("starter-export").join("out.riv");
    json_ok(
        &[
            "export",
            text(&project),
            "--output",
            text(&output),
            "--format=json",
        ],
        "starter",
    );
    let json = json_ok(&["inspect", text(&output), "--format=json"], "starter");
    assert!(signature_codes(&json["diagnostics"]).is_empty(), "{json}");
}

#[test]
fn luau_keeps_playing_whatever_its_signature() {
    if !runtime_linked("luau_keeps_playing_whatever_its_signature") {
        return;
    }
    for name in DRAWING_LUAU {
        let original = corpus(name);
        let (expected, _) = screenshot(&write_file("luau", &original), name);
        let stripped = without_contents_of(&original, TYPE_SCRIPT_ASSET);
        let (empty, _) = screenshot(&write_file("stripped", &stripped), name);
        assert_ne!(expected, empty, "{name}: the fixture must draw from Luau");

        for (variant, file) in signature_variants(&original) {
            let context = format!("{name}, {variant}");
            let input = write_file("variant", &file);
            let (frame, _) = screenshot(&input, &context);
            assert!(frame == expected, "{context}: .riv playback changed");

            let project = import_project(&input, &context);
            let (frame, _) = screenshot(&project, &context);
            assert!(
                frame == expected,
                "{context}: imported project playback changed"
            );
        }
    }
}

#[test]
fn shaders_keep_reaching_scripts_whatever_their_signature() {
    if !runtime_linked("shaders_keep_reaching_scripts_whatever_their_signature") {
        return;
    }
    let original = corpus(LUAU_WITH_SHADERS);
    let (expected, _) = screenshot(&write_file("shader", &original), LUAU_WITH_SHADERS);
    let stripped = without_contents_of(&original, TYPE_SHADER_ASSET);
    let (empty, _) = screenshot(&write_file("no-shader", &stripped), "no shader bytes");
    assert_ne!(expected, empty, "the frame must depend on the shader bytes");

    for (variant, file) in signature_variants(&original) {
        let input = write_file("shader-variant", &file);
        let (frame, _) = screenshot(&input, variant);
        assert!(frame == expected, "{variant}: .riv playback changed");

        let project = import_project(&input, variant);
        let (frame, _) = screenshot(&project, variant);
        assert!(
            frame == expected,
            "{variant}: imported project playback changed"
        );
    }
}

#[test]
fn sheet_and_drive_run_unsigned_luau() {
    if !runtime_linked("sheet_and_drive_run_unsigned_luau") {
        return;
    }
    for name in ["scripting_root_viewmodel", LUAU_WITH_SHADERS] {
        for (variant, file) in signature_variants(&corpus(name)) {
            let context = format!("{name}, {variant}");
            let input = write_file("drive", &file);
            let dir = temp_dir("drive-out");
            let script = dir.join("drive.txt");
            fs::write(
                &script,
                "time 0\npointer down 10 10\npointer up 10 10\ntime 0.5\n",
            )
            .unwrap();
            json_ok(
                &[
                    "drive",
                    text(&input),
                    "--script",
                    text(&script),
                    "--output",
                    text(&dir.join("drive.png")),
                    "--format=json",
                ],
                &context,
            );
            json_ok(
                &[
                    "sheet",
                    text(&input),
                    "--output",
                    text(&dir.join("sheet.png")),
                    "--format=json",
                ],
                &context,
            );
        }
    }
}

#[test]
fn screenshot_of_unsigned_content_says_official_runtimes_refuse_it() {
    if !runtime_linked("screenshot_of_unsigned_content_says_official_runtimes_refuse_it") {
        return;
    }
    for (context, file, codes) in diagnostic_cases() {
        let (_, json) = screenshot(&write_file("screenshot-codes", &file), &context);
        let signatures = &json["result"]["signatures"];
        assert_eq!(signature_codes(signatures), codes, "{context}: {json}");
        for row in signatures.as_array().unwrap() {
            if codes.contains(&row["code"].as_str().unwrap_or_default()) {
                assert_refusal_message(row["message"].as_str().unwrap_or_default(), &context);
            }
        }
    }
    let (_, json) = screenshot(&testdata("animascript/animascript.riv"), "AnimaScript only");
    assert!(
        signature_codes(&json["result"]["signatures"]).is_empty(),
        "AnimaScript needs no signature: {json}"
    );
}

/// The pinned runtime registers no Luau once a wasm module starts, so this is
/// the guard for a `--scripting_vm=both` build.
#[test]
fn mixed_file_keeps_its_luau_playing() {
    if !runtime_linked("mixed_file_keeps_its_luau_playing") {
        return;
    }
    for name in DRAWING_LUAU {
        let luau = corpus(name);
        let (expected, _) = screenshot(&write_file("luau-only", &luau), name);
        let stripped = without_contents_of(&luau, TYPE_SCRIPT_ASSET);
        let (empty, _) = screenshot(&write_file("mixed-stripped", &stripped), name);
        assert_ne!(expected, empty, "{name}: the fixture must draw from Luau");

        for (order, mixed) in mixed_files(&luau) {
            let context = format!("{name}, {order}");
            let input = write_file("mixed", &mixed);
            let (frame, _) = screenshot(&input, &context);
            assert!(frame == expected, "{context}: Luau stopped playing");

            let project = import_project(&input, &context);
            let (frame, _) = screenshot(&project, &context);
            assert!(
                frame == expected,
                "{context}: Luau stopped playing from the imported project"
            );
        }
    }
}

/// `test` is not in the CLI yet. Once it is, unsigned content must not fail it.
#[test]
fn signature_diagnostics_do_not_stop_test() {
    if !run(&["test", "--help"]).status.success() {
        eprintln!("skipping signature_diagnostics_do_not_stop_test: `test` is not a command yet");
        return;
    }
    if !runtime_linked("signature_diagnostics_do_not_stop_test") {
        return;
    }
    for (context, file, _) in diagnostic_cases() {
        let input = write_file("test-command", &file);
        let json = json_ok(&["test", text(&input), "--format=json"], &context);
        assert!(
            json["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .all(|d| d["severity"] != "error"),
            "{context}: {json}"
        );
    }
}
