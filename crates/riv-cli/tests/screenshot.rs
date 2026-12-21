use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_rive-stack"))
}

fn temp_project() -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "rive-stack-shot-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let project = dir.join("proj");
    fs::create_dir_all(&dir).unwrap();
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    (dir, project)
}

#[test]
fn screenshot_writes_png_when_runtime_linked() {
    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping screenshot: MIT runtime is not linked");
        return;
    }
    let (dir, project) = temp_project();
    let png = dir.join("out.png");
    let output = Command::new(bin())
        .args([
            "screenshot",
            project.to_str().unwrap(),
            "--output",
            png.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        panic!("screenshot failed: {err} {stdout}");
    }
    let json: serde_json::Value =
        serde_json::from_str(String::from_utf8_lossy(&output.stdout).trim()).unwrap();
    assert_eq!(json["ok"], true);
    assert_eq!(json["command"], "screenshot");
    assert!(json["diagnostics"].is_array());
    assert_eq!(json["result"]["path"], png.display().to_string());
    let bytes = fs::read(&png).unwrap();
    assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
}

#[test]
fn screenshot_json_failure_includes_error_when_runtime_unlinked() {
    if riv_player::Player::runtime_linked() {
        return;
    }
    let (dir, project) = temp_project();
    let png = dir.join("out.png");
    let output = Command::new(bin())
        .args([
            "screenshot",
            project.to_str().unwrap(),
            "--output",
            png.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: serde_json::Value =
        serde_json::from_str(String::from_utf8_lossy(&output.stdout).trim()).unwrap();
    assert_eq!(json["ok"], false);
    assert_eq!(json["command"], "screenshot");
    let diagnostics = json["diagnostics"].as_array().expect("diagnostics array");
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic["message"]
            .as_str()
            .unwrap_or("")
            .contains("not linked")),
        "unlinked screenshot JSON should include the runtime error: {json}"
    );
    assert!(!png.exists());
}
