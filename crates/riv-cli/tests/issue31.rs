//! Issue 31 acceptance checks: a layout plus data-binding project exports,
//! plays, and dumps data; Phase 1 through Phase 3 loops still work; and the
//! release is ready to tag as v0.4.0 without dropping earlier release notes.
//!
//! These tests do not bump the version, write the release, or create the tag.

use riv_format::{read_riv, splash_findings};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const TYPE_LAYOUT_COMPONENT: u16 = 409;
const TYPE_VIEW_MODEL: u16 = 435;
const TYPE_DATA_BIND: u16 = 446;
const TYPE_DATA_BIND_CONTEXT: u16 = 447;

const LEFT: (u8, u8, u8) = (204, 34, 51);
const RIGHT: (u8, u8, u8) = (34, 102, 204);

const STARTER_LEN: usize = 142;
const STARTER_SHA256: &str = "42f43cfda6cb8d5c2bc9c584d89509447881f19ffd2283dad708036ea3a029a0";

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_shoal"))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> PathBuf {
    repo_root().join("fixtures").join(name)
}

fn example(name: &str) -> PathBuf {
    repo_root().join("examples").join(name)
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shoal-issue31-{label}-{}",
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

fn stdout_text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn json_ok(output: &Output, command: &str) -> serde_json::Value {
    let stdout = stdout_text(output);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap_or_else(|err| {
        panic!(
            "{command} must write one JSON object: {err}; stdout={stdout}; stderr={}",
            String::from_utf8_lossy(&output.stderr)
        )
    });
    assert_eq!(
        json["ok"],
        true,
        "{command} failed: stdout={stdout} stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(json["command"], command);
    assert!(
        json["diagnostics"].is_array(),
        "{command} diagnostics must be an array: {json}"
    );
    json
}

fn verify_ok(project: &Path) -> serde_json::Value {
    let verify = run(&["verify", project.to_str().unwrap(), "--format=json"]);
    assert!(
        verify.status.success(),
        "verify failed for {}: {} {}",
        project.display(),
        String::from_utf8_lossy(&verify.stderr),
        stdout_text(&verify)
    );
    json_ok(&verify, "verify")
}

fn export_ok(project: &Path, output: &Path) -> Vec<u8> {
    let export = run(&[
        "export",
        project.to_str().unwrap(),
        "--output",
        output.to_str().unwrap(),
        "--format=json",
    ]);
    assert!(
        export.status.success(),
        "export failed for {}: {} {}",
        project.display(),
        String::from_utf8_lossy(&export.stderr),
        stdout_text(&export)
    );
    json_ok(&export, "export");
    let bytes = fs::read(output).unwrap();
    assert!(bytes.starts_with(b"RIVE"), "export must write a .riv file");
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
        "export must stay deterministic for {}",
        project.display()
    );
    let file = read_riv(&bytes).expect("exported .riv");
    assert!(
        splash_findings(&file).is_empty(),
        "export must stay splash-free for {}",
        project.display()
    );
    bytes
}

fn screenshot_ok(path: &Path, png: &Path) -> serde_json::Value {
    let shot = run(&[
        "screenshot",
        path.to_str().unwrap(),
        "--output",
        png.to_str().unwrap(),
        "--format=json",
    ]);
    assert!(
        shot.status.success(),
        "screenshot failed for {}: {} {}",
        path.display(),
        String::from_utf8_lossy(&shot.stderr),
        stdout_text(&shot)
    );
    json_ok(&shot, "screenshot");
    assert!(
        fs::metadata(png).unwrap().len() > 100,
        "screenshot stayed empty for {}",
        path.display()
    );
    let bytes = fs::read(png).unwrap();
    assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
    serde_json::json!({ "path": png.display().to_string() })
}

fn read_png(path: &Path) -> (u32, u32, Vec<u8>) {
    let bytes = fs::read(path).unwrap();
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

fn value_by_path<'a>(dump: &'a serde_json::Value, path: &str) -> &'a serde_json::Value {
    dump["result"]["values"]
        .as_array()
        .unwrap_or_else(|| panic!("data-dump values missing: {dump}"))
        .iter()
        .find(|item| item["path"].as_str() == Some(path))
        .unwrap_or_else(|| panic!("data-dump missing path {path}: {dump}"))
}

fn sha256_hex(bytes: &[u8]) -> String {
    use std::io::Write;
    let mut child = Command::new("sha256sum")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.as_mut().unwrap().write_all(bytes).unwrap();
    let out = child.wait_with_output().unwrap();
    String::from_utf8(out.stdout)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .to_string()
}

fn create_starter(dir: &Path) -> PathBuf {
    let project = dir.join("proj");
    assert!(run(&["create", project.to_str().unwrap()]).status.success());
    project
}

fn workspace_package_version() -> String {
    let text = fs::read_to_string(repo_root().join("Cargo.toml")).unwrap();
    let mut in_package = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == "[workspace.package]" {
            in_package = true;
            continue;
        }
        if in_package && trimmed.starts_with('[') {
            break;
        }
        if in_package {
            if let Some(rest) = trimmed.strip_prefix("version") {
                return rest
                    .trim()
                    .trim_start_matches('=')
                    .trim()
                    .trim_matches('"')
                    .to_string();
            }
        }
    }
    panic!("Cargo.toml is missing [workspace.package] version");
}

fn lock_crate_version(name: &str) -> String {
    let text = fs::read_to_string(repo_root().join("Cargo.lock")).unwrap();
    let needle = format!("name = \"{name}\"");
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if line.trim() == needle {
            let version = lines
                .next()
                .unwrap_or_else(|| panic!("Cargo.lock missing version for {name}"));
            let trimmed = version.trim();
            let value = trimmed
                .strip_prefix("version = \"")
                .and_then(|rest| rest.strip_suffix('"'))
                .unwrap_or_else(|| panic!("Cargo.lock version line for {name}: {trimmed}"));
            return value.to_string();
        }
    }
    panic!("Cargo.lock is missing crate {name}");
}

fn changelog_section<'a>(notes: &'a str, heading: &str) -> &'a str {
    let start = notes
        .find(heading)
        .unwrap_or_else(|| panic!("CHANGELOG.md is missing {heading}"));
    let rest = &notes[start + heading.len()..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn layout_and_data_binding_project_exports_plays_and_dumps_data() {
    let project = fixture("phase4-release-layout-data");
    let verify = verify_ok(&project);
    let diagnostics = verify["diagnostics"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(
        diagnostics.iter().all(|item| {
            let code = item["code"].as_str().unwrap_or("");
            let message = item["message"].as_str().unwrap_or("");
            code != "rml.unknown_type"
                && code != "rml.uncompiled"
                && !message.contains("LayoutComponent")
                && !message.contains("ViewModel")
                && !message.contains("DataBind")
        }),
        "layout and data-binding RML must compile as known types: {diagnostics:?}"
    );

    let inspect = json_ok(
        &run(&["inspect", project.to_str().unwrap(), "--format=json"]),
        "inspect",
    );
    let keys: Vec<u64> = inspect["result"]["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|object| object["type_key"].as_u64().unwrap())
        .collect();
    assert!(
        keys.contains(&u64::from(TYPE_LAYOUT_COMPONENT)),
        "inspect should list LayoutComponent 409, got {keys:?}"
    );
    assert!(
        keys.contains(&u64::from(TYPE_VIEW_MODEL)),
        "inspect should list ViewModel 435, got {keys:?}"
    );
    assert!(
        keys.contains(&u64::from(TYPE_DATA_BIND))
            || keys.contains(&u64::from(TYPE_DATA_BIND_CONTEXT)),
        "inspect should list a data bind, got {keys:?}"
    );

    let dir = temp_dir("layout-data");
    let riv = dir.join("layout-data.riv");
    let bytes = export_ok(&project, &riv);
    let exported: Vec<u16> = read_riv(&bytes)
        .unwrap()
        .objects
        .iter()
        .map(|object| object.type_key)
        .collect();
    assert!(
        exported.contains(&TYPE_LAYOUT_COMPONENT),
        "exported .riv should contain LayoutComponent, got {exported:?}"
    );
    assert!(
        exported.contains(&TYPE_VIEW_MODEL),
        "exported .riv should contain ViewModel, got {exported:?}"
    );
    assert!(
        exported.contains(&TYPE_DATA_BIND) || exported.contains(&TYPE_DATA_BIND_CONTEXT),
        "exported .riv should contain a data bind, got {exported:?}"
    );

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping layout playback and data-dump: MIT runtime is not linked");
        return;
    }

    let project_png = dir.join("project.png");
    let file_png = dir.join("file.png");
    screenshot_ok(&project, &project_png);
    screenshot_ok(&riv, &file_png);
    for png in [&project_png, &file_png] {
        let (width, height, pixels) = read_png(png);
        assert_eq!((width, height), (400, 200));
        let left = pixel(&pixels, width, 80, 100);
        assert!(
            near(left, LEFT),
            "row layout should place the left child on the left, got {left:?} in {}",
            png.display()
        );
        let mut saw_right = false;
        for x in 210..390 {
            if near(pixel(&pixels, width, x, 100), RIGHT) {
                saw_right = true;
                break;
            }
        }
        assert!(
            saw_right,
            "bound layout child should play on the right half of {}",
            png.display()
        );
    }

    let dump = run(&[
        "data-dump",
        project.to_str().unwrap(),
        "--artboard",
        "Main",
        "--instance",
        "Default",
        "--time",
        "0",
        "--format=json",
    ]);
    assert!(
        dump.status.success(),
        "data-dump should print bound values: stdout={} stderr={}",
        stdout_text(&dump),
        String::from_utf8_lossy(&dump.stderr)
    );
    let json = json_ok(&dump, "data-dump");
    assert_eq!(json["result"]["artboard"], "Main");
    assert_eq!(json["result"]["viewModel"], "Meter");
    assert_eq!(json["result"]["instance"], "Default");
    let level = value_by_path(&json, "level");
    assert_eq!(level["type"], "number");
    assert_eq!(level["value"].as_f64(), Some(160.0));
    let label = value_by_path(&json, "label");
    assert_eq!(label["type"], "string");
    assert_eq!(label["value"], "Shoal");

    let from_riv = run(&[
        "data-dump",
        riv.to_str().unwrap(),
        "--artboard",
        "Main",
        "--instance",
        "Default",
        "--format=json",
    ]);
    let riv_json = json_ok(&from_riv, "data-dump");
    assert_eq!(
        value_by_path(&riv_json, "level")["value"].as_f64(),
        Some(160.0)
    );
    assert_eq!(value_by_path(&riv_json, "label")["value"], "Shoal");
}

#[test]
fn phase1_loop_still_works() {
    let dir = temp_dir("phase1");
    let project = create_starter(&dir);
    assert!(project.join("AGENTS.md").exists());
    assert!(project.join("shoal.toml").exists());

    json_ok(
        &run(&["verify", project.to_str().unwrap(), "--format=json"]),
        "verify",
    );
    json_ok(
        &run(&["inspect", project.to_str().unwrap(), "--format=json"]),
        "inspect",
    );
    let schema = json_ok(&run(&["schema", "Rectangle", "--format=json"]), "schema");
    assert_eq!(schema["result"]["types"][0]["name"], "Rectangle");

    let riv = dir.join("starter.riv");
    let bytes = export_ok(&project, &riv);
    assert_eq!(bytes.len(), STARTER_LEN);
    assert_eq!(sha256_hex(&bytes), STARTER_SHA256);

    let imported = dir.join("imported");
    let corpus = repo_root().join("testdata/corpus/text_language_no_assets.riv");
    json_ok(
        &run(&[
            "import",
            corpus.to_str().unwrap(),
            "--project",
            imported.to_str().unwrap(),
            "--format=json",
        ]),
        "import",
    );
    let round = dir.join("round.riv");
    export_ok(&imported, &round);
    assert_eq!(
        fs::read(&corpus).unwrap(),
        fs::read(&round).unwrap(),
        "Phase 1 import and export must stay byte-identical"
    );

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping Phase 1 screenshot: MIT runtime is not linked");
        return;
    }
    let png = dir.join("starter.png");
    screenshot_ok(&project, &png);
    let (width, height, pixels) = read_png(&png);
    assert_eq!((width, height), (400, 400));
    assert!(
        pixels
            .chunks_exact(4)
            .any(|px| px[0] == 51 && px[1] == 102 && px[2] == 255),
        "Phase 1 starter screenshot should keep the blue fill"
    );
}

#[test]
fn phase2_loop_still_works() {
    let image = example("16-image");
    verify_ok(&image);
    let dir = temp_dir("phase2");
    let riv = dir.join("image.riv");
    export_ok(&image, &riv);

    let starter = create_starter(&dir);
    json_ok(
        &run(&["verify", starter.to_str().unwrap(), "--format=json"]),
        "verify",
    );

    let preview = run(&[
        "preview",
        starter.to_str().unwrap(),
        "--set",
        "Color",
        "colorValue",
        "FF00AA00",
        "--save",
        "--format=json",
    ]);
    json_ok(&preview, "preview");
    let text = fs::read_to_string(starter.join("scene/main.rml")).unwrap();
    assert!(
        text.contains("FF00AA00"),
        "Phase 2 preview small edit must round-trip to text"
    );

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping Phase 2 sheet, drive, and screenshot: MIT runtime is not linked");
        return;
    }

    let image_png = dir.join("image.png");
    screenshot_ok(&image, &image_png);
    screenshot_ok(&riv, &dir.join("image-file.png"));

    let sheet = dir.join("sheet.png");
    let sheet_out = run(&[
        "sheet",
        starter.to_str().unwrap(),
        "--output",
        sheet.to_str().unwrap(),
        "--frames",
        "4",
        "--columns",
        "4",
        "--format=json",
    ]);
    json_ok(&sheet_out, "sheet");
    assert!(fs::metadata(&sheet).unwrap().len() > 100);

    let script = dir.join("drive.txt");
    fs::write(&script, "pointer move 200 200\npointer down 200 200\n").unwrap();
    let frame = dir.join("drive.png");
    let drive = run(&[
        "drive",
        starter.to_str().unwrap(),
        "--script",
        script.to_str().unwrap(),
        "--output",
        frame.to_str().unwrap(),
        "--format=json",
    ]);
    let drive_json = json_ok(&drive, "drive");
    assert_eq!(drive_json["result"]["hit"], true);
    assert_eq!(drive_json["result"]["hitName"], "Box");
}

#[test]
fn phase3_loop_still_works() {
    let ease = example("21-ease");
    let click = example("22-click");
    let keys = example("23-keys");
    verify_ok(&ease);
    verify_ok(&click);
    verify_ok(&keys);

    let dir = temp_dir("phase3");
    export_ok(&ease, &dir.join("ease.riv"));
    export_ok(&click, &dir.join("click.riv"));
    export_ok(&keys, &dir.join("keys.riv"));

    let inspect = json_ok(
        &run(&["inspect", click.to_str().unwrap(), "--format=json"]),
        "inspect",
    );
    let types: Vec<u64> = inspect["result"]["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|object| object["type_key"].as_u64().unwrap())
        .collect();
    assert!(
        types.contains(&53),
        "Phase 3 inspect should list a state machine: {types:?}"
    );

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping Phase 3 sheet and drive: MIT runtime is not linked");
        return;
    }

    let sheet = dir.join("ease-sheet.png");
    let sheet_out = run(&[
        "sheet",
        ease.to_str().unwrap(),
        "--output",
        sheet.to_str().unwrap(),
        "--animation",
        "slide",
        "--frames",
        "4",
        "--columns",
        "4",
        "--format=json",
    ]);
    json_ok(&sheet_out, "sheet");
    assert!(fs::metadata(&sheet).unwrap().len() > 100);

    let before = dir.join("click-before.png");
    let after = dir.join("click-after.png");
    screenshot_ok(&click, &before);
    let script = dir.join("click.txt");
    fs::write(
        &script,
        "pointer down 80 200\npointer up 80 200\ntime 0.4\n",
    )
    .unwrap();
    let drive = run(&[
        "drive",
        click.to_str().unwrap(),
        "--script",
        script.to_str().unwrap(),
        "--output",
        after.to_str().unwrap(),
        "--format=json",
    ]);
    json_ok(&drive, "drive");
    assert_ne!(
        fs::read(&before).unwrap(),
        fs::read(&after).unwrap(),
        "Phase 3 pointer drive must still change the click example"
    );

    let key_before = dir.join("key-before.png");
    let key_after = dir.join("key-after.png");
    screenshot_ok(&keys, &key_before);
    let key_script = dir.join("keys.txt");
    fs::write(
        &key_script,
        fs::read_to_string(keys.join("drive.txt")).unwrap(),
    )
    .unwrap();
    let key_drive = run(&[
        "drive",
        keys.to_str().unwrap(),
        "--script",
        key_script.to_str().unwrap(),
        "--output",
        key_after.to_str().unwrap(),
        "--format=json",
    ]);
    json_ok(&key_drive, "drive");
    assert_ne!(
        fs::read(&key_before).unwrap(),
        fs::read(&key_after).unwrap(),
        "Phase 3 keyboard drive must still change the keys example"
    );
}

#[test]
fn release_is_ready_to_tag_v0_4_0() {
    let version = workspace_package_version();
    assert_eq!(
        version, "0.4.0",
        "workspace version must be 0.4.0 before tagging v0.4.0, got {version}"
    );
    for name in [
        "riv-cli",
        "riv-editor",
        "riv-format",
        "riv-player",
        "riv-project",
        "riv-runtime",
    ] {
        let locked = lock_crate_version(name);
        assert_eq!(
            locked, "0.4.0",
            "Cargo.lock {name} must be 0.4.0, got {locked}"
        );
    }

    let notes = fs::read_to_string(repo_root().join("CHANGELOG.md")).unwrap();
    assert!(
        notes.contains("## 0.4.0"),
        "CHANGELOG.md must add release notes for 0.4.0"
    );
    let section = changelog_section(&notes, "## 0.4.0").to_ascii_lowercase();
    assert!(
        section.contains("layout"),
        "0.4.0 release notes must mention layout: {section}"
    );
    assert!(
        section.contains("data"),
        "0.4.0 release notes must mention data binding: {section}"
    );
    let v040 = notes.find("## 0.4.0").unwrap();
    let v030 = notes
        .find("## 0.3.0")
        .expect("earlier 0.3.0 release notes must stay in CHANGELOG.md");
    assert!(
        v040 < v030,
        "0.4.0 notes must land above the earlier 0.3.0 notes"
    );
    for heading in ["## 0.3.0", "## 0.2.0", "## 0.1.0-alpha.1"] {
        assert!(
            notes.contains(heading),
            "earlier release notes {heading} must stay in CHANGELOG.md"
        );
    }
    let earlier = changelog_section(&notes, "## 0.3.0");
    assert!(
        earlier.to_ascii_lowercase().contains("phase 3") || earlier.contains("State machines"),
        "0.3.0 notes must stay intact: {earlier}"
    );

    let readme = fs::read_to_string(repo_root().join("README.md")).unwrap();
    assert!(
        readme.contains("v0.4.0"),
        "README.md must name the v0.4.0 release"
    );
    assert!(
        readme.contains("v0.3.0"),
        "README.md must keep the earlier v0.3.0 release available"
    );
}
