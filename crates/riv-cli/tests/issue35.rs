//! Issue 35 acceptance checks: GPU Canvas and renderer-only draw features,
//! against the GPU, Host flags and Diagnostics sections of
//! `docs/interfaces/phase-5.md`.
//!
//! Playback assertions need the linked MIT runtime and return early without it,
//! after the checks that do not need it.
//!
//! `tests/data/issue35/` holds fixtures that no RML or CLI path can write yet:
//! - `*.luauc`: the sibling `*.luau` compiled with the pinned runtime's Luau.
//! - `component-nslice.riv`: a `NestedArtboard` with an `NSlicer`, two `AxisX`
//!   and two `AxisY` records, and `scaleX` 4.
//! - `bitmap-cache.riv`: a nested artboard with `BitmapCache` resolution 0.1.
//! - `layer-mask-*.riv`: a red square masked by a half white, half black stencil
//!   with `maskFlags` 4 (alpha) or 6 (luminance).

use riv_format::{read_riv, write_riv, FieldKind, PropertyValue, RivFile, RivObject};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BACKGROUND: [u8; 3] = [29, 29, 29];
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];

/// Hides every EGL vendor from libglvnd, so the host has no GPU render context.
const NO_GPU: &[(&str, &str)] = &[("__EGL_VENDOR_LIBRARY_FILENAMES", "/nonexistent")];

const COMPONENT_MESH: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="200" height="120">
    <NestedArtboard name="Warped" artboard="Card" x="20" y="20">
      <Mesh name="Skew" triangles="0 1 2 0 2 3">
        <MeshVertex x="0" y="0" u="0" v="0"/>
        <MeshVertex x="160" y="0" u="1" v="0"/>
        <MeshVertex x="160" y="40" u="1" v="1"/>
        <MeshVertex x="0" y="40" u="0" v="1"/>
      </Mesh>
    </NestedArtboard>
  </Artboard>
  <Artboard name="Card" width="80" height="80">
    <Shape name="Face" x="40" y="40">
      <Rectangle width="80" height="80"/>
      <Fill><SolidColor colorValue="FFFF0000"/></Fill>
    </Shape>
  </Artboard>
</Rive>
"#;

const ARTBOARD_PAINT: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="100" height="100">
    <Shape name="Board" x="50" y="50">
      <Rectangle width="60" height="60"/>
      <Fill><PaintImage artboard="Badge"/></Fill>
    </Shape>
  </Artboard>
  <Artboard name="Badge" width="32" height="32">
    <Shape name="Dot" x="16" y="16">
      <Rectangle width="32" height="32"/>
      <Fill><SolidColor colorValue="FF00FF00"/></Fill>
    </Shape>
  </Artboard>
</Rive>
"#;

const BITMAP_CACHE: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="100" height="100">
    <NestedArtboard name="Cached" artboard="Card" x="0" y="0"/>
  </Artboard>
  <Artboard name="Card" width="100" height="100">
    <BitmapCache resolution="0.1" cacheFlags="1"/>
    <Shape name="Dot" x="50" y="50">
      <Ellipse width="80" height="80"/>
      <Fill><SolidColor colorValue="FFFF0000"/></Fill>
    </Shape>
  </Artboard>
</Rive>
"#;

const FEATHER: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="100" height="100">
    <Shape name="Dot" x="50" y="50">
      <Ellipse width="50" height="50"/>
      <Fill><SolidColor colorValue="FFFF0000"/><Feather strength="20"/></Fill>
    </Shape>
  </Artboard>
</Rive>
"#;

const IMAGE_MESH: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="100" height="100">
    <Image name="Pic" asset="badge.png" x="50" y="50">
      <Mesh triangles="0 1 2 0 2 3">
        <MeshVertex x="-40" y="-40" u="0" v="0"/>
        <MeshVertex x="40" y="-40" u="1" v="0"/>
        <MeshVertex x="40" y="40" u="1" v="1"/>
        <MeshVertex x="-40" y="40" u="0" v="1"/>
      </Mesh>
    </Image>
  </Artboard>
</Rive>
"#;

fn layer_mask_rml(mask_flags: u32) -> String {
    format!(
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="100" height="100">
    <Shape name="Masked" x="50" y="50">
      <Rectangle width="80" height="80"/>
      <Fill><SolidColor colorValue="FFFF0000"/></Fill>
      <LayerMask source="Stencil" maskFlags="{mask_flags}"/>
    </Shape>
    <Node name="Stencil">
      <Shape name="Light" x="35" y="50">
        <Rectangle width="30" height="60"/>
        <Fill><SolidColor colorValue="FFFFFFFF"/></Fill>
      </Shape>
      <Shape name="Dark" x="65" y="50">
        <Rectangle width="30" height="60"/>
        <Fill><SolidColor colorValue="FF000000"/></Fill>
      </Shape>
    </Node>
  </Artboard>
</Rive>
"#
    )
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/issue35")
        .join(name)
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shoal-issue35-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn shoal(args: &[&str], envs: &[(&str, &str)]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_shoal"))
        .args(args)
        .envs(envs.iter().copied())
        .output()
        .expect("run shoal")
}

/// `--format=json` prints exactly one object, with nothing before or after it.
fn json(output: &Output, label: &str) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "{label}: stdout is not one JSON object ({e})\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

/// The command's JSON object, even with script output around it. Used where the
/// GPU is off and a fixture script may `print` about what it is missing.
fn report(output: &Output) -> Option<Value> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|value| value["command"].is_string())
}

fn expect_report(output: &Output, label: &str) -> Value {
    report(output).unwrap_or_else(|| {
        panic!(
            "{label}: no JSON object in stdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn json_ok(args: &[&str]) -> Value {
    let label = args.join(" ");
    let output = shoal(args, &[]);
    let value = json(&output, &label);
    assert_eq!(value["ok"], true, "{label}: {value}");
    value
}

fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn verify(project: &Path) -> Value {
    json_ok(&["verify", text(project), "--format=json"])
}

fn project(label: &str, rml: &str) -> PathBuf {
    let dir = temp_dir(label).join("project");
    json_ok(&["create", text(&dir), "--format=json"]);
    fs::write(dir.join("scene/main.rml"), rml).unwrap();
    dir
}

fn import(label: &str, riv: &Path) -> PathBuf {
    let dir = temp_dir(label).join("project");
    json_ok(&[
        "import",
        text(riv),
        "--project",
        text(&dir),
        "--format=json",
    ]);
    dir
}

fn export(label: &str, project: &Path) -> PathBuf {
    let riv = temp_dir(label).join("out.riv");
    json_ok(&[
        "export",
        text(project),
        "--output",
        text(&riv),
        "--format=json",
    ]);
    riv
}

/// A 100x100 artboard with one `ScriptedDrawable` running `data/issue35/<name>.luauc`.
fn script_riv(name: &str) -> PathBuf {
    let bytecode = fs::read(data(&format!("{name}.luauc"))).unwrap();
    let string = |s: &str| PropertyValue::Bytes(s.as_bytes().to_vec());
    let mut file = RivFile::new_empty();

    file.objects.push(RivObject::new(23));
    let mut asset = RivObject::new(529);
    asset.set(203, FieldKind::Bytes, string(name));
    file.objects.push(asset);
    let mut contents = RivObject::new(106);
    // The leading zero is an unsigned content header.
    let mut bytes = vec![0u8];
    bytes.extend(bytecode);
    contents.set(212, FieldKind::Bytes, PropertyValue::Bytes(bytes));
    file.objects.push(contents);
    let mut artboard = RivObject::new(1);
    artboard.set(4, FieldKind::Bytes, string("Main"));
    artboard.set(7, FieldKind::Float, PropertyValue::Float(100.0));
    artboard.set(8, FieldKind::Float, PropertyValue::Float(100.0));
    file.objects.push(artboard);
    let mut drawable = RivObject::new(603);
    drawable.set(5, FieldKind::Uint, PropertyValue::Uint(0));
    drawable.set(848, FieldKind::Uint, PropertyValue::Uint(0));
    file.objects.push(drawable);

    let path = temp_dir(name).join(format!("{name}.riv"));
    fs::write(&path, write_riv(&file)).unwrap();
    path
}

fn set_gpu_canvas(project: &Path, enabled: bool) {
    let path = project.join("shoal.toml");
    let mut manifest = fs::read_to_string(&path).unwrap();
    manifest.push_str(&format!("\n[gpu]\nenable_gpu_canvas = {enabled}\n"));
    fs::write(path, manifest).unwrap();
}

struct Image {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Image {
    fn read(path: &Path) -> Image {
        let decoder = png::Decoder::new(fs::File::open(path).unwrap());
        let mut reader = decoder.read_info().unwrap();
        let mut rgba = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut rgba).unwrap();
        rgba.truncate(info.buffer_size());
        Image {
            width: info.width,
            height: info.height,
            rgba,
        }
    }

    fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        assert!(x < self.width && y < self.height, "({x}, {y}) is outside");
        let i = ((y * self.width + x) * 4) as usize;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2]]
    }

    fn is(&self, x: u32, y: u32, color: [u8; 3]) -> bool {
        self.pixel(x, y)
            .iter()
            .zip(color)
            .all(|(a, b)| a.abs_diff(b) <= 8)
    }

    fn expect(&self, label: &str, x: u32, y: u32, color: [u8; 3]) {
        assert!(
            self.is(x, y, color),
            "{label}: pixel ({x}, {y}) is {:?}, expected {color:?}",
            self.pixel(x, y)
        );
    }

    /// Pixels that are neither the red fill nor the frame background.
    fn blended(&self) -> usize {
        (0..self.height)
            .flat_map(|y| (0..self.width).map(move |x| (x, y)))
            .filter(|&(x, y)| !self.is(x, y, RED) && !self.is(x, y, BACKGROUND))
            .count()
    }
}

/// A cache at resolution 0.1 upscales a 10px raster over hundreds of pixels.
/// Edge antialiasing on the vector path stays far below this.
fn is_cached(image: &Image) -> bool {
    image.blended() > 1500
}

fn screenshot(input: &Path, envs: &[(&str, &str)]) -> (Output, Option<Image>) {
    let frame = temp_dir("frame").join("frame.png");
    let output = shoal(
        &[
            "screenshot",
            text(input),
            "--output",
            text(&frame),
            "--format=json",
        ],
        envs,
    );
    let image = frame.exists().then(|| Image::read(&frame));
    (output, image)
}

fn gpu_unavailable(value: &Value) -> Option<&Value> {
    value["diagnostics"]
        .as_array()
        .expect("diagnostics array")
        .iter()
        .find(|d| d["code"] == "gpu.unavailable")
}

fn assert_gpu_unavailable<'a>(value: &'a Value, label: &str) -> &'a Value {
    let diagnostic = gpu_unavailable(value)
        .unwrap_or_else(|| panic!("{label}: no gpu.unavailable diagnostic in {value}"));
    assert_eq!(diagnostic["severity"], "warning", "{label}: {diagnostic}");
    assert!(
        diagnostic["file"].as_str().is_some_and(|f| !f.is_empty()),
        "{label}: {diagnostic}"
    );
    assert!(
        diagnostic["line"].as_u64().is_some_and(|n| n >= 1),
        "{label}: {diagnostic}"
    );
    assert!(
        diagnostic["column"].as_u64().is_some_and(|n| n >= 1),
        "{label}: {diagnostic}"
    );
    assert!(
        diagnostic["message"]
            .as_str()
            .is_some_and(|m| !m.is_empty()),
        "{label}: {diagnostic}"
    );
    diagnostic
}

/// The default screenshot of a file that needs GPU Canvas on a host that has it.
fn draws_with_gpu_canvas(label: &str, project: &Path) -> Image {
    let (output, image) = screenshot(project, &[]);
    let value = json(&output, label);
    assert_eq!(value["ok"], true, "{label}: {value}");
    assert!(
        gpu_unavailable(&value).is_none(),
        "{label}: GPU Canvas is on by default: {value}"
    );
    image.unwrap_or_else(|| panic!("{label}: no frame written"))
}

/// `enable_gpu_canvas = false` reports `gpu.unavailable`, and whatever frame is
/// still written must not show what only the canvas can draw.
fn reports_when_off(label: &str, project: &Path, canvas_drew: impl Fn(&Image) -> bool) {
    set_gpu_canvas(project, false);
    verify(project);
    if !runtime_linked() {
        return;
    }
    let (output, image) = screenshot(project, &[]);
    assert_gpu_unavailable(&expect_report(&output, label), label);
    if let Some(image) = image {
        assert!(
            !canvas_drew(&image),
            "{label}: the frame used GPU Canvas with enable_gpu_canvas = false"
        );
    }
}

fn runtime_linked() -> bool {
    let linked = riv_player::Player::runtime_linked();
    if !linked {
        eprintln!("skipping playback assertions: MIT runtime is not linked");
    }
    linked
}

#[test]
fn gpu_canvas_host_flag_is_an_optional_manifest_key() {
    let dir = project("flag", FEATHER);
    let manifest = fs::read_to_string(dir.join("shoal.toml")).unwrap();
    assert!(
        !manifest.contains("[gpu]") && !manifest.contains("enable_gpu_canvas"),
        "create keeps writing the Phase 1 manifest:\n{manifest}"
    );
    verify(&dir);
    for enabled in [true, false] {
        let dir = project("flag", FEATHER);
        set_gpu_canvas(&dir, enabled);
        verify(&dir);
    }
}

#[test]
fn schema_has_gpu_feature_rows() {
    let rows: [(&str, u64, &[(&str, u64, &str)]); 3] = [
        (
            "BitmapCache",
            136,
            &[("resolution", 417, "float"), ("cacheFlags", 418, "uint")],
        ),
        (
            "LayerMask",
            154,
            &[
                ("sourceId", 459, "id"),
                ("maskFlags", 460, "uint"),
                ("resolution", 458, "float"),
            ],
        ),
        (
            "Feather",
            533,
            &[
                ("space", 748, "uint"),
                ("strength", 749, "float"),
                ("offsetX", 750, "float"),
                ("offsetY", 751, "float"),
                ("inner", 752, "bool"),
            ],
        ),
    ];
    for (name, type_key, properties) in rows {
        let value = json_ok(&["schema", name, "--format=json"]);
        let row = value["result"]["types"]
            .as_array()
            .and_then(|types| types.iter().find(|t| t["name"] == name))
            .unwrap_or_else(|| panic!("schema has no {name} row: {value}"));
        assert_eq!(row["type_key"], type_key, "{row}");
        for &(property, key, kind) in properties {
            assert!(
                row["properties"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|p| { p["name"] == property && p["key"] == key && p["kind"] == kind }),
                "{name}.{property} ({key}, {kind}) missing: {row}"
            );
        }
    }
}

fn deformed_mesh(image: &Image) -> bool {
    image.is(170, 30, RED)
}

#[test]
fn component_mesh_uses_gpu_canvas_and_reports_when_off() {
    let dir = project("component-mesh", COMPONENT_MESH);
    verify(&dir);
    if runtime_linked() {
        let image = draws_with_gpu_canvas("component mesh", &dir);
        image.expect("component mesh", 170, 30, RED);
        image.expect("component mesh", 40, 95, BACKGROUND);
    }
    reports_when_off("component mesh", &dir, deformed_mesh);
}

fn nine_sliced(image: &Image) -> bool {
    image.is(25, 20, BLUE)
}

#[test]
fn component_nslice_uses_gpu_canvas_and_reports_when_off() {
    let dir = import("component-nslice", &data("component-nslice.riv"));
    verify(&dir);
    if runtime_linked() {
        let image = draws_with_gpu_canvas("component N-slice", &dir);
        // Caps keep their 10px width; only the middle stretches.
        image.expect("component N-slice", 15, 20, RED);
        image.expect("component N-slice", 25, 20, BLUE);
        image.expect("component N-slice", 165, 20, BLUE);
        image.expect("component N-slice", 175, 20, BACKGROUND);
    }
    reports_when_off("component N-slice", &dir, nine_sliced);
}

fn painted_artboard(image: &Image) -> bool {
    image.is(50, 50, GREEN)
}

#[test]
fn artboard_paint_uses_gpu_canvas_and_reports_when_off() {
    let dir = project("artboard-paint", ARTBOARD_PAINT);
    verify(&dir);
    if runtime_linked() {
        let image = draws_with_gpu_canvas("artboard paint", &dir);
        image.expect("artboard paint", 50, 50, GREEN);
        image.expect("artboard paint", 10, 10, BACKGROUND);
    }
    reports_when_off("artboard paint", &dir, painted_artboard);
}

#[test]
fn context_canvas_script_keeps_drawing_and_reports_when_off() {
    let dir = import("canvas-2d", &script_riv("canvas-2d"));
    verify(&dir);
    if runtime_linked() {
        let image = draws_with_gpu_canvas("context:canvas()", &dir);
        image.expect("context:canvas()", 50, 50, GREEN);
        image.expect("context:canvas()", 10, 10, BACKGROUND);
    }
    reports_when_off("context:canvas()", &dir, |_| false);
}

#[test]
fn context_canvas_script_draws_into_its_canvas() {
    let dir = import("canvas-content", &script_riv("canvas-content"));
    verify(&dir);
    if runtime_linked() {
        let image = draws_with_gpu_canvas("context:canvas() content", &dir);
        image.expect("context:canvas() content", 32, 32, GREEN);
        image.expect("context:canvas() content", 80, 80, BACKGROUND);
    }
    reports_when_off("context:canvas() content", &dir, |image| {
        image.is(32, 32, GREEN)
    });
}

#[test]
fn gpu_canvas_script_renders_and_reports_when_off() {
    let dir = import("gpu-canvas", &script_riv("gpu-canvas"));
    verify(&dir);
    if runtime_linked() {
        let image = draws_with_gpu_canvas("context:gpuCanvas()", &dir);
        image.expect("context:gpuCanvas()", 32, 32, BLUE);
        image.expect("context:gpuCanvas()", 80, 80, BACKGROUND);
    }
    reports_when_off("context:gpuCanvas()", &dir, |image| image.is(32, 32, BLUE));
}

fn shader_fixture() -> PathBuf {
    repo_root().join("testdata/corpus/luau_shader_signed.riv")
}

#[test]
fn shader_asset_needs_gpu_canvas() {
    let dir = import("shader", &shader_fixture());
    verify(&dir);
    if runtime_linked() {
        draws_with_gpu_canvas("ShaderAsset", &dir);
    }
    reports_when_off("ShaderAsset", &dir, |_| false);
}

fn exported_records(label: &str, project: &Path) -> RivFile {
    let value = verify(project);
    assert!(
        value["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| !d["code"].as_str().unwrap_or("").starts_with("rml.")),
        "{label}: verify still warns about the RML: {value}"
    );
    read_riv(&fs::read(export(label, project)).unwrap()).unwrap()
}

/// Index of the only record of `type_key`, and the first record of its artboard.
fn record_in_artboard(file: &RivFile, type_key: u16) -> (usize, usize) {
    let found: Vec<usize> = (0..file.objects.len())
        .filter(|&i| file.objects[i].type_key == type_key)
        .collect();
    assert_eq!(found.len(), 1, "expected one record of type {type_key}");
    let artboard = (0..found[0])
        .rev()
        .find(|&i| file.objects[i].type_key == 1)
        .expect("record is not inside an artboard");
    (found[0], artboard)
}

fn value(object: &RivObject, key: u16) -> Option<&PropertyValue> {
    object.property(key).map(|p| &p.value)
}

fn uint(object: &RivObject, key: u16) -> Option<u64> {
    match value(object, key) {
        Some(&PropertyValue::Uint(v)) => Some(v),
        _ => None,
    }
}

#[test]
fn bitmap_cache_is_authored_and_plays() {
    let dir = project("bitmap-cache", BITMAP_CACHE);
    let file = exported_records("BitmapCache", &dir);
    let (cache, artboard) = record_in_artboard(&file, 136);
    assert_eq!(file.objects[artboard].name(), Some("Card"));
    let cache = &file.objects[cache];
    assert_eq!(uint(cache, 5).unwrap_or(0), 0, "parent is the artboard");
    assert!(
        matches!(value(cache, 417), Some(&PropertyValue::Float(v)) if (v - 0.1).abs() < 1e-6),
        "resolution (417) not written"
    );
    assert_eq!(uint(cache, 418).unwrap_or(1), 1, "cacheFlags (418)");

    if runtime_linked() {
        let image = draws_with_gpu_canvas("BitmapCache", &dir);
        image.expect("BitmapCache", 50, 50, RED);
        assert!(
            is_cached(&image),
            "BitmapCache: {} blended pixels",
            image.blended()
        );
    }
}

#[test]
fn bitmap_cache_fixture_uses_gpu_canvas_and_reports_when_off() {
    let dir = import("bitmap-cache-fixture", &data("bitmap-cache.riv"));
    verify(&dir);
    if runtime_linked() {
        let image = draws_with_gpu_canvas("BitmapCache fixture", &dir);
        image.expect("BitmapCache fixture", 50, 50, RED);
        assert!(is_cached(&image), "{} blended pixels", image.blended());
    }
    reports_when_off("BitmapCache fixture", &dir, is_cached);
}

#[test]
fn layer_mask_is_authored() {
    for flags in [4u32, 6] {
        let dir = project("layer-mask", &layer_mask_rml(flags));
        let file = exported_records("LayerMask", &dir);
        let (mask, artboard) = record_in_artboard(&file, 154);
        let local = |name: &str| {
            file.objects[artboard..]
                .iter()
                .position(|o| o.name() == Some(name))
                .unwrap_or_else(|| panic!("no {name}")) as u64
        };
        let mask = &file.objects[mask];
        assert_eq!(uint(mask, 5), Some(local("Masked")), "parentId");
        assert_eq!(uint(mask, 459), Some(local("Stencil")), "sourceId (459)");
        assert_eq!(
            uint(mask, 460).unwrap_or(4),
            u64::from(flags),
            "maskFlags (460)"
        );
    }
}

fn alpha_masked(image: &Image) -> bool {
    image.is(15, 15, BACKGROUND)
}

#[test]
fn layer_mask_alpha_plays_and_reports_when_off() {
    let dir = import("layer-mask-alpha", &data("layer-mask-alpha.riv"));
    verify(&dir);
    if runtime_linked() {
        let image = draws_with_gpu_canvas("alpha LayerMask", &dir);
        // Both stencil halves are opaque, and the stencil itself is not drawn.
        image.expect("alpha LayerMask", 35, 50, RED);
        image.expect("alpha LayerMask", 65, 50, RED);
        image.expect("alpha LayerMask", 15, 15, BACKGROUND);
    }
    reports_when_off("alpha LayerMask", &dir, alpha_masked);
}

#[test]
fn layer_mask_luminance_plays_and_reports_when_off() {
    let dir = import("layer-mask-luminance", &data("layer-mask-luminance.riv"));
    verify(&dir);
    if runtime_linked() {
        let image = draws_with_gpu_canvas("luminance LayerMask", &dir);
        image.expect("luminance LayerMask", 35, 50, RED);
        image.expect("luminance LayerMask", 65, 50, BACKGROUND);
        image.expect("luminance LayerMask", 15, 15, BACKGROUND);
    }
    reports_when_off("luminance LayerMask", &dir, alpha_masked);
}

#[test]
fn feather_and_image_mesh_do_not_need_gpu_canvas() {
    let feather = project("feather", FEATHER);
    let image_mesh = project("image-mesh", IMAGE_MESH);
    fs::create_dir_all(image_mesh.join("assets")).unwrap();
    fs::copy(
        repo_root().join("examples/16-image/assets/badge.png"),
        image_mesh.join("assets/badge.png"),
    )
    .unwrap();

    for (label, dir) in [("Feather", feather), ("image mesh", image_mesh)] {
        set_gpu_canvas(&dir, false);
        verify(&dir);
        if !runtime_linked() {
            continue;
        }
        let (output, image) = screenshot(&dir, &[]);
        let value = json(&output, label);
        assert_eq!(value["ok"], true, "{label}: {value}");
        assert!(gpu_unavailable(&value).is_none(), "{label}: {value}");
        // Feather pixels are not asserted: software GL draws nothing for it.
        if label == "image mesh" {
            let image = image.unwrap();
            assert!(!image.is(50, 50, BACKGROUND), "{label}: nothing drawn");
        }
    }
}

/// The freeze reports `gpu.unavailable` both for the flag and for a host with no
/// GPU render context. A `.riv` input uses the default flags.
#[test]
fn riv_on_a_host_without_a_gpu_reports_gpu_unavailable() {
    if !runtime_linked() || !cfg!(target_os = "linux") {
        return;
    }
    let inputs = [
        (
            "component mesh",
            export("no-gpu-mesh", &project("no-gpu-mesh", COMPONENT_MESH)),
        ),
        ("component N-slice", data("component-nslice.riv")),
        (
            "artboard paint",
            export("no-gpu-paint", &project("no-gpu-paint", ARTBOARD_PAINT)),
        ),
        ("BitmapCache", data("bitmap-cache.riv")),
        ("alpha LayerMask", data("layer-mask-alpha.riv")),
        ("luminance LayerMask", data("layer-mask-luminance.riv")),
        ("ShaderAsset", shader_fixture()),
        ("context:canvas()", script_riv("canvas-2d")),
        ("context:gpuCanvas()", script_riv("gpu-canvas")),
    ];

    let mut failures = Vec::new();
    for (label, riv) in &inputs {
        let frame = temp_dir("no-gpu").join("frame.png");
        let output = shoal(
            &[
                "screenshot",
                text(riv),
                "--output",
                text(&frame),
                "--format=json",
            ],
            NO_GPU,
        );
        let Some(value) = report(&output) else {
            failures.push(format!(
                "{label}: no JSON object in stdout: {}",
                String::from_utf8_lossy(&output.stdout).trim()
            ));
            continue;
        };
        match gpu_unavailable(&value) {
            Some(d)
                if d["severity"] == "warning"
                    && d["file"] == text(riv)
                    && d["line"] == 1
                    && d["column"] == 1
                    && d["message"].as_str().is_some_and(|m| !m.is_empty()) => {}
            Some(d) => failures.push(format!("{label}: wrong diagnostic fields: {d}")),
            None => failures.push(format!("{label}: no gpu.unavailable: {value}")),
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn sheet_and_drive_report_gpu_unavailable() {
    let dir = project("sheet-drive", COMPONENT_MESH);
    set_gpu_canvas(&dir, false);
    verify(&dir);
    if !runtime_linked() {
        return;
    }
    let out = temp_dir("sheet-drive-out");
    let sheet = out.join("sheet.png");
    let value = expect_report(
        &shoal(
            &[
                "sheet",
                text(&dir),
                "--output",
                text(&sheet),
                "--frames",
                "2",
                "--format=json",
            ],
            &[],
        ),
        "sheet",
    );
    assert_gpu_unavailable(&value, "sheet");

    let script = out.join("script.txt");
    fs::write(&script, "time 0.0\n").unwrap();
    let frame = out.join("drive.png");
    let value = expect_report(
        &shoal(
            &[
                "drive",
                text(&dir),
                "--script",
                text(&script),
                "--output",
                text(&frame),
                "--format=json",
            ],
            &[],
        ),
        "drive",
    );
    assert_gpu_unavailable(&value, "drive");
}
