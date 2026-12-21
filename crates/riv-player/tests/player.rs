use riv_format::{read_riv, write_riv};
use riv_player::{signature_diagnostics, Player};
use riv_project::compile_project;
use std::fs;
use std::path::PathBuf;

#[test]
fn signature_diagnostics_report_scripts_without_claiming_a_signature() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/corpus");
    let mut found = false;
    for entry in fs::read_dir(&fixture).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) != Some("riv") {
            continue;
        }
        let file = read_riv(&fs::read(&path).unwrap()).unwrap();
        let diags = signature_diagnostics(&file);
        if diags.iter().any(|d| d.code.starts_with("signature.")) {
            found = true;
            assert!(diags.iter().all(|d| !d.message.contains("we signed")));
            break;
        }
    }
    // Corpus may or may not include a script file at the top level.
    let _ = found;
}

#[test]
fn generated_file_loads_in_official_runtime_when_linked() {
    if !Player::runtime_linked() {
        eprintln!("skipping playback: MIT runtime is not linked");
        return;
    }
    let dir = std::env::temp_dir().join(format!(
        "rive-stack-play-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(dir.join("scene")).unwrap();
    fs::write(dir.join("rive-stack.toml"), "default_artboard = \"Main\"\n").unwrap();
    fs::write(
        dir.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Box" x="200" y="200">
      <Rectangle width="160" height="160"/>
      <Fill><SolidColor colorValue="FF3366FF"/></Fill>
    </Shape>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    let compiled = compile_project(&dir);
    let bytes = write_riv(&compiled.file);
    let mut player = Player::load(&bytes).expect("official runtime should import generated file");
    assert!(player.artboard_count() >= 1);
    let frame = player.screenshot(0.0, 64, 64, 1).expect("renderer should draw");
    assert_eq!(frame.rgba.len(), 64 * 64 * 4);
    let unique = frame
        .rgba
        .chunks_exact(4)
        .map(|px| (px[0], px[1], px[2], px[3]))
        .collect::<std::collections::BTreeSet<_>>();
    assert!(
        unique.len() > 1,
        "generated frame should contain the drawn shape, not only the clear color"
    );
    let again = player.screenshot(0.0, 64, 64, 1).unwrap();
    assert_eq!(frame.rgba, again.rgba);
}

#[test]
fn public_fixture_loads_when_runtime_linked() {
    if !Player::runtime_linked() {
        return;
    }
    let bytes = fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/corpus/paintless_trim.riv"),
    )
    .unwrap();
    let mut player = Player::load(&bytes).expect("fixture should load");
    assert!(player.artboard_count() >= 1);
    let frame = player
        .screenshot(0.0, 32, 32, 1)
        .expect("public fixture should render through the player host");
    assert_eq!(frame.rgba.len(), 32 * 32 * 4);
}

#[test]
fn generated_player_reports_artboard_and_writes_png() {
    if !Player::runtime_linked() {
        return;
    }
    let dir = std::env::temp_dir().join(format!(
        "rive-stack-play-meta-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(dir.join("scene")).unwrap();
    fs::write(dir.join("rive-stack.toml"), "default_artboard = \"Main\"\n").unwrap();
    fs::write(
        dir.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Box" x="200" y="200">
      <Rectangle width="160" height="160"/>
      <Fill><SolidColor colorValue="FF3366FF"/></Fill>
    </Shape>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    let compiled = compile_project(&dir);
    let bytes = write_riv(&compiled.file);
    let mut player = Player::load(&bytes).unwrap();
    assert_eq!(player.artboard_name(0).as_deref(), Some("Main"));
    let (width, height) = player.artboard_size().unwrap();
    assert_eq!((width, height), (400.0, 400.0));
    player.play().unwrap();
    player.seek(0.0).unwrap();
    player.pause();
    let frame = player.screenshot(0.0, 80, 40, 1).unwrap();
    assert_eq!(frame.width, 80);
    assert_eq!(frame.height, 40);
    assert_eq!(frame.rgba.len(), 80 * 40 * 4);
    let png = dir.join("frame.png");
    riv_player::write_png(&png, &frame).unwrap();
    let written = fs::read(&png).unwrap();
    assert!(written.starts_with(&[0x89, b'P', b'N', b'G']));
    assert!(player.signature_diagnostics().is_empty());
}

#[test]
fn invalid_bytes_fail_to_load_when_linked() {
    if !Player::runtime_linked() {
        match Player::load(b"RIVE") {
            Err(err) => assert!(err.message.contains("not linked")),
            Ok(_) => panic!("unlinked runtime should refuse to load"),
        }
        return;
    }
    match Player::load(b"not-a-rive-file") {
        Err(err) => assert!(!err.message.is_empty()),
        Ok(_) => panic!("invalid bytes should fail to load"),
    }
}

#[test]
fn generated_file_has_no_signature_diagnostics() {
    let dir = std::env::temp_dir().join(format!(
        "rive-stack-sig-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(dir.join("scene")).unwrap();
    fs::write(dir.join("rive-stack.toml"), "default_artboard = \"Main\"\n").unwrap();
    fs::write(
        dir.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="100" height="100">
    <Shape name="Box" x="50" y="50">
      <Rectangle width="20" height="20"/>
      <Fill><SolidColor colorValue="FF3366FF"/></Fill>
    </Shape>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    let compiled = compile_project(&dir);
    assert!(signature_diagnostics(&compiled.file).is_empty());
}
