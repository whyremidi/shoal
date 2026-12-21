use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_rive-stack"))
}

#[test]
fn screenshot_writes_png_when_runtime_linked() {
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
        if err.contains("not linked") || stdout.contains("not linked") {
            eprintln!("screenshot skipped: runtime not linked");
            return;
        }
        panic!("screenshot failed: {err} {stdout}");
    }
    let bytes = fs::read(&png).unwrap();
    assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
}
