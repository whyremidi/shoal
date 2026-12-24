//! Issue 33 acceptance checks: AnimaScript authoring if a clean-room compiler
//! is feasible, otherwise compilation reported as unavailable while existing
//! modules still play. The contract is `docs/interfaces/phase-5.md`.
//!
//! Checks named `shipped_compiler_*` apply only when a compiler ships. Playback
//! checks need the MIT runtime linked and skip without it.

use riv_format::{read_riv, write_riv, PropertyValue, RivFile, RivObject};
use riv_player::Player;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const FILE_ASSET_CONTENTS: u16 = 106;
const ARTBOARD: u16 = 1;
const SCRIPT_ASSET: u16 = 529;
const SCRIPT_MODULE_ASSET: u16 = 1071;
const SCRIPTED_DRAWABLE: u16 = 603;
const SCRIPTED_LAYOUT: u16 = 637;

const ASSET_NAME: u16 = 203;
const CONTENT_BYTES: u16 = 212;
const SIGNATURE: u16 = 911;
const LANGUAGE: u16 = 1087;
const SCRIPT_ASSET_ID: u16 = 848;

/// The `#336699` fill of `testdata/animascript/layout_triangle.riv`.
const TRIANGLE: [u8; 3] = [0x33, 0x66, 0x99];
const TONE_ZERO: [u8; 3] = [0xAA, 0x22, 0x44];
const TONE_ONE: [u8; 3] = [0x22, 0xAA, 0x44];
const PRESSED: [u8; 3] = [0x44, 0x22, 0xAA];

const MANIFEST: &str =
    "default_artboard = \"Main\"\nassets = []\n\n[scripts]\nenable_unsigned_local = false\n";

const PROBE_SOURCE: &str = r#"import { Node, Context } from "rive/host";
import { Vector } from "rive/vector";
import { Path } from "rive/path";
import { Paint, PaintStyle } from "rive/paint";
import { Renderer } from "rive/renderer";
import { PointerEvent } from "rive/events";

export class Probe extends Node {
    @input tone: f64 = 0;
    path: Path = new Path();
    paint: Paint = new Paint();
    pressed: bool = false;

    override init(context: Context): bool {
        this.path.moveTo(Vector.xy(0, 0));
        this.path.lineTo(Vector.xy(200, 0));
        this.path.lineTo(Vector.xy(200, 200));
        this.path.lineTo(Vector.xy(0, 200));
        this.path.close();
        this.paint.style = PaintStyle.fill;
        return true;
    }

    override pointerDown(event: PointerEvent): void {
        this.pressed = true;
    }

    override draw(renderer: Renderer): void {
        this.paint.color = 0xFFAA2244;
        if (this.tone == 1) {
            this.paint.color = 0xFF22AA44;
        }
        if (this.pressed) {
            this.paint.color = 0xFF4422AA;
        }
        renderer.drawPath(this.path, this.paint);
    }
}
"#;

const BOUND_SOURCE: &str = r#"import { Node, Context } from "rive/host";
import { Vector } from "rive/vector";
import { Path } from "rive/path";
import { Paint, PaintStyle } from "rive/paint";
import { Renderer } from "rive/renderer";

export class Bound extends Node {
    context: Context? = null;
    path: Path = new Path();
    paint: Paint = new Paint();

    override init(context: Context): bool {
        this.context = context;
        this.path.moveTo(Vector.xy(0, 0));
        this.path.lineTo(Vector.xy(200, 0));
        this.path.lineTo(Vector.xy(200, 200));
        this.path.lineTo(Vector.xy(0, 200));
        this.path.close();
        this.paint.style = PaintStyle.fill;
        return true;
    }

    override advance(seconds: f64): bool {
        return true;
    }

    override draw(renderer: Renderer): void {
        this.paint.color = 0xFFAA2244;
        let context = this.context;
        if (context != null) {
            let vm = context.viewModel();
            if (vm != null) {
                let tone = vm.getNumber("tone");
                if (tone != null && tone.value == 1) {
                    this.paint.color = 0xFF22AA44;
                }
            }
        }
        renderer.drawPath(this.path, this.paint);
    }
}
"#;

const BROKEN_SOURCE: &str = "export class Probe extends Node { override draw( : { ;;\n";

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_shoal"))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shoal-issue33-{label}-{}",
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

/// Reads the first JSON value on stdout, so that script log lines after it do
/// not mask playback checks. The one-object rule has its own test.
fn run_json(mut command: Command) -> (i32, Value) {
    let output = command.arg("--format=json").output().unwrap();
    let json = serde_json::Deserializer::from_slice(&output.stdout)
        .into_iter::<Value>()
        .next()
        .and_then(Result::ok)
        .unwrap_or_else(|| {
            panic!(
                "{command:?} stdout: {}\nstderr: {}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        });
    (output.status.code().unwrap_or(-1), json)
}

fn shoal(args: &[&str]) -> (i32, Value) {
    let mut command = Command::new(bin());
    command.args(args);
    run_json(command)
}

fn succeed(args: &[&str]) -> Value {
    let (code, json) = shoal(args);
    assert_eq!(code, 0, "{args:?}: {json}");
    assert_eq!(json["ok"], true, "{args:?}: {json}");
    json
}

fn codes(rows: &Value) -> Vec<String> {
    rows.as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row["code"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn assert_no_signature_codes(rows: &Value, context: &str) {
    let found: Vec<_> = codes(rows)
        .into_iter()
        .filter(|code| code.starts_with("signature."))
        .collect();
    assert!(
        found.is_empty(),
        "{context}: AnimaScript needs no signature, got {found:?}"
    );
}

fn project(label: &str, rml: &str, sources: &[(&str, &str)], manifest: &str) -> PathBuf {
    let dir = temp_dir(label);
    fs::create_dir_all(dir.join("scene")).unwrap();
    fs::create_dir_all(dir.join("assets")).unwrap();
    fs::write(dir.join("shoal.toml"), manifest).unwrap();
    fs::write(dir.join("scene/main.rml"), rml).unwrap();
    for (name, body) in sources {
        fs::write(dir.join("assets").join(name), body).unwrap();
    }
    dir
}

fn script_scene(script: &str, input: &str, view_model: Option<&str>) -> String {
    let (declaration, attribute) = match view_model {
        Some(name) => (
            format!(
                "  <ViewModel name=\"{name}\">\n    <ViewModelPropertyNumber name=\"tone\"/>\n    <ViewModelInstance name=\"Default\">\n      <ViewModelInstanceNumber name=\"tone\" propertyValue=\"0\"/>\n    </ViewModelInstance>\n  </ViewModel>\n"
            ),
            format!(" viewModel=\"{name}\""),
        ),
        None => (String::new(), String::new()),
    };
    format!(
        r#"<Rive version="1" kind="fragment">
  <ScriptAsset name="{script}" asset="{script}.as" protocol="node"/>
{declaration}  <Artboard name="Main" width="200" height="200" originX="0" originY="0"{attribute}>
    <ScriptedDrawable name="Probe" x="0" y="0" script="{script}">
      {input}
    </ScriptedDrawable>
    <StateMachine name="SM">
      <StateMachineLayer name="Layer">
        <EntryState name="Entry"/>
        <AnyState name="Any"/>
        <ExitState name="Exit"/>
      </StateMachineLayer>
    </StateMachine>
  </Artboard>
</Rive>
"#
    )
}

fn probe_project(label: &str, tone: u8) -> PathBuf {
    let input = format!("<ScriptInputNumber name=\"tone\" propertyValue=\"{tone}\"/>");
    project(
        label,
        &script_scene("probe", &input, None),
        &[("probe.as", PROBE_SOURCE)],
        MANIFEST,
    )
}

fn string_property(object: &RivObject, key: u16) -> Option<&str> {
    object.property(key).and_then(|p| p.value.as_str())
}

fn contents_after<'a>(file: &'a RivFile, index: usize) -> Option<&'a [u8]> {
    let next = file.objects.get(index + 1)?;
    if next.type_key != FILE_ASSET_CONTENTS {
        return None;
    }
    match &next.property(CONTENT_BYTES)?.value {
        PropertyValue::Bytes(bytes) => Some(bytes),
        _ => None,
    }
}

fn has_wasm_module(file: &RivFile) -> bool {
    file.objects.iter().enumerate().any(|(index, object)| {
        object.type_key == SCRIPT_MODULE_ASSET
            && object.property(LANGUAGE).and_then(|p| p.value.as_uint()) == Some(1)
            // The runtime strips a header byte (0: unsigned) before the wasm magic.
            && contents_after(file, index).is_some_and(|bytes| bytes.starts_with(b"\0\0asm"))
    })
}

fn export_file(project: &Path) -> Option<(Vec<u8>, RivFile)> {
    let output = temp_dir("export").join("out.riv");
    let (code, _) = shoal(&["export", text(project), "--output", text(&output)]);
    if code != 0 {
        return None;
    }
    let bytes = fs::read(&output).unwrap();
    let file = read_riv(&bytes).unwrap();
    Some((bytes, file))
}

/// A compiler ships when AnimaScript source verifies. Anything that neither
/// verifies nor reports `script.compile_unsupported` fails the caller.
fn compiler_ships() -> bool {
    let probe = probe_project("ships", 0);
    let (code, json) = shoal(&["verify", text(&probe)]);
    if codes(&json["diagnostics"]).contains(&"script.compile_unsupported".to_string()) {
        return false;
    }
    assert_eq!(
        code, 0,
        "AnimaScript source is neither compiled nor refused as script.compile_unsupported: {json}"
    );
    true
}

fn assert_compiled(file: &RivFile, script: &str) {
    assert!(
        has_wasm_module(file),
        "authoring is claimed (no script.compile_unsupported), but the export has no ScriptModuleAsset with language 1 and wasm contents"
    );
    let index = file
        .objects
        .iter()
        .position(|o| o.type_key == SCRIPT_ASSET && string_property(o, ASSET_NAME) == Some(script))
        .unwrap_or_else(|| panic!("export has no ScriptAsset named {script}"));
    assert!(
        contents_after(file, index).is_none(),
        "an AnimaScript ScriptAsset has no FileAssetContents of its own"
    );
    assert!(
        file.objects.iter().all(|o| o.property(SIGNATURE).is_none()),
        "a compiled module must not carry a signature"
    );
}

fn rgba(png_path: &Path) -> Vec<u8> {
    let decoder = png::Decoder::new(fs::File::open(png_path).unwrap());
    let mut reader = decoder.read_info().unwrap();
    let mut buffer = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buffer).unwrap();
    buffer.truncate(info.buffer_size());
    buffer
}

fn pixels_of(frame: &[u8], color: [u8; 3]) -> usize {
    frame
        .chunks_exact(4)
        .filter(|pixel| pixel[..3] == color)
        .count()
}

fn screenshot(input: &Path) -> (Vec<u8>, Value) {
    let output = temp_dir("shot").join("frame.png");
    let json = succeed(&["screenshot", text(input), "--output", text(&output)]);
    (rgba(&output), json)
}

fn drive(input: &Path, script: &str) -> Vec<u8> {
    let dir = temp_dir("drive");
    let script_path = dir.join("drive.txt");
    let output = dir.join("frame.png");
    fs::write(&script_path, script).unwrap();
    succeed(&[
        "drive",
        text(input),
        "--script",
        text(&script_path),
        "--output",
        text(&output),
    ]);
    rgba(&output)
}

fn skip_playback(what: &str) -> bool {
    if Player::runtime_linked() {
        return false;
    }
    eprintln!("skipping {what}: MIT runtime is not linked");
    true
}

fn animascript_fixture() -> PathBuf {
    repo_root().join("testdata/animascript/layout_triangle.riv")
}

fn luau_fixture() -> PathBuf {
    repo_root().join("testdata/corpus/script_paths_test.riv")
}

fn riv(path: &Path) -> RivFile {
    read_riv(&fs::read(path).unwrap()).unwrap()
}

fn write_temp_riv(label: &str, mut file: RivFile) -> PathBuf {
    file.header.toc.clear();
    let path = temp_dir(label).join(format!("{label}.riv"));
    fs::write(&path, write_riv(&file)).unwrap();
    path
}

fn without_contents_of(mut file: RivFile, asset_type: u16) -> RivFile {
    let mut previous = 0;
    file.objects.retain(|object| {
        let drop = object.type_key == FILE_ASSET_CONTENTS && previous == asset_type;
        previous = object.type_key;
        !drop
    });
    file
}

/// One file holding the Luau fixture and the AnimaScript fixture. `module_first`
/// picks which language's assets come first, since the pinned runtime treats
/// scripts before and after the first module differently.
fn mixed_file(module_first: bool) -> RivFile {
    let luau = riv(&luau_fixture());
    let anima = riv(&animascript_fixture());
    let split = |file: &RivFile| {
        let first_board = file
            .objects
            .iter()
            .position(|o| o.type_key == ARTBOARD)
            .unwrap();
        let assets_end = file.objects[..first_board]
            .iter()
            .rposition(|o| {
                [FILE_ASSET_CONTENTS, SCRIPT_ASSET, SCRIPT_MODULE_ASSET].contains(&o.type_key)
            })
            .unwrap()
            + 1;
        (
            file.objects[0].clone(),
            file.objects[1..assets_end].to_vec(),
            file.objects[assets_end..first_board].to_vec(),
            file.objects[first_board..].to_vec(),
        )
    };
    let (backboard, mut luau_assets, luau_data, mut luau_boards) = split(&luau);
    let (_, mut anima_assets, anima_data, mut anima_boards) = split(&anima);
    assert!(anima_data.is_empty());

    let asset_count = |assets: &[RivObject]| {
        assets
            .iter()
            .filter(|o| o.type_key != FILE_ASSET_CONTENTS)
            .count() as u64
    };
    // `scriptAssetId` indexes the file's assets, so the later group shifts.
    let shift = |boards: &mut [RivObject], type_key: u16, by: u64| {
        for object in boards.iter_mut().filter(|o| o.type_key == type_key) {
            let property = object
                .properties
                .iter_mut()
                .find(|p| p.key == SCRIPT_ASSET_ID)
                .unwrap();
            let index = property.value.as_uint().unwrap();
            property.value = PropertyValue::Uint(index + by);
        }
    };

    let assets = if module_first {
        shift(
            &mut luau_boards,
            SCRIPTED_DRAWABLE,
            asset_count(&anima_assets),
        );
        anima_assets.append(&mut luau_assets);
        anima_assets
    } else {
        shift(
            &mut anima_boards,
            SCRIPTED_LAYOUT,
            asset_count(&luau_assets),
        );
        luau_assets.append(&mut anima_assets);
        luau_assets
    };
    let mut objects = vec![backboard];
    objects.extend(assets);
    objects.extend(luau_data);
    objects.extend(luau_boards);
    objects.extend(anima_boards);
    RivFile {
        header: luau.header.clone(),
        objects,
    }
}

fn import_as_project(source: &Path, artboard: &str) -> PathBuf {
    let dir = temp_dir("mixed-project");
    succeed(&["import", text(source), "--project", text(&dir)]);
    let manifest = fs::read_to_string(dir.join("shoal.toml")).unwrap();
    let rest = manifest.split_once('\n').unwrap().1;
    fs::write(
        dir.join("shoal.toml"),
        format!("default_artboard = \"{artboard}\"\n{rest}"),
    )
    .unwrap();
    dir
}

#[test]
fn animascript_source_is_compiled_into_a_module_or_refused() {
    let probe = probe_project("probe", 0);
    let (code, json) = shoal(&["verify", text(&probe)]);
    if code == 0 {
        let (_, file) = export_file(&probe).expect("verify passed, so export must succeed");
        assert_compiled(&file, "probe");
    } else {
        assert_eq!(code, 1, "{json}");
        assert!(
            codes(&json["diagnostics"]).contains(&"script.compile_unsupported".to_string()),
            "AnimaScript source was refused without script.compile_unsupported: {json}"
        );
    }
}

#[test]
fn broken_animascript_source_is_rejected_as_a_script() {
    let broken = project(
        "broken",
        &script_scene("probe", "", None),
        &[("probe.as", BROKEN_SOURCE)],
        MANIFEST,
    );
    let (code, json) = shoal(&["verify", text(&broken)]);
    assert_eq!(code, 1, "verify accepted broken AnimaScript: {json}");
    let rejected_as_script = json["diagnostics"].as_array().unwrap().iter().any(|row| {
        row["severity"] == "error"
            && row["code"] != "asset.unsupported"
            && row["code"] != "verify.failed"
    });
    assert!(
        rejected_as_script,
        "the source was rejected only as an unknown asset type, not as AnimaScript: {json}"
    );
}

#[test]
fn without_a_compiler_the_cli_says_compilation_is_unavailable() {
    let probe = probe_project("unavailable", 0);
    if export_file(&probe).is_some_and(|(_, file)| has_wasm_module(&file)) {
        return;
    }
    let output = temp_dir("refused").join("out.riv");
    for args in [
        vec!["verify", text(&probe)],
        vec!["inspect", text(&probe)],
        vec!["export", text(&probe), "--output", text(&output)],
    ] {
        let (code, json) = shoal(&args);
        assert_eq!(code, 1, "{args:?} must fail: {json}");
        assert_eq!(json["ok"], false, "{json}");
        let row = json["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["code"] == "script.compile_unsupported")
            .unwrap_or_else(|| panic!("{args:?} lacks script.compile_unsupported: {json}"));
        assert_eq!(row["severity"], "error", "{row}");
        assert!(row["file"].as_str().is_some_and(|f| !f.is_empty()), "{row}");
        assert!(row["line"].as_u64().is_some_and(|n| n >= 1), "{row}");
        assert!(row["column"].as_u64().is_some_and(|n| n >= 1), "{row}");
        let message = row["message"].as_str().unwrap().to_ascii_lowercase();
        assert!(
            message.contains("animascript") && message.contains("compil"),
            "the message must say AnimaScript compilation is unavailable: {row}"
        );
    }
    assert!(!output.exists(), "a refused export must not write a file");
}

#[test]
fn release_notes_state_the_animascript_compiler_result() {
    let probe = probe_project("notes", 0);
    let ships = export_file(&probe).is_some_and(|(_, file)| has_wasm_module(&file));
    let changelog = fs::read_to_string(repo_root().join("CHANGELOG.md")).unwrap();
    let notes: Vec<String> = changelog
        .split("\n## 0.4.0")
        .next()
        .unwrap()
        .lines()
        .map(str::to_ascii_lowercase)
        .filter(|line| line.contains("animascript") && line.contains("compil"))
        .collect();
    assert!(
        !notes.is_empty(),
        "CHANGELOG.md above 0.4.0 does not state whether AnimaScript compilation is available"
    );
    let unavailable = |line: &String| {
        [
            "unavailable",
            "not available",
            "not yet available",
            "cannot compile",
            "can not compile",
            "does not compile",
            "no compiler",
        ]
        .iter()
        .any(|phrase| line.contains(phrase))
    };
    if ships {
        assert!(
            !notes.iter().any(unavailable),
            "release notes call compilation unavailable while a compiler ships: {notes:?}"
        );
    } else {
        assert!(
            notes.iter().any(unavailable),
            "release notes must say compilation is unavailable: {notes:?}"
        );
    }
}

#[test]
fn shipped_compiler_is_deterministic_and_needs_no_closed_tool() {
    if !compiler_ships() {
        return;
    }
    let probe = probe_project("determinism", 0);
    let (first, file) = export_file(&probe).expect("export");
    assert_compiled(&file, "probe");
    let (second, _) = export_file(&probe).expect("second export");
    assert_eq!(
        first, second,
        "the same sources must produce the same bytes"
    );

    let traps = temp_dir("traps");
    let marker = traps.join("called");
    for tool in ["rive", "rasc"] {
        let path = traps.join(tool);
        fs::write(
            &path,
            format!("#!/bin/sh\ntouch {}\nexit 1\n", marker.display()),
        )
        .unwrap();
        assert!(Command::new("chmod")
            .args(["+x", text(&path)])
            .status()
            .unwrap()
            .success());
    }
    let output = temp_dir("trapped").join("out.riv");
    let mut command = Command::new(bin());
    command
        .args(["export", text(&probe), "--output", text(&output)])
        .env(
            "PATH",
            format!(
                "{}:{}",
                traps.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        );
    let (code, json) = run_json(command);
    assert_eq!(code, 0, "{json}");
    assert!(
        !marker.exists(),
        "export ran a closed `rive` or `rasc` tool"
    );
    assert_eq!(fs::read(&output).unwrap(), first);
}

#[test]
fn shipped_compiler_output_plays_with_inputs_and_pointer_events() {
    if !compiler_ships() {
        return;
    }
    let zero = probe_project("tone-zero", 0);
    let one = probe_project("tone-one", 1);
    for probe in [&zero, &one] {
        let (_, file) = export_file(probe).expect("export");
        assert_compiled(&file, "probe");
    }
    if skip_playback("compiled AnimaScript playback") {
        return;
    }
    let (frame, _) = screenshot(&zero);
    assert!(
        pixels_of(&frame, TONE_ZERO) > 30_000,
        "compiled script did not draw"
    );
    let (frame, _) = screenshot(&one);
    assert!(
        pixels_of(&frame, TONE_ONE) > 30_000,
        "ScriptInputNumber did not reach the script"
    );
    let frame = drive(&zero, "pointer down 100 100\ntime 0.1\n");
    assert!(
        pixels_of(&frame, PRESSED) > 30_000,
        "the script did not receive the pointer event"
    );
}

#[test]
fn shipped_compiler_scripts_read_bound_view_model_data() {
    if !compiler_ships() {
        return;
    }
    let bound = project(
        "bound",
        &script_scene("bound", "", Some("Tone")),
        &[("bound.as", BOUND_SOURCE)],
        MANIFEST,
    );
    let (_, file) = export_file(&bound).expect("export");
    assert_compiled(&file, "bound");
    if skip_playback("AnimaScript data binding") {
        return;
    }
    let frame = drive(&bound, "data set tone 0\ntime 0.1\n");
    assert!(
        pixels_of(&frame, TONE_ZERO) > 30_000,
        "compiled script did not draw"
    );
    let frame = drive(&bound, "data set tone 1\ntime 0.1\n");
    assert!(
        pixels_of(&frame, TONE_ONE) > 30_000,
        "the script did not see the bound value change"
    );
}

/// The feasibility gate needs a fixture per protocol with a playback object.
/// Each is a project under `fixtures/`. Its frame, from `drive.txt` when the
/// project has one and from `screenshot` otherwise, must depend on the module.
#[test]
fn shipped_compiler_has_a_player_fixture_for_every_playback_protocol() {
    if !compiler_ships() {
        return;
    }
    let protocols: [(&str, u16); 8] = [
        ("node", SCRIPTED_DRAWABLE),
        ("layout", SCRIPTED_LAYOUT),
        ("converter", 629),
        ("pathEffect", 640),
        ("transitionCondition", 647),
        ("transition", 110),
        ("listenerAction", 646),
        ("interpolator", 972),
    ];
    let mut projects = Vec::new();
    for entry in fs::read_dir(repo_root().join("fixtures")).unwrap() {
        let dir = entry.unwrap().path();
        let Ok(scenes) = fs::read_dir(dir.join("scene")) else {
            continue;
        };
        let rml: String = scenes
            .map(|scene| fs::read_to_string(scene.unwrap().path()).unwrap_or_default())
            .collect();
        projects.push((dir, rml));
    }
    for (protocol, type_key) in protocols {
        let attribute = format!("protocol=\"{protocol}\"");
        let (dir, _) = projects
            .iter()
            .find(|(_, rml)| rml.contains("<ScriptAsset") && rml.contains(&attribute))
            .unwrap_or_else(|| panic!("no fixture under fixtures/ for protocol {protocol}"));
        succeed(&["verify", text(dir)]);
        let (bytes, file) = export_file(dir).expect("export");
        assert!(has_wasm_module(&file), "{protocol}: no compiled module");
        assert!(
            file.objects.iter().any(|o| o.type_key == type_key),
            "{protocol}: export has no playback object of type {type_key}"
        );
        assert_eq!(bytes, export_file(dir).expect("export").0, "{protocol}");
        if skip_playback(protocol) {
            continue;
        }
        let stripped = write_temp_riv("stripped", without_contents_of(file, SCRIPT_MODULE_ASSET));
        let compiled = write_temp_riv("compiled", read_riv(&bytes).unwrap());
        let render = |input: &Path| match fs::read_to_string(dir.join("drive.txt")) {
            Ok(script) => drive(input, &script),
            Err(_) => screenshot(input).0,
        };
        assert_ne!(
            render(&compiled),
            render(&stripped),
            "{protocol}: the frame does not change without the module"
        );
    }
}

#[test]
fn existing_animascript_module_plays_in_the_player() {
    if skip_playback("existing AnimaScript playback") {
        return;
    }
    let control = write_temp_riv(
        "no-module",
        without_contents_of(riv(&animascript_fixture()), SCRIPT_MODULE_ASSET),
    );
    let (frame, _) = screenshot(&control);
    assert_eq!(
        pixels_of(&frame, TRIANGLE),
        0,
        "control still draws the triangle"
    );

    let (frame, _) = screenshot(&animascript_fixture());
    assert!(
        pixels_of(&frame, TRIANGLE) > 1_000,
        "the existing AnimaScript module did not draw; the runtime needs --scripting_vm=both"
    );
    let imported = import_as_project(&animascript_fixture(), "main");
    let (from_project, _) = screenshot(&imported);
    assert_eq!(
        frame, from_project,
        "the imported project must play the same frame"
    );
}

/// The fixture's script calls `context.log` three times when it starts.
#[test]
fn existing_animascript_logs_do_not_break_the_one_json_object_rule() {
    if skip_playback("AnimaScript script logs") {
        return;
    }
    let output = temp_dir("logs").join("frame.png");
    let result = Command::new(bin())
        .args(["screenshot", text(&animascript_fixture()), "--output"])
        .args([text(&output), "--format=json"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(result.status.success(), "{stdout}");
    assert!(
        pixels_of(&rgba(&output), TRIANGLE) > 1_000,
        "the script did not run, so it logged nothing"
    );
    let json: Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|_| panic!("stdout is not exactly one JSON object: {stdout}"));
    assert_eq!(json["ok"], true, "{json}");
}

#[test]
fn existing_animascript_round_trips_and_is_not_reported_as_signed_content() {
    let source = animascript_fixture();
    let dir = temp_dir("roundtrip");
    let import = succeed(&["import", text(&source), "--project", text(&dir)]);
    let found = codes(&import["diagnostics"]);
    assert!(
        !found.iter().any(|code| code.starts_with("signature.")),
        "import: AnimaScript needs no signature, got {found:?}"
    );

    for input in [&dir, &source] {
        let (_, inspect) = shoal(&["inspect", text(input)]);
        assert_eq!(inspect["ok"], true, "{inspect}");
        assert_no_signature_codes(&inspect["diagnostics"], "inspect diagnostics");
        assert_no_signature_codes(&inspect["result"]["problems"], "inspect problems");
        assert!(
            !codes(&inspect["diagnostics"]).contains(&"script.compile_unsupported".to_string()),
            "an existing module is not AnimaScript source: {inspect}"
        );
    }
    let verify = succeed(&["verify", text(&dir)]);
    assert_no_signature_codes(&verify["diagnostics"], "verify");

    let (bytes, _) = export_file(&dir).expect("export");
    assert_eq!(
        bytes,
        fs::read(&source).unwrap(),
        "export must keep the module bytes and add no signature"
    );
}

#[test]
fn existing_animascript_screenshot_lists_no_signature_requirement() {
    if skip_playback("AnimaScript signature rows") {
        return;
    }
    let (_, json) = screenshot(&animascript_fixture());
    assert_no_signature_codes(&json["result"]["signatures"], "screenshot signatures");
}

#[test]
fn runtime_build_includes_the_wasm_vm_beside_luau() {
    let script = fs::read_to_string(repo_root().join("scripts/build-runtime.sh")).unwrap();
    let commands: String = script
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        commands.contains("--scripting_vm=both") || commands.contains("--scripting_vm both"),
        "scripts/build-runtime.sh builds the Luau VM only, so AnimaScript modules cannot run"
    );
    assert!(
        !commands.contains("--with_rive_test_signature"),
        "a playback build must not trust the public test key"
    );
}

#[test]
fn mixed_animascript_and_luau_file_keeps_its_luau_playing() {
    if skip_playback("mixed AnimaScript and Luau playback") {
        return;
    }
    let (luau_alone, _) = screenshot(&luau_fixture());
    let silent = write_temp_riv(
        "no-luau",
        without_contents_of(riv(&luau_fixture()), SCRIPT_ASSET),
    );
    assert_ne!(
        luau_alone,
        screenshot(&silent).0,
        "the Luau fixture frame must depend on its script"
    );

    for module_first in [false, true] {
        let order = if module_first {
            "module before Luau"
        } else {
            "Luau before module"
        };
        let mixed = write_temp_riv("mixed", mixed_file(module_first));

        let (frame, json) = screenshot(&mixed);
        assert!(
            frame == luau_alone,
            "{order}: the Luau script stopped playing in the mixed file"
        );
        let signatures = codes(&json["result"]["signatures"]);
        assert!(
            signatures.contains(&"signature.luau".to_string()),
            "{order}: the Luau half is still Luau: {signatures:?}"
        );

        let (frame, _) = screenshot(&import_as_project(&mixed, "main"));
        assert!(
            pixels_of(&frame, TRIANGLE) > 1_000,
            "{order}: the AnimaScript half did not play"
        );
    }
}

#[test]
fn script_fetch_is_a_manifest_flag_the_parser_accepts() {
    let scene = "<Rive version=\"1\" kind=\"fragment\">\n  <Artboard name=\"Main\" width=\"10\" height=\"10\"/>\n</Rive>\n";
    for value in ["false", "true"] {
        let manifest = format!("{MANIFEST}enable_fetch = {value}\n");
        let dir = project("fetch", scene, &[], &manifest);
        let (code, json) = shoal(&["verify", text(&dir)]);
        assert_eq!(code, 0, "enable_fetch = {value} under [scripts]: {json}");
    }
    let dir = temp_dir("created").join("proj");
    succeed(&["create", text(&dir)]);
    let manifest = fs::read_to_string(dir.join("shoal.toml")).unwrap();
    assert!(
        !manifest.contains("enable_fetch = true"),
        "script fetch stays off until the project enables it"
    );
}

#[test]
fn script_schema_rows_match_the_freeze() {
    type Rows = &'static [(&'static str, u64, &'static str)];
    let expected: &[(&str, u64, Rows)] = &[
        (
            "ScriptAsset",
            529,
            &[
                ("name", 203, "string"),
                ("folderPath", 926, "string"),
                ("generatorFunctionRef", 893, "uint"),
                ("isModule", 914, "bool"),
                ("serializedImplementedMethods", 1022, "uint"),
            ],
        ),
        (
            "ScriptModuleAsset",
            1071,
            &[("name", 203, "string"), ("language", 1087, "uint")],
        ),
        ("ScriptedDrawable", 603, &[("scriptAssetId", 848, "id")]),
        ("ScriptedLayout", 637, &[("scriptAssetId", 848, "id")]),
        (
            "ScriptedDataConverter",
            629,
            &[("scriptAssetId", 892, "id")],
        ),
        ("ScriptedPathEffect", 640, &[("scriptAssetId", 912, "id")]),
        (
            "ScriptedListenerAction",
            646,
            &[("scriptAssetId", 930, "id")],
        ),
        (
            "ScriptedTransitionCondition",
            647,
            &[("scriptAssetId", 931, "id")],
        ),
        (
            "ScriptedTransition",
            110,
            &[
                ("scriptAssetId", 848, "id"),
                ("activeComponentId", 273, "id"),
                ("listSource", 414, "id"),
            ],
        ),
        (
            "ScriptedInterpolator",
            972,
            &[("scriptAssetId", 1015, "id")],
        ),
        (
            "ScriptInputNumber",
            611,
            &[("name", 4, "string"), ("propertyValue", 243, "float")],
        ),
        (
            "ScriptInputString",
            627,
            &[("name", 4, "string"), ("propertyValue", 246, "string")],
        ),
        (
            "ScriptInputBoolean",
            631,
            &[("name", 4, "string"), ("propertyValue", 245, "bool")],
        ),
        (
            "ScriptInputColor",
            626,
            &[("name", 4, "string"), ("propertyValue", 836, "color")],
        ),
        (
            "ScriptInputTrigger",
            618,
            &[("name", 4, "string"), ("propertyValue", 870, "uint")],
        ),
        (
            "ScriptInputViewModelProperty",
            612,
            &[("name", 4, "string"), ("dataBindPathIds", 866, "bytes")],
        ),
        (
            "ScriptInputArtboard",
            621,
            &[("name", 4, "string"), ("artboardId", 876, "id")],
        ),
        (
            "ScriptInputBytes",
            195,
            &[("name", 4, "string"), ("propertyValue", 1135, "bytes")],
        ),
        (
            "ScriptInputComponent",
            199,
            &[("name", 4, "string"), ("componentId", 1138, "id")],
        ),
        (
            "ScriptInputVector",
            205,
            &[
                ("name", 4, "string"),
                ("x", 1144, "float"),
                ("y", 1145, "float"),
                ("z", 1146, "float"),
            ],
        ),
        (
            "ScriptExport",
            198,
            &[("name", 4, "string"), ("bytes", 1136, "bytes")],
        ),
    ];
    let mut missing = Vec::new();
    for (name, type_key, properties) in expected {
        let json = succeed(&["schema", name]);
        let row = &json["result"]["types"][0];
        if row["name"] != *name || row["type_key"] != *type_key {
            missing.push(format!("{name} ({type_key})"));
            continue;
        }
        for (property, key, kind) in *properties {
            let found = row["properties"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["name"] == *property && p["key"] == *key && p["kind"] == *kind);
            if !found {
                missing.push(format!("{name}.{property} = {key} ({kind})"));
            }
        }
    }
    assert!(missing.is_empty(), "missing schema rows: {missing:#?}");
}
