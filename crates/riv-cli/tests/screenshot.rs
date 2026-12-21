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
    assert_eq!(json["result"]["width"], 400);
    assert_eq!(json["result"]["height"], 400);
    let decoder = png::Decoder::new(std::io::Cursor::new(&bytes));
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(info.width, 400);
    assert_eq!(info.height, 400);
    let colors: std::collections::BTreeSet<_> = pixels[..info.buffer_size()]
        .chunks_exact(4)
        .map(|px| (px[0], px[1], px[2], px[3]))
        .collect();
    assert!(
        colors.len() > 1,
        "screenshot should contain the starter fill, not a blank frame"
    );
    assert!(colors.iter().any(|px| px.0 == 51 && px.1 == 102 && px.2 == 255));

    let again = dir.join("again.png");
    assert!(Command::new(bin())
        .args([
            "screenshot",
            project.to_str().unwrap(),
            "--output",
            again.to_str().unwrap()
        ])
        .status()
        .unwrap()
        .success());
    assert_eq!(fs::read(&png).unwrap(), fs::read(&again).unwrap());
}

#[test]
fn screenshot_honors_explicit_size() {
    if !riv_player::Player::runtime_linked() {
        return;
    }
    let (dir, project) = temp_project();
    let png_path = dir.join("small.png");
    let output = Command::new(bin())
        .args([
            "screenshot",
            project.to_str().unwrap(),
            "--output",
            png_path.to_str().unwrap(),
            "--width",
            "64",
            "--height",
            "64",
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let json: serde_json::Value =
        serde_json::from_str(String::from_utf8_lossy(&output.stdout).trim()).unwrap();
    assert_eq!(json["result"]["width"], 64);
    assert_eq!(json["result"]["height"], 64);
}

#[test]
fn screenshot_extreme_size_returns_error() {
    let (dir, project) = temp_project();
    let png = dir.join("huge.png");
    let output = Command::new(bin())
        .args([
            "screenshot",
            project.to_str().unwrap(),
            "--output",
            png.to_str().unwrap(),
            "--width",
            "4294967295",
            "--height",
            "4294967295",
            "--format=json",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(!png.exists());
    let json: serde_json::Value =
        serde_json::from_str(String::from_utf8_lossy(&output.stdout).trim()).unwrap();
    assert_eq!(json["ok"], false);
    let diagnostics = json["diagnostics"].as_array().expect("diagnostics array");
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic["message"]
            .as_str()
            .unwrap_or("")
            .contains("exceeds")
            || diagnostic["message"]
                .as_str()
                .unwrap_or("")
                .contains("too large")),
        "extreme screenshot size should be a normal error: {json}"
    );

    let wide = Command::new(bin())
        .args([
            "screenshot",
            project.to_str().unwrap(),
            "--output",
            dir.join("wide.png").to_str().unwrap(),
            "--width",
            "4294967295",
            "--height",
            "2",
            "--format=json",
        ])
        .output()
        .unwrap();
    assert_eq!(wide.status.code(), Some(1));
}

#[test]
fn screenshot_missing_project_fails() {
    let dir = std::env::temp_dir().join(format!(
        "rive-stack-shot-missing-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    let png = dir.join("out.png");
    let output = Command::new(bin())
        .args([
            "screenshot",
            dir.join("nope").to_str().unwrap(),
            "--output",
            png.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!png.exists());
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
