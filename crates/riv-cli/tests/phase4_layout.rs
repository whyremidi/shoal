//! Issue 26 acceptance checks: a row layout and a scroll view export and play,
//! and fit mode `layout` is present at runtime.
//!
//! These tests author the Phase 4 layout contract in `docs/interfaces/phase-4.md`.
//! They do not implement layout.

use riv_format::{read_riv, splash_findings};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const TYPE_LAYOUT_COMPONENT: u16 = 409;
const TYPE_LAYOUT_COMPONENT_STYLE: u16 = 420;
const TYPE_SCROLL_CONSTRAINT: u16 = 521;
const PROP_LAYOUT_TYPE: u16 = 1059;
const PROP_FLEX_DIRECTION: u16 = 598;

const LEFT: (u8, u8, u8) = (204, 34, 51);
const RIGHT: (u8, u8, u8) = (34, 102, 204);
const SCROLL_TOP: (u8, u8, u8) = (232, 163, 23);
const SCROLL_BOTTOM: (u8, u8, u8) = (23, 163, 232);
const FRAME_CLEAR: (u8, u8, u8) = (29, 29, 29);

const ROW: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="200" style="RowStyle">
    <LayoutComponentStyle name="RowStyle" layoutType="row" flexDirection="row" layoutAlignment="centerLeft"/>
    <LayoutComponent name="Left" width="200" height="200" style="LeftStyle">
      <LayoutComponentStyle name="LeftStyle" layoutType="stack"/>
      <LayoutSizingStyle layoutWidthScaleType="fixed" layoutHeightScaleType="fixed"/>
      <Shape name="LeftFill">
        <LayoutParticipant/>
        <Rectangle width="200" height="200"/>
        <Fill><SolidColor colorValue="FFCC2233"/></Fill>
      </Shape>
    </LayoutComponent>
    <LayoutComponent name="Right" width="200" height="200" style="RightStyle">
      <LayoutComponentStyle name="RightStyle" layoutType="stack"/>
      <LayoutSizingStyle layoutWidthScaleType="fixed" layoutHeightScaleType="fixed"/>
      <Shape name="RightFill">
        <LayoutParticipant/>
        <Rectangle width="200" height="200"/>
        <Fill><SolidColor colorValue="FF2266CC"/></Fill>
      </Shape>
    </LayoutComponent>
  </Artboard>
</Rive>
"#;

const SCROLL: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="200" height="120" style="ViewStyle">
    <LayoutComponentStyle name="ViewStyle" layoutType="column" flexDirection="column"/>
    <LayoutComponent name="ScrollView" width="200" height="120" clip="true" style="ScrollViewStyle">
      <LayoutComponentStyle name="ScrollViewStyle" layoutType="column" flexDirection="column"/>
      <LayoutComponent name="ScrollContent" width="200" height="240" style="ContentStyle">
        <LayoutComponentStyle name="ContentStyle" layoutType="column" flexDirection="column"/>
        <ScrollConstraint name="Scroll" interactive="true"/>
        <LayoutComponent name="Top" width="200" height="120" style="TopStyle">
          <LayoutComponentStyle name="TopStyle" layoutType="stack"/>
          <Shape name="TopFill">
            <LayoutParticipant/>
            <Rectangle width="200" height="120"/>
            <Fill><SolidColor colorValue="FFE8A317"/></Fill>
          </Shape>
        </LayoutComponent>
        <LayoutComponent name="Bottom" width="200" height="120" style="BottomStyle">
          <LayoutComponentStyle name="BottomStyle" layoutType="stack"/>
          <Shape name="BottomFill">
            <LayoutParticipant/>
            <Rectangle width="200" height="120"/>
            <Fill><SolidColor colorValue="FF17A3E8"/></Fill>
          </Shape>
        </LayoutComponent>
      </LayoutComponent>
    </LayoutComponent>
  </Artboard>
</Rive>
"#;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_shoal"))
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shoal-phase4-layout-{label}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_project(dir: &Path, rml: &str) -> PathBuf {
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    fs::write(project.join("scene/main.rml"), rml).unwrap();
    project
}

fn run(args: &[&str]) -> Output {
    Command::new(bin()).args(args).output().unwrap()
}

fn json_ok(output: &Output, command: &str) -> serde_json::Value {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap_or_else(|e| {
        panic!(
            "{command} JSON: {e}; stdout={stdout}; stderr={}",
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
    json
}

fn verify_layout_project(project: &Path) {
    let verify = run(&["verify", project.to_str().unwrap(), "--format=json"]);
    assert!(
        verify.status.success(),
        "verify failed: {} {}",
        String::from_utf8_lossy(&verify.stderr),
        String::from_utf8_lossy(&verify.stdout)
    );
    let json = json_ok(&verify, "verify");
    let diagnostics = json["diagnostics"].as_array().cloned().unwrap_or_default();
    assert!(
        diagnostics.iter().all(|item| {
            let code = item["code"].as_str().unwrap_or("");
            let message = item["message"].as_str().unwrap_or("");
            code != "rml.unknown_type"
                && code != "rml.uncompiled"
                && !message.contains("LayoutComponent")
                && !message.contains("ScrollConstraint")
                && !message.contains("LayoutParticipant")
        }),
        "layout RML must compile as known types: {diagnostics:?}"
    );
}

fn export_project(project: &Path, output: &Path) -> Vec<u8> {
    let first = run(&[
        "export",
        project.to_str().unwrap(),
        "--output",
        output.to_str().unwrap(),
        "--format=json",
    ]);
    assert!(
        first.status.success(),
        "export failed: {} {}",
        String::from_utf8_lossy(&first.stderr),
        String::from_utf8_lossy(&first.stdout)
    );
    json_ok(&first, "export");
    let bytes = fs::read(output).unwrap();
    assert!(bytes.starts_with(b"RIVE"));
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
        "export must stay deterministic"
    );
    let file = read_riv(&bytes).expect("exported .riv");
    assert!(
        splash_findings(&file).is_empty(),
        "export must stay splash-free"
    );
    bytes
}

fn object_keys(bytes: &[u8]) -> Vec<u16> {
    read_riv(bytes)
        .unwrap()
        .objects
        .iter()
        .map(|object| object.type_key)
        .collect()
}

fn inspect_keys(project: &Path) -> Vec<u64> {
    let inspect = run(&["inspect", project.to_str().unwrap(), "--format=json"]);
    assert!(
        inspect.status.success(),
        "{}",
        String::from_utf8_lossy(&inspect.stderr)
    );
    let json = json_ok(&inspect, "inspect");
    json["result"]["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|object| object["type_key"].as_u64().unwrap())
        .collect()
}

fn read_png(path: &Path) -> (u32, u32, Vec<u8>) {
    let bytes = fs::read(path).unwrap();
    assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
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

fn screenshot(path: &Path, output: &Path, extra: &[&str]) -> Output {
    let mut args = vec![
        "screenshot",
        path.to_str().unwrap(),
        "--output",
        output.to_str().unwrap(),
        "--format=json",
    ];
    args.extend_from_slice(extra);
    run(&args)
}

fn play_row(path: &Path, png: &Path) {
    let shot = screenshot(path, png, &[]);
    assert!(
        shot.status.success(),
        "row layout should play: {} {}",
        String::from_utf8_lossy(&shot.stderr),
        String::from_utf8_lossy(&shot.stdout)
    );
    let json = json_ok(&shot, "screenshot");
    assert_eq!(json["result"]["width"], 400);
    assert_eq!(json["result"]["height"], 200);
    let (width, height, pixels) = read_png(png);
    assert_eq!((width, height), (400, 200));
    let left = pixel(&pixels, width, 80, 100);
    let right = pixel(&pixels, width, 320, 100);
    assert!(
        near(left, LEFT),
        "row layout should place the left child on the left, got {left:?}"
    );
    assert!(
        near(right, RIGHT),
        "row layout should place the right child on the right, got {right:?}"
    );
}

fn play_scroll(path: &Path, png: &Path) {
    let shot = screenshot(path, png, &[]);
    assert!(
        shot.status.success(),
        "scroll view should play: {} {}",
        String::from_utf8_lossy(&shot.stderr),
        String::from_utf8_lossy(&shot.stdout)
    );
    json_ok(&shot, "screenshot");
    let (width, height, pixels) = read_png(png);
    assert_eq!((width, height), (200, 120));
    let top = pixel(&pixels, width, 100, 30);
    let still_top = pixel(&pixels, width, 100, 90);
    assert!(
        near(top, SCROLL_TOP),
        "scroll view should show the first item, got {top:?}"
    );
    assert!(
        near(still_top, SCROLL_TOP),
        "scroll view clip should hide the second item at rest, got {still_top:?}"
    );
    assert!(
        !near(still_top, SCROLL_BOTTOM),
        "unscrolled view must not show the overflow item"
    );
}

fn style_is_row(bytes: &[u8]) {
    let file = read_riv(bytes).unwrap();
    let styles: Vec<_> = file
        .objects
        .iter()
        .filter(|object| object.type_key == TYPE_LAYOUT_COMPONENT_STYLE)
        .collect();
    assert!(
        !styles.is_empty(),
        "row layout export must write LayoutComponentStyle"
    );
    let row = styles.iter().any(|style| {
        style.property(PROP_LAYOUT_TYPE).is_some() || style.property(PROP_FLEX_DIRECTION).is_some()
    });
    assert!(
        row,
        "a LayoutComponentStyle must record layoutType or flexDirection for the row"
    );
}

#[test]
fn row_layout_exports_and_plays() {
    let dir = temp_dir("row");
    let project = write_project(&dir, ROW);
    verify_layout_project(&project);
    let keys = inspect_keys(&project);
    assert!(
        keys.contains(&u64::from(TYPE_LAYOUT_COMPONENT)),
        "inspect should list LayoutComponent 409, got {keys:?}"
    );
    assert!(
        keys.contains(&u64::from(TYPE_LAYOUT_COMPONENT_STYLE)),
        "inspect should list LayoutComponentStyle 420, got {keys:?}"
    );

    let riv = dir.join("row.riv");
    let bytes = export_project(&project, &riv);
    let exported = object_keys(&bytes);
    assert!(
        exported.contains(&TYPE_LAYOUT_COMPONENT),
        "exported .riv should contain LayoutComponent, got {exported:?}"
    );
    style_is_row(&bytes);

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping row playback: MIT runtime is not linked");
        return;
    }
    play_row(&project, &dir.join("row-project.png"));
    play_row(&riv, &dir.join("row-file.png"));
}

#[test]
fn scroll_view_exports_and_plays() {
    let dir = temp_dir("scroll");
    let project = write_project(&dir, SCROLL);
    verify_layout_project(&project);
    let keys = inspect_keys(&project);
    assert!(
        keys.contains(&u64::from(TYPE_LAYOUT_COMPONENT)),
        "inspect should list LayoutComponent 409, got {keys:?}"
    );
    assert!(
        keys.contains(&u64::from(TYPE_SCROLL_CONSTRAINT)),
        "inspect should list ScrollConstraint 521, got {keys:?}"
    );

    let riv = dir.join("scroll.riv");
    let bytes = export_project(&project, &riv);
    let exported = object_keys(&bytes);
    assert!(
        exported.contains(&TYPE_LAYOUT_COMPONENT),
        "exported .riv should contain LayoutComponent, got {exported:?}"
    );
    assert!(
        exported.contains(&TYPE_SCROLL_CONSTRAINT),
        "exported .riv should contain ScrollConstraint, got {exported:?}"
    );

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping scroll playback: MIT runtime is not linked");
        return;
    }
    play_scroll(&project, &dir.join("scroll-project.png"));
    play_scroll(&riv, &dir.join("scroll-file.png"));
}

#[test]
fn fit_mode_layout_is_present_at_runtime() {
    let dir = temp_dir("fit");
    let project = write_project(&dir, ROW);
    verify_layout_project(&project);
    let riv = dir.join("fit.riv");
    export_project(&project, &riv);

    let png = dir.join("fit-layout.png");
    let shot = screenshot(
        &riv,
        &png,
        &["--width", "200", "--height", "200", "--fit", "layout"],
    );
    assert_ne!(
        shot.status.code(),
        Some(2),
        "runtime fit mode layout must be a known screenshot option: {} {}",
        String::from_utf8_lossy(&shot.stderr),
        String::from_utf8_lossy(&shot.stdout)
    );
    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping fit-mode pixels: MIT runtime is not linked");
        return;
    }
    assert!(
        shot.status.success(),
        "runtime fit mode layout should play: {} {}",
        String::from_utf8_lossy(&shot.stderr),
        String::from_utf8_lossy(&shot.stdout)
    );
    let json = json_ok(&shot, "screenshot");
    assert_eq!(json["result"]["width"], 200);
    assert_eq!(json["result"]["height"], 200);

    let (width, height, pixels) = read_png(&png);
    assert_eq!((width, height), (200, 200));
    let top_left = pixel(&pixels, width, 40, 20);
    let top_right = pixel(&pixels, width, 160, 20);
    let mid_left = pixel(&pixels, width, 40, 100);
    let mid_right = pixel(&pixels, width, 160, 100);
    assert!(
        near(top_left, LEFT) && near(mid_left, LEFT) && near(top_right, LEFT) && near(mid_right, LEFT),
        "fit layout should resize the artboard to the 200x200 viewport; the fixed 200px left child then fills that artboard, got top-left {top_left:?} top-right {top_right:?} mid-left {mid_left:?} mid-right {mid_right:?}"
    );
    assert!(
        !near(top_left, RIGHT)
            && !near(top_right, RIGHT)
            && !near(mid_left, RIGHT)
            && !near(mid_right, RIGHT),
        "fixed 200px children must not shrink to split the resized 200x200 viewport"
    );
    assert!(
        !near(top_left, FRAME_CLEAR) && !near(top_right, FRAME_CLEAR),
        "fit layout must not letterbox the 400x200 artboard inside a 200x200 frame"
    );
}
