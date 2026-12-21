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
}
