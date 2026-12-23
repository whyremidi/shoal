use riv_format::{read_riv, splash_findings, PropertyValue};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_shoal"))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> PathBuf {
    repo_root().join("fixtures").join(name)
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shoal-data-binding-{label}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_json(args: &[&str]) -> (bool, serde_json::Value, String) {
    let output = Command::new(bin()).args(args).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let json = serde_json::from_str(&stdout).unwrap_or_else(|_| {
        panic!(
            "expected JSON from {:?}\nstdout: {stdout}\nstderr: {stderr}",
            args
        )
    });
    (output.status.success(), json, stderr)
}

fn diagnostic_messages(json: &serde_json::Value) -> Vec<String> {
    json["diagnostics"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|item| {
            format!(
                "{}: {}",
                item["code"].as_str().unwrap_or(""),
                item["message"].as_str().unwrap_or("")
            )
        })
        .collect()
}

fn assert_authored(project: &Path, names: &[&str]) {
    let (ok, json, stderr) = run_json(&["verify", project.to_str().unwrap(), "--format=json"]);
    let messages = diagnostic_messages(&json);
    assert!(
        ok && json["ok"] == true,
        "verify failed for {}: {stderr} {json}",
        project.display()
    );
    for name in names {
        assert!(
            messages.iter().all(|message| !message.contains(name)),
            "{name} was not authored in {}: {messages:?}",
            project.display()
        );
    }
}

fn export_file(project: &Path, output: &Path) -> riv_format::RivFile {
    let exported = Command::new(bin())
        .args([
            "export",
            project.to_str().unwrap(),
            "--output",
            output.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(
        exported.status.success(),
        "{}",
        String::from_utf8_lossy(&exported.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&exported.stdout).unwrap();
    assert_eq!(json["ok"], true, "{json}");
    let file = read_riv(&fs::read(output).unwrap()).expect("exported .riv");
    assert!(
        splash_findings(&file).is_empty(),
        "export must stay splash-free"
    );
    file
}

fn type_keys(file: &riv_format::RivFile) -> BTreeSet<u16> {
    file.objects.iter().map(|object| object.type_key).collect()
}

fn object_name(object: &riv_format::RivObject) -> Option<&str> {
    object
        .name()
        .or_else(|| object.property(557).and_then(|property| property.value.as_str()))
}

fn screenshot(project: &Path, output: &Path) {
    let shot = Command::new(bin())
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .args([
            "screenshot",
            project.to_str().unwrap(),
            "--output",
            output.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(
        shot.status.success(),
        "{}",
        String::from_utf8_lossy(&shot.stderr)
    );
}

fn png_rgba(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    (info.width, info.height, buf)
}

fn fill_pixels(image: &(u32, u32, Vec<u8>)) -> usize {
    image
        .2
        .chunks_exact(4)
        .filter(|px| px[2] > 80 && px[0] < 120 && px[3] > 80)
        .count()
}

fn pixel_delta(left: &(u32, u32, Vec<u8>), right: &(u32, u32, Vec<u8>)) -> u64 {
    assert_eq!((left.0, left.1), (right.0, right.1));
    left.2
        .iter()
        .zip(right.2.iter())
        .map(|(a, b)| u64::from(a.abs_diff(*b)))
        .sum()
}

const LISTED_CONVERTERS: &[(&str, u16)] = &[
    ("DataConverterStringPad", 530),
    ("DataConverterStringTrim", 532),
    ("DataConverterToString", 490),
    ("DataConverterStringRemoveZeros", 531),
    ("DataConverterStringTemplate", 177),
    ("DataConverterRounder", 489),
    ("DataConverterOperation", 516),
    ("DataConverterRangeMapper", 519),
    ("DataConverterInterpolator", 534),
    ("DataConverterFormula", 536),
    ("DataConverterToNumber", 617),
    ("DataConverterBooleanNegate", 535),
    ("DataConverterNumberToList", 568),
    ("DataConverterListToLength", 591),
    ("DataConverterTrigger", 504),
    ("DataConverterGroup", 499),
];

#[test]
fn view_model_number_bind_changes_a_property_at_runtime() {
    let project = fixture("data-number-bind");
    assert_authored(
        &project,
        &[
            "ViewModel",
            "ViewModelPropertyNumber",
            "ViewModelInstance",
            "ViewModelInstanceNumber",
            "DataBind",
        ],
    );

    let dir = temp_dir("number-bind");
    let riv = dir.join("bound.riv");
    let file = export_file(&project, &riv);
    let keys = type_keys(&file);
    for expected in [435, 431, 437, 442] {
        assert!(
            keys.contains(&expected),
            "exported bind fixture missing type {expected}: {keys:?}"
        );
    }
    assert!(
        keys.contains(&446) || keys.contains(&447),
        "exported bind fixture missing DataBind: {keys:?}"
    );
    let artboard = file
        .objects
        .iter()
        .find(|object| object.type_key == 1 && object.name() == Some("Main"))
        .expect("Main artboard");
    assert!(
        artboard.property(583).is_some(),
        "artboard must name its view model"
    );
    let rectangle = file
        .objects
        .iter()
        .find(|object| object.type_key == 7)
        .expect("bound rectangle");
    let authored_width = rectangle
        .property(20)
        .and_then(|property| property.value.as_f32())
        .expect("rectangle width");
    assert_eq!(
        authored_width, 40.0,
        "the authored width stays 40; the bind changes it at runtime"
    );

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping runtime bind playback: MIT runtime is not linked");
        return;
    }

    let bound_png = dir.join("bound.png");
    let unbound_png = dir.join("unbound.png");
    let wide_png = dir.join("wide.png");
    screenshot(&project, &bound_png);
    screenshot(&fixture("data-number-bind-unbound"), &unbound_png);
    screenshot(&fixture("data-number-bind-wide"), &wide_png);

    let bound = png_rgba(&fs::read(&bound_png).unwrap());
    let unbound = png_rgba(&fs::read(&unbound_png).unwrap());
    let wide = png_rgba(&fs::read(&wide_png).unwrap());
    let bound_fill = fill_pixels(&bound);
    let unbound_fill = fill_pixels(&unbound);
    let wide_fill = fill_pixels(&wide);
    assert!(
        bound_fill > unbound_fill * 3,
        "bound width should follow the view-model number 320, not the authored 40: bound {bound_fill}, unbound {unbound_fill}, wide {wide_fill}"
    );
    assert!(
        pixel_delta(&bound, &wide) < pixel_delta(&bound, &unbound),
        "runtime bind should draw the wide bar: delta-to-wide {}, delta-to-unbound {}",
        pixel_delta(&bound, &wide),
        pixel_delta(&bound, &unbound)
    );
}

#[test]
fn converter_fixtures_cover_listed_converter_types() {
    let project = fixture("data-converters");
    let mut names: Vec<&str> = LISTED_CONVERTERS.iter().map(|(name, _)| *name).collect();
    names.extend([
        "DataConverterOperationValue",
        "DataConverterGroupItem",
        "StringTemplateArgumentString",
        "StringTemplateArgumentNumber",
        "FormulaTokenInput",
        "FormulaTokenOperation",
        "FormulaTokenValue",
        "ViewModel",
        "DataBind",
    ]);
    assert_authored(&project, &names);

    let dir = temp_dir("converters");
    let file = export_file(&project, &dir.join("converters.riv"));
    let keys = type_keys(&file);
    for (name, key) in LISTED_CONVERTERS {
        assert!(
            keys.contains(key),
            "converter fixture missing {name} ({key}): {keys:?}"
        );
    }
    for (name, key) in [
        ("DataConverterOperationValue", 500),
        ("DataConverterGroupItem", 498),
        ("StringTemplateArgumentString", 157),
        ("StringTemplateArgumentNumber", 176),
        ("FormulaTokenInput", 545),
        ("FormulaTokenOperation", 541),
        ("FormulaTokenValue", 543),
    ] {
        assert!(
            keys.contains(&key),
            "converter fixture missing {name} ({key}): {keys:?}"
        );
    }
    let interpolators = file
        .objects
        .iter()
        .filter(|object| object.type_key == 534)
        .count();
    assert!(
        interpolators >= 2,
        "listed interpolator and color interpolator both export as DataConverterInterpolator, got {interpolators}"
    );
    let converter_names: BTreeSet<&str> = file
        .objects
        .iter()
        .filter(|object| LISTED_CONVERTERS.iter().any(|(_, key)| *key == object.type_key))
        .filter_map(object_name)
        .collect();
    for expected in [
        "pad",
        "trim",
        "toString",
        "trailingZeros",
        "template",
        "round",
        "calculate",
        "rangeMap",
        "numberInterp",
        "formula",
        "toNumber",
        "toggle",
        "numberToList",
        "listToLength",
        "colorInterp",
        "triggerConv",
        "chain",
    ] {
        assert!(
            converter_names.contains(expected),
            "converter fixture missing named converter {expected}: {converter_names:?}"
        );
    }
    assert!(
        !keys.contains(&629),
        "script converters stay out of scope for this issue"
    );
}

#[test]
fn deprecated_nested_text_setters_still_import() {
    let source = fixture("nested-text").join("nested-text.riv");
    assert!(
        source.exists(),
        "missing nested text fixture {}",
        source.display()
    );
    let original = read_riv(&fs::read(&source).unwrap()).expect("read nested text fixture");
    assert!(
        original.objects.iter().any(|object| object.type_key == 92),
        "fixture must contain a nested artboard"
    );
    let caption = original.objects.iter().find(|object| {
        object.type_key == 135 && object.name() == Some("Caption")
    });
    let caption = caption.expect("fixture must contain the named nested text run Caption");
    match caption.property(268).map(|property| &property.value) {
        Some(PropertyValue::Bytes(bytes)) => {
            assert_eq!(bytes.as_slice(), b"Hello");
        }
        other => panic!("Caption text missing: {other:?}"),
    }

    let dir = temp_dir("nested-text");
    let project = dir.join("imported");
    let (ok, json, stderr) = run_json(&[
        "import",
        source.to_str().unwrap(),
        "--project",
        project.to_str().unwrap(),
        "--format=json",
    ]);
    assert!(ok && json["ok"] == true, "import failed: {stderr} {json}");

    let exported = dir.join("round.riv");
    let round = export_file(&project, &exported);
    assert_eq!(
        original.objects, round.objects,
        "import must keep nested artboard text runs used by deprecated nested text setters"
    );
    assert!(
        round.objects.iter().any(|object| {
            object.type_key == 92 && object.name() == Some("Badge")
        }),
        "imported file lost NestedArtboard Badge"
    );
    assert!(
        round.objects.iter().any(|object| {
            object.type_key == 135 && object.name() == Some("Caption")
        }),
        "imported file lost nested TextValueRun Caption"
    );
}
