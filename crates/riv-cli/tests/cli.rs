use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_rive-stack"))
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rive-stack-cli-{label}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn create_verify_export_are_deterministic_and_offline() {
    let dir = temp_dir("loop");
    let project = dir.join("proj");
    let status = Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap();
    assert!(status.success());
    assert!(project.join("AGENTS.md").exists());

    let inspect = Command::new(bin())
        .args(["inspect", project.to_str().unwrap(), "--format=json"])
        .output()
        .unwrap();
    assert!(inspect.status.success(), "{}", String::from_utf8_lossy(&inspect.stderr));
    let inspect_json: serde_json::Value =
        serde_json::from_str(String::from_utf8(inspect.stdout).unwrap().trim()).unwrap();
    assert_eq!(inspect_json["ok"], true);
    assert_eq!(inspect_json["command"], "inspect");

    let schema = Command::new(bin())
        .args(["schema", "Rectangle", "--format=json"])
        .output()
        .unwrap();
    assert!(schema.status.success(), "{}", String::from_utf8_lossy(&schema.stderr));
    let schema_json: serde_json::Value =
        serde_json::from_str(String::from_utf8(schema.stdout).unwrap().trim()).unwrap();
    assert_eq!(schema_json["ok"], true);
    assert_eq!(schema_json["command"], "schema");

    let verify = Command::new(bin())
        .args(["verify", project.to_str().unwrap(), "--format=json"])
        .output()
        .unwrap();
    assert!(verify.status.success(), "{}", String::from_utf8_lossy(&verify.stderr));
    let stdout = String::from_utf8(verify.stdout).unwrap();
    let value: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(value["ok"], true);
    assert_eq!(value["command"], "verify");
    assert!(value["diagnostics"].is_array());

    let a = dir.join("a.riv");
    let b = dir.join("b.riv");
    assert!(Command::new(bin())
        .args(["export", project.to_str().unwrap(), "--output", a.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    assert!(Command::new(bin())
        .args(["export", project.to_str().unwrap(), "--output", b.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    assert_eq!(fs::read(&a).unwrap(), fs::read(&b).unwrap());

    let bytes = fs::read(&a).unwrap();
    assert!(bytes.starts_with(b"RIVE"));
    let file = riv_format::read_riv(&bytes).unwrap();
    assert!(riv_format::splash_findings(&file).is_empty());
    assert!(!file.objects.iter().any(|o| o.type_key == riv_format::TYPE_MANIFEST_ASSET));
}

#[test]
fn usage_error_exits_2() {
    let output = Command::new(bin()).arg("not-a-command").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let help = Command::new(bin()).arg("--help").output().unwrap();
    assert_eq!(help.status.code(), Some(0));
}

#[test]
fn verify_error_exits_1() {
    let dir = temp_dir("bad");
    let project = dir.join("proj");
    Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap();
    fs::write(project.join("scene/main.rml"), "<Rive version=\"1\" kind=\"fragment\"></Rive>\n").unwrap();
    let output = Command::new(bin())
        .args(["verify", project.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn json_failure_includes_error_message() {
    let output = Command::new(bin())
        .args(["inspect", "/no/such/rive-stack-project", "--format=json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let json: serde_json::Value =
        serde_json::from_str(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
    assert_eq!(json["ok"], false);
    assert_eq!(json["command"], "inspect");
    let diagnostics = json["diagnostics"].as_array().expect("diagnostics array");
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic["message"]
            .as_str()
            .map(|message| !message.is_empty())
            .unwrap_or(false)),
        "JSON failure should include the error: {json}"
    );
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic["message"] != "inspected"),
        "failed inspect must not report the success text: {json}"
    );
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic["message"]
            .as_str()
            .map(|message| message.contains("inspect failed") || message.contains("manifest"))
            .unwrap_or(false)),
        "failed inspect diagnostic should describe the failure: {json}"
    );
}

#[test]
fn import_preserves_fixture() {
    let dir = temp_dir("import");
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/corpus/paintless_trim.riv");
    let project = dir.join("imported");
    let output = Command::new(bin())
        .args([
            "import",
            fixture.to_str().unwrap(),
            "--project",
            project.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(project.join("preserved/source.riv").exists());
    let exported = dir.join("round.riv");
    assert!(Command::new(bin())
        .args([
            "export",
            project.to_str().unwrap(),
            "--output",
            exported.to_str().unwrap()
        ])
        .status()
        .unwrap()
        .success());
    let original = riv_format::read_riv(&fs::read(&fixture).unwrap()).unwrap();
    let round = riv_format::read_riv(&fs::read(&exported).unwrap()).unwrap();
    assert_eq!(original.objects, round.objects);
    assert_eq!(fs::read(&fixture).unwrap(), fs::read(&exported).unwrap());
}

#[test]
fn help_lists_phase2_commands() {
    let help = Command::new(bin()).arg("--help").output().unwrap();
    assert!(help.status.success());
    let text = String::from_utf8(help.stdout).unwrap();
    for command in [
        "create",
        "verify",
        "inspect",
        "schema",
        "export",
        "screenshot",
        "import",
        "sheet",
        "drive",
        "preview",
    ] {
        assert!(text.contains(command), "missing {command} in help");
    }
    for later in ["data-dump", "semantics"] {
        assert!(
            !text.lines().any(|line| line.trim_start().starts_with(later)),
            "later-phase command {later} should not be in Phase 2 help:\n{text}"
        );
    }
}

#[test]
fn create_writes_manifest_scene_and_agents() {
    let dir = temp_dir("create");
    let project = dir.join("proj");
    let output = Command::new(bin())
        .args(["create", project.to_str().unwrap(), "--format=json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let json: serde_json::Value =
        serde_json::from_str(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
    assert_eq!(json["ok"], true);
    assert_eq!(json["command"], "create");
    assert!(project.join("rive-stack.toml").exists());
    assert!(project.join("scene/main.rml").exists());
    assert!(project.join("AGENTS.md").exists());
    assert!(project.join("assets").is_dir());
}

#[test]
fn verify_does_not_write_files() {
    let dir = temp_dir("verify-ro");
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    let before = snapshot(&project);
    assert!(Command::new(bin())
        .args(["verify", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    assert_eq!(snapshot(&project), before);
}

#[test]
fn inspect_reads_exported_riv() {
    let dir = temp_dir("inspect-riv");
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    let riv = dir.join("out.riv");
    assert!(Command::new(bin())
        .args([
            "export",
            project.to_str().unwrap(),
            "--output",
            riv.to_str().unwrap()
        ])
        .status()
        .unwrap()
        .success());
    let output = Command::new(bin())
        .args(["inspect", riv.to_str().unwrap(), "--format=json"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let json: serde_json::Value =
        serde_json::from_str(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
    assert_eq!(json["ok"], true);
    assert_eq!(json["command"], "inspect");
}

#[test]
fn schema_search_json() {
    let output = Command::new(bin())
        .args(["schema", "--search", "color", "--format=json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let json: serde_json::Value =
        serde_json::from_str(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
    assert_eq!(json["ok"], true);
    let types = json["result"]["types"].as_array().expect("types");
    assert!(types.iter().any(|ty| ty["name"] == "SolidColor"));
}

#[test]
fn export_requires_output_flag() {
    let output = Command::new(bin()).args(["export", "."]).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn export_refuses_splash_artboard_name() {
    let dir = temp_dir("splash");
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    let scene = fs::read_to_string(project.join("scene/main.rml")).unwrap();
    fs::write(
        project.join("scene/main.rml"),
        scene.replace("name=\"Main\"", "name=\"Rive Splash\""),
    )
    .unwrap();
    fs::write(
        project.join("rive-stack.toml"),
        "default_artboard = \"Rive Splash\"\n",
    )
    .unwrap();
    let riv = dir.join("splash.riv");
    let output = Command::new(bin())
        .args([
            "export",
            project.to_str().unwrap(),
            "--output",
            riv.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(!riv.exists());
    let json: serde_json::Value =
        serde_json::from_str(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
    assert_eq!(json["ok"], false);
}

#[test]
fn starter_export_is_splash_free_under_narrowed_rule() {
    let dir = temp_dir("starter-splash");
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    let riv = dir.join("starter.riv");
    assert!(Command::new(bin())
        .args([
            "export",
            project.to_str().unwrap(),
            "--output",
            riv.to_str().unwrap()
        ])
        .status()
        .unwrap()
        .success());
    let file = riv_format::read_riv(&fs::read(&riv).unwrap()).unwrap();
    assert!(riv_format::splash_findings(&file).is_empty());
    assert!(!file
        .objects
        .iter()
        .any(|object| object.type_key == riv_format::TYPE_MANIFEST_ASSET));
}

#[test]
fn import_export_preserves_text_language_no_assets() {
    import_export_keeps_objects("text_language_no_assets.riv");
}

#[test]
fn import_export_preserves_watermark_playback_test() {
    import_export_keeps_objects("watermark_playback_test.riv");
}

fn import_export_keeps_objects(name: &str) {
    let dir = temp_dir(name);
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/corpus")
        .join(name);
    let project = dir.join("imported");
    let imported = Command::new(bin())
        .args([
            "import",
            fixture.to_str().unwrap(),
            "--project",
            project.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(
        imported.status.success(),
        "{}",
        String::from_utf8_lossy(&imported.stderr)
    );
    let exported = dir.join("round.riv");
    let output = Command::new(bin())
        .args([
            "export",
            project.to_str().unwrap(),
            "--output",
            exported.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "export of {name} failed: {} {}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    let original = riv_format::read_riv(&fs::read(&fixture).unwrap()).unwrap();
    let round = riv_format::read_riv(&fs::read(&exported).unwrap()).unwrap();
    assert_eq!(original.objects, round.objects, "{name} lost objects");
}

#[test]
fn import_missing_file_json_includes_error() {
    let dir = temp_dir("import-missing");
    let output = Command::new(bin())
        .args([
            "import",
            dir.join("missing.riv").to_str().unwrap(),
            "--project",
            dir.join("proj").to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let json: serde_json::Value =
        serde_json::from_str(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
    assert_eq!(json["ok"], false);
    assert_eq!(json["command"], "import");
    assert!(json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .any(|diagnostic| diagnostic["message"].as_str().unwrap_or("").len() > 0));
}

#[test]
fn large_fixture_import_export_is_byte_identical() {
    let dir = temp_dir("large");
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/corpus/text_effect_opacity_buckets.riv");
    let project = dir.join("imported");
    assert!(Command::new(bin())
        .args([
            "import",
            fixture.to_str().unwrap(),
            "--project",
            project.to_str().unwrap()
        ])
        .status()
        .unwrap()
        .success());
    let exported = dir.join("round.riv");
    assert!(Command::new(bin())
        .args([
            "export",
            project.to_str().unwrap(),
            "--output",
            exported.to_str().unwrap()
        ])
        .status()
        .unwrap()
        .success());
    assert_eq!(fs::read(&fixture).unwrap(), fs::read(&exported).unwrap());
}

fn snapshot(root: &PathBuf) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                files.push((
                    path.strip_prefix(root).unwrap().display().to_string(),
                    fs::read(&path).unwrap(),
                ));
            }
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    files
}
