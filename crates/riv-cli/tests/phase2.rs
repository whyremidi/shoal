use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_shoal"))
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shoal-phase2-{label}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn starter_export_bytes_stay_the_phase1_bytes() {
    let dir = temp_dir("starter");
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    let output = dir.join("starter.riv");
    assert!(Command::new(bin())
        .args([
            "export",
            project.to_str().unwrap(),
            "--output",
            output.to_str().unwrap(),
        ])
        .status()
        .unwrap()
        .success());
    let bytes = fs::read(&output).unwrap();
    assert_eq!(bytes.len(), 142);
    assert_eq!(
        sha256_hex(&bytes),
        "42f43cfda6cb8d5c2bc9c584d89509447881f19ffd2283dad708036ea3a029a0"
    );
}

#[test]
fn ellipse_and_timeline_verify() {
    let dir = temp_dir("ellipse");
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    fs::write(
        project.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400">
    <Shape name="Dot" x="80" y="200">
      <Ellipse width="80" height="80"/>
      <Fill><SolidColor colorValue="FFFF5533"/></Fill>
    </Shape>
    <LinearAnimation name="slide" fps="60" duration="60">
      <KeyedObject object="Dot">
        <KeyedProperty property="x">
          <KeyFrameDouble frame="0" value="80"/>
          <KeyFrameDouble frame="60" value="320"/>
        </KeyedProperty>
      </KeyedObject>
    </LinearAnimation>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    let verify = Command::new(bin())
        .args(["verify", project.to_str().unwrap(), "--format=json"])
        .output()
        .unwrap();
    assert!(verify.status.success(), "{}", String::from_utf8_lossy(&verify.stdout));
}

#[test]
fn preview_writes_color_back_to_text() {
    let dir = temp_dir("preview");
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    let preview = Command::new(bin())
        .args([
            "preview",
            project.to_str().unwrap(),
            "--set",
            "Color",
            "colorValue",
            "FF00AA00",
            "--save",
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(preview.status.success(), "{}", String::from_utf8_lossy(&preview.stderr));
    let text = fs::read_to_string(project.join("scene/main.rml")).unwrap();
    assert!(text.contains("FF00AA00"));
    let cli = dir.join("cli.riv");
    let editor = dir.join("editor.riv");
    assert!(Command::new(bin())
        .args(["export", project.to_str().unwrap(), "--output", cli.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    riv_editor::export_same(&project, &editor).unwrap();
    assert_eq!(fs::read(&cli).unwrap(), fs::read(&editor).unwrap());
}

#[test]
fn sheet_and_drive_write_png_when_runtime_linked() {
    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping sheet: MIT runtime is not linked");
        return;
    }
    let dir = temp_dir("sheet");
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    let sheet = dir.join("sheet.png");
    let status = Command::new(bin())
        .args([
            "sheet",
            project.to_str().unwrap(),
            "--output",
            sheet.to_str().unwrap(),
            "--frames",
            "4",
            "--columns",
            "4",
        ])
        .status()
        .unwrap();
    assert!(status.success());
    assert!(fs::metadata(&sheet).unwrap().len() > 100);

    let script = dir.join("drive.txt");
    fs::write(&script, "pointer move 200 200\npointer down 200 200\n").unwrap();
    let frame = dir.join("drive.png");
    let drive = Command::new(bin())
        .args([
            "drive",
            project.to_str().unwrap(),
            "--script",
            script.to_str().unwrap(),
            "--output",
            frame.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(drive.status.success(), "{}", String::from_utf8_lossy(&drive.stderr));
    let json: serde_json::Value = serde_json::from_slice(&drive.stdout).unwrap();
    assert_eq!(json["ok"], true);
    assert_eq!(json["result"]["hit"], true);
    assert_eq!(json["result"]["hitName"], "Box");

    fs::write(&script, "pointer down 10 10\n").unwrap();
    let miss = Command::new(bin())
        .args([
            "drive",
            project.to_str().unwrap(),
            "--script",
            script.to_str().unwrap(),
            "--output",
            frame.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    let miss_json: serde_json::Value = serde_json::from_slice(&miss.stdout).unwrap();
    assert_eq!(miss_json["result"]["hit"], false);
}

#[test]
fn authored_trim_screenshots_when_runtime_linked() {
    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping trim screenshot: MIT runtime is not linked");
        return;
    }
    let dir = temp_dir("trim");
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    fs::write(
        project.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="100" height="100">
    <Shape name="Box" x="50" y="50">
      <Rectangle width="40" height="40"/>
      <Stroke thickness="6">
        <SolidColor colorValue="FFFF0000"/>
        <TrimPath start="0.15" end="0.7"/>
      </Stroke>
    </Shape>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    let png = dir.join("trim.png");
    let shot = Command::new(bin())
        .args([
            "screenshot",
            project.to_str().unwrap(),
            "--output",
            png.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(
        shot.status.success(),
        "{}",
        String::from_utf8_lossy(&shot.stderr)
    );
    assert!(fs::metadata(&png).unwrap().len() > 100);
}

#[test]
fn image_paint_follow_path_input_and_shapes_screenshot_when_runtime_linked() {
    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping phase 2 playback screenshots: MIT runtime is not linked");
        return;
    }
    let dir = temp_dir("playback");
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    fs::create_dir_all(project.join("assets")).unwrap();
    fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/16-image/assets/badge.png"),
        project.join("assets/badge.png"),
    )
    .unwrap();
    fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/15-text/assets/Inter.ttf"),
        project.join("assets/Inter.ttf"),
    )
    .unwrap();
    fs::write(
        project.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="200" height="160">
    <Shape name="Painted" x="40" y="40">
      <Rectangle width="48" height="48"/>
      <Fill><PaintImage asset="badge.png"/></Fill>
    </Shape>
    <Shape name="Board" x="160" y="40">
      <Rectangle width="48" height="48"/>
      <Fill><PaintImage artboard="Badge"/></Fill>
    </Shape>
    <Shape name="Path" x="16" y="100">
      <PointsPath name="Curve" isClosed="false">
        <StraightVertex x="0" y="0"/>
        <StraightVertex x="160" y="0"/>
      </PointsPath>
      <Stroke thickness="2"><SolidColor colorValue="FF888888"/></Stroke>
    </Shape>
    <Text name="Follow" x="16" y="72" width="160" height="28">
      <TextValueRun text="Follow" style="Body"/>
      <TextStylePaint name="Body" font="Inter.ttf" fontSize="20">
        <Fill><SolidColor colorValue="FFFFFFFF"/></Fill>
      </TextStylePaint>
      <TextModifierGroup>
        <TextFollowPathModifier target="Curve"/>
      </TextModifierGroup>
    </Text>
    <TextInput name="Field" x="16" y="120" text="Edit"/>
    <Text name="Shapes" x="110" y="16" width="80" height="32" convert="shapes">
      <TextValueRun text="Hi" style="Body"/>
      <TextStylePaint name="Body" font="Inter.ttf" fontSize="28">
        <Fill><SolidColor colorValue="FFFFFFFF"/></Fill>
      </TextStylePaint>
    </Text>
  </Artboard>
  <Artboard name="Badge" width="32" height="32">
    <Shape name="Dot" x="16" y="16">
      <Ellipse width="24" height="24"/>
      <Fill><SolidColor colorValue="FFFF5533"/></Fill>
    </Shape>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    let png = dir.join("playback.png");
    let shot = Command::new(bin())
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .args([
            "screenshot",
            project.to_str().unwrap(),
            "--output",
            png.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(
        shot.status.success(),
        "{}",
        String::from_utf8_lossy(&shot.stderr)
    );
    let bytes = fs::read(&png).unwrap();
    assert!(bytes.len() > 200);
    let image = png_rgba(&bytes);
    assert!(region_has_color(&image, 16, 16, 48, 48), "image paint stayed blank");
    assert!(region_has_color(&image, 136, 16, 48, 48), "artboard paint stayed blank");
    assert!(region_has_color(&image, 16, 82, 120, 20), "follow path stayed off the path");
    assert!(region_has_color(&image, 16, 116, 80, 28), "text input stayed blank");
    assert!(region_has_color(&image, 110, 16, 70, 32), "text to shapes stayed blank");
}

fn png_rgba(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    (info.width, info.height, buf)
}

fn region_has_color(image: &(u32, u32, Vec<u8>), x: u32, y: u32, w: u32, h: u32) -> bool {
    let (width, height, pixels) = image;
    let mut hits = 0;
    for row in y..(y + h).min(*height) {
        for col in x..(x + w).min(*width) {
            let i = ((row * width + col) * 4) as usize;
            if pixels[i] > 20 || pixels[i + 1] > 20 || pixels[i + 2] > 20 {
                hits += 1;
            }
        }
    }
    hits > 8
}

fn sha256_hex(bytes: &[u8]) -> String {
    // Small dependency-free check is unnecessary; compare against the known digest
    // computed by the same command the release used.
    let output = Command::new("sha256sum").stdin(std::process::Stdio::piped()).output();
    let _ = output;
    let mut hasher = std::process::Command::new("sha256sum");
    use std::io::Write;
    let mut child = hasher.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
    child.stdin.as_mut().unwrap().write_all(bytes).unwrap();
    let out = child.wait_with_output().unwrap();
    String::from_utf8(out.stdout).unwrap().split_whitespace().next().unwrap().to_string()
}
