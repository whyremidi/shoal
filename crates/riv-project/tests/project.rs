use riv_project::{compile_project, lookup_schema, parse_project_rml, SchemaQuery};
use std::fs;
use std::path::PathBuf;

fn temp_project() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shoal-project-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(dir.join("scene")).unwrap();
    fs::write(
        dir.join("shoal.toml"),
        "default_artboard = \"Main\"\n",
    )
    .unwrap();
    fs::write(
        dir.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400" originX="0" originY="0">
    <Shape name="Box" x="200" y="200">
      <Rectangle name="Path" width="160" height="160" originX="0.5" originY="0.5"/>
      <Fill name="Fill">
        <SolidColor name="Color" colorValue="FF3366FF"/>
      </Fill>
    </Shape>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    dir
}

#[test]
fn starter_scene_compiles() {
    let dir = temp_project();
    let compiled = compile_project(&dir);
    assert!(
        compiled.diagnostics.iter().all(|d| !d.is_error()),
        "{:?}",
        compiled.diagnostics
    );
    assert!(compiled.file.objects.iter().any(|o| o.type_key == 1));
    assert!(compiled.file.objects.iter().any(|o| o.type_key == 7));
}

#[test]
fn bad_number_reports_location() {
    let dir = temp_project();
    fs::write(
        dir.join("scene/main.rml"),
        "<Rive version=\"1\" kind=\"fragment\"><Artboard name=\"Main\" width=\"nope\" height=\"10\"/></Rive>\n",
    )
    .unwrap();
    let compiled = compile_project(&dir);
    let err = compiled
        .diagnostics
        .iter()
        .find(|d| d.code == "rml.number")
        .expect("number diagnostic");
    assert_eq!(err.line, 1);
    assert!(err.column >= 1);
    assert!(!err.file.is_empty());
    assert!(!err.message.is_empty());
}

#[test]
fn unknown_rml_is_not_silent() {
    let dir = temp_project();
    fs::write(
        dir.join("scene/main.rml"),
        "<Rive version=\"1\" kind=\"fragment\"><Artboard name=\"Main\" width=\"10\" height=\"10\"><Mystery/></Artboard></Rive>\n",
    )
    .unwrap();
    let scene = parse_project_rml(&dir);
    assert!(scene
        .diagnostics
        .iter()
        .any(|d| d.code == "rml.unknown_type"));
}

#[test]
fn schema_names_phase1_types() {
    let result = lookup_schema(&SchemaQuery {
        name: Some("Rectangle".into()),
        search: None,
        animatable: false,
        bindable: false,
    });
    assert_eq!(result.types.len(), 1);
    assert!(result.types[0]
        .properties
        .iter()
        .any(|p| p.name == "width"));
}

#[test]
fn legacy_manifest_still_loads() {
    let dir = temp_project();
    fs::rename(dir.join("shoal.toml"), dir.join("rive-stack.toml")).unwrap();
    let compiled = compile_project(&dir);
    assert!(
        compiled.diagnostics.iter().all(|d| !d.is_error()),
        "{:?}",
        compiled.diagnostics
    );
}

#[test]
fn missing_manifest_is_an_error() {
    let dir = temp_project();
    fs::remove_file(dir.join("shoal.toml")).unwrap();
    let compiled = compile_project(&dir);
    assert!(compiled
        .diagnostics
        .iter()
        .any(|d| d.code == "manifest.missing" && d.is_error()));
}

#[test]
fn invalid_manifest_is_an_error() {
    let dir = temp_project();
    fs::write(dir.join("shoal.toml"), "not a key value pair\n").unwrap();
    let compiled = compile_project(&dir);
    assert!(compiled
        .diagnostics
        .iter()
        .any(|d| d.code == "manifest.parse" && d.is_error()));
}

#[test]
fn starter_artboard_keeps_size_and_fill() {
    let dir = temp_project();
    let compiled = compile_project(&dir);
    let board = compiled
        .file
        .objects
        .iter()
        .find(|o| o.type_key == 1)
        .expect("artboard");
    assert_eq!(board.name(), Some("Main"));
    assert_eq!(
        board.property(7).and_then(|p| p.value.as_f32()),
        Some(400.0)
    );
    assert_eq!(
        board.property(8).and_then(|p| p.value.as_f32()),
        Some(400.0)
    );
    let color = compiled
        .file
        .objects
        .iter()
        .find(|o| o.type_key == 18)
        .and_then(|o| o.property(37))
        .and_then(|p| p.value.as_color());
    assert_eq!(color, Some(0xFF3366FF));
}

#[test]
fn schema_search_and_filters() {
    let search = lookup_schema(&SchemaQuery {
        name: None,
        search: Some("rect".into()),
        animatable: false,
        bindable: false,
    });
    assert_eq!(search.types.len(), 1);
    assert_eq!(search.types[0].name, "Rectangle");

    let animatable = lookup_schema(&SchemaQuery {
        name: Some("Artboard".into()),
        search: None,
        animatable: true,
        bindable: false,
    });
    assert!(animatable.types[0]
        .properties
        .iter()
        .all(|property| property.animatable));
    assert!(animatable.types[0]
        .properties
        .iter()
        .any(|property| property.name == "width"));
    assert!(!animatable.types[0]
        .properties
        .iter()
        .any(|property| property.name == "name"));

    let missing = lookup_schema(&SchemaQuery {
        name: Some("NotAType".into()),
        search: None,
        animatable: false,
        bindable: false,
    });
    assert!(missing.types.is_empty());
}

#[test]
fn import_preserves_unknown_objects_and_reports_them() {
    let dir = temp_project();
    let project = dir.join("imported");
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/corpus/paintless_trim.riv");
    let report = riv_project::import_riv(&project, &fixture).expect("import");
    assert!(project.join("preserved/source.riv").exists());
    assert_eq!(
        fs::read(project.join("preserved/source.riv")).unwrap(),
        fs::read(&fixture).unwrap()
    );
    assert!(report
        .diagnostics
        .iter()
        .any(|d| d.code == "import.preserved"));
    let warnings: Vec<_> = report
        .diagnostics
        .iter()
        .filter(|d| d.code == "import.unauthored")
        .map(|d| d.message.clone())
        .collect();
    assert!(warnings.iter().all(|message| !message.contains("Stroke")));
    assert!(warnings.iter().all(|message| !message.contains("TrimPath")));
    assert!(warnings.iter().any(|message| message.contains("type 94")));

    let compiled = compile_project(&project);
    assert!(compiled
        .diagnostics
        .iter()
        .all(|diagnostic| !diagnostic.is_error()));
    assert_eq!(compiled.file.objects, report.file.objects);
}

#[test]
fn unreadable_preserved_import_is_an_error() {
    let dir = temp_project();
    fs::create_dir_all(dir.join("preserved")).unwrap();
    fs::write(dir.join("preserved/source.riv"), b"not-a-riv").unwrap();
    let compiled = compile_project(&dir);
    assert!(compiled
        .diagnostics
        .iter()
        .any(|d| d.code == "import.preserved_unreadable" && d.is_error()));
}

#[test]
fn missing_scene_is_reported() {
    let dir = temp_project();
    fs::remove_file(dir.join("scene/main.rml")).unwrap();
    let scene = parse_project_rml(&dir);
    assert!(scene.diagnostics.iter().any(|d| d.is_error()));
}

#[test]
fn authored_trim_and_blend_write_runtime_properties() {
    let dir = temp_project();
    fs::write(
        dir.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="100" height="100">
    <Shape name="Box" x="50" y="50">
      <Rectangle width="40" height="40"/>
      <Stroke name="Edge" thickness="4" blendMode="multiply">
        <SolidColor colorValue="FFFF0000"/>
        <TrimPath name="Trim" start="0.2" end="0.8"/>
        <GroupEffect name="Shared">
          <TrimPath start="0" end="1" mode="synchronized"/>
        </GroupEffect>
      </Stroke>
      <Fill name="Paint" blendMode="screen" isVisible="true">
        <SolidColor colorValue="FF00FF00"/>
        <TargetEffect target="Shared"/>
      </Fill>
    </Shape>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    let compiled = compile_project(&dir);
    assert!(
        compiled.diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{:?}",
        compiled.diagnostics
    );
    let trims: Vec<_> = compiled.file.objects.iter().filter(|object| object.type_key == 47).collect();
    assert_eq!(trims.len(), 2);
    assert_eq!(format!("{:?}", trims[0].property(117).unwrap().value), "Uint(1)");
    assert_eq!(format!("{:?}", trims[1].property(117).unwrap().value), "Uint(2)");
    let stroke = compiled.file.objects.iter().find(|object| object.type_key == 24).unwrap();
    assert_eq!(format!("{:?}", stroke.property(747).unwrap().value), "Uint(24)");
    let fill = compiled.file.objects.iter().find(|object| object.type_key == 20).unwrap();
    assert_eq!(format!("{:?}", fill.property(747).unwrap().value), "Uint(14)");
    assert!(compiled.file.objects.iter().any(|object| object.type_key == 645));
    assert!(compiled.file.objects.iter().any(|object| object.type_key == 644));
}

#[test]
fn image_paint_follow_path_and_text_input_write_playback_objects() {
    let dir = temp_project();
    fs::create_dir_all(dir.join("assets")).unwrap();
    fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/16-image/assets/badge.png"),
        dir.join("assets/badge.png"),
    )
    .unwrap();
    fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/15-text/assets/Inter.ttf"),
        dir.join("assets/Inter.ttf"),
    )
    .unwrap();
    fs::write(
        dir.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="200" height="120">
    <Shape name="Painted" x="40" y="40">
      <Rectangle width="40" height="40"/>
      <Fill><PaintImage asset="badge.png"/></Fill>
    </Shape>
    <Shape name="Path" x="8" y="80">
      <PointsPath name="Curve" isClosed="false">
        <StraightVertex x="0" y="0"/>
        <StraightVertex x="80" y="0"/>
      </PointsPath>
    </Shape>
    <Text name="Follow" x="8" y="8" width="160" height="32">
      <TextValueRun text="Hi" style="Body"/>
      <TextStylePaint name="Body" font="Inter.ttf" fontSize="20">
        <Fill><SolidColor colorValue="FFFFFFFF"/></Fill>
      </TextStylePaint>
      <TextModifierGroup>
        <TextFollowPathModifier target="Curve"/>
      </TextModifierGroup>
    </Text>
    <TextInput name="Field" x="8" y="90" text="Edit"/>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    let compiled = compile_project(&dir);
    assert!(
        compiled.diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{:?}",
        compiled.diagnostics
    );
    let types: Vec<u16> = compiled.file.objects.iter().map(|object| object.type_key).collect();
    assert!(types.contains(&113));
    assert!(types.contains(&18));
    assert!(types.contains(&158));
    assert!(types.contains(&547));
    assert!(types.contains(&569));
    assert!(types.contains(&572));
    assert!(types.contains(&571));
}

#[test]
fn schema_lists_phase2_types() {
    let ellipse = lookup_schema(&SchemaQuery {
        name: Some("Ellipse".into()),
        search: None,
        animatable: false,
        bindable: false,
    });
    assert_eq!(ellipse.types[0].type_key, 4);
    let text = lookup_schema(&SchemaQuery {
        name: Some("Text".into()),
        search: None,
        animatable: false,
        bindable: false,
    });
    assert_eq!(text.types[0].name, "Text");
}

#[test]
fn referenced_image_omits_embedded_bytes() {
    let dir = temp_project();
    fs::create_dir_all(dir.join("assets")).unwrap();
    fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/16-image/assets/badge.png"),
        dir.join("assets/badge.png"),
    )
    .unwrap();
    fs::write(
        dir.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="64" height="64">
    <Image name="Badge" x="0" y="0" asset="badge.png" embed="false"/>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    let compiled = compile_project(&dir);
    assert!(compiled.diagnostics.iter().all(|d| !d.is_error()), "{:?}", compiled.diagnostics);
    assert!(compiled.file.objects.iter().any(|o| o.type_key == 105));
    assert!(!compiled.file.objects.iter().any(|o| o.type_key == 106));
}

#[test]
fn jpeg_and_webp_embed() {
    for file in ["swatch.jpg", "swatch.webp"] {
        let dir = temp_project();
        fs::create_dir_all(dir.join("assets")).unwrap();
        fs::copy(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/assets").join(file),
            dir.join("assets").join(file),
        )
        .unwrap();
        fs::write(
            dir.join("scene/main.rml"),
            format!(
                r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="64" height="64">
    <Image name="Swatch" x="0" y="0" asset="{file}"/>
  </Artboard>
</Rive>
"#
            ),
        )
        .unwrap();
        let compiled = compile_project(&dir);
        assert!(compiled.diagnostics.iter().all(|d| !d.is_error()), "{file}: {:?}", compiled.diagnostics);
        assert!(compiled.file.objects.iter().any(|o| o.type_key == 105));
        assert!(compiled.file.objects.iter().any(|o| o.type_key == 106));
    }
}

#[test]
fn svg_compiles_to_paths() {
    let dir = temp_project();
    fs::create_dir_all(dir.join("assets")).unwrap();
    fs::write(
        dir.join("assets/mark.svg"),
        r##"<svg><rect x="4" y="4" width="20" height="12" fill="#ff0000"/></svg>"##,
    )
    .unwrap();
    fs::write(
        dir.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="64" height="64">
    <Svg asset="mark.svg" x="0" y="0"/>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    let compiled = compile_project(&dir);
    assert!(compiled.diagnostics.iter().all(|d| !d.is_error()), "{:?}", compiled.diagnostics);
    assert!(compiled.file.objects.iter().any(|o| o.type_key == 7));
}

#[test]
fn rtl_and_fallback_text_compile() {
    for (label, text) in [("rtl", "مرحبا"), ("fallback", "Hello 你")] {
        let dir = temp_project();
        fs::create_dir_all(dir.join("assets")).unwrap();
        fs::copy(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/15-text/assets/Inter.ttf"),
            dir.join("assets/Inter.ttf"),
        )
        .unwrap();
        fs::write(
            dir.join("scene/main.rml"),
            format!(
                r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="200" height="80">
    <Text name="Title" x="8" y="8" width="180" height="40" direction="{label}">
      <TextValueRun text="{text}" style="Body"/>
      <TextStylePaint name="Body" font="Inter.ttf" fontSize="24">
        <Fill><SolidColor colorValue="FFFFFFFF"/></Fill>
      </TextStylePaint>
    </Text>
  </Artboard>
</Rive>
"#
            ),
        )
        .unwrap();
        let compiled = compile_project(&dir);
        assert!(
            compiled.diagnostics.iter().all(|d| !d.is_error()),
            "{label}: {:?}",
            compiled.diagnostics
        );
        assert!(compiled.file.objects.iter().any(|o| o.type_key == 134));
    }
}

#[test]
fn open_url_self_writes_runtime_self_target() {
    let dir = temp_project();
    fs::write(
        dir.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="64" height="64">
    <OpenUrlEvent name="Docs" url="https://example.invalid/shoal" target="self"/>
    <OpenUrlEvent name="Here" url="https://example.invalid/here" target="_self"/>
    <OpenUrlEvent name="Blank" url="https://example.invalid/blank" target="blank"/>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    let compiled = compile_project(&dir);
    assert!(compiled.diagnostics.iter().all(|d| !d.is_error()), "{:?}", compiled.diagnostics);
    let target = |name: &str| {
        compiled
            .file
            .objects
            .iter()
            .find(|object| object.type_key == 131 && object.name() == Some(name))
            .and_then(|object| object.property(249))
            .and_then(|property| property.value.as_uint())
    };
    assert_eq!(target("Docs"), Some(2));
    assert_eq!(target("Here"), Some(2));
    assert_eq!(target("Blank"), Some(0));
}

#[test]
fn referenced_audio_keeps_display_name_when_it_matches_the_file_stem() {
    let dir = temp_project();
    fs::create_dir_all(dir.join("assets")).unwrap();
    fs::write(dir.join("assets/beep.wav"), b"RIFF").unwrap();
    fs::write(
        dir.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <AudioAsset name="beep" asset="beep.wav" embed="false"/>
  <Artboard name="Main" width="64" height="64"/>
</Rive>
"#,
    )
    .unwrap();
    let compiled = compile_project(&dir);
    assert!(compiled.diagnostics.iter().all(|d| !d.is_error()), "{:?}", compiled.diagnostics);
    let audio = compiled
        .file
        .objects
        .iter()
        .find(|object| object.type_key == 406)
        .expect("referenced audio asset");
    let audio_name = audio
        .property(203)
        .and_then(|property| property.value.as_str());
    assert_eq!(audio_name, Some("beep"));
    assert!(!compiled.file.objects.iter().any(|object| object.type_key == 106));
}

#[test]
fn referenced_blob_writes_the_source_file_name_when_the_display_name_differs() {
    let dir = temp_project();
    fs::create_dir_all(dir.join("assets")).unwrap();
    fs::write(dir.join("assets/mark.bin"), b"blob").unwrap();
    fs::write(
        dir.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <BlobAsset name="Logo" asset="mark.bin" embed="false"/>
  <Artboard name="Main" width="64" height="64"/>
</Rive>
"#,
    )
    .unwrap();
    let compiled = compile_project(&dir);
    assert!(compiled.diagnostics.iter().all(|d| !d.is_error()), "{:?}", compiled.diagnostics);
    let blob = compiled
        .file
        .objects
        .iter()
        .find(|object| object.type_key == 649)
        .expect("referenced blob asset");
    let blob_name = blob
        .property(203)
        .and_then(|property| property.value.as_str());
    assert_eq!(blob_name, Some("mark.bin"));
    assert!(!compiled.file.objects.iter().any(|object| object.type_key == 106));
}

fn semantic_parent(compiled: &riv_project::CompiledProject, name: &str) -> u64 {
    compiled
        .file
        .objects
        .iter()
        .find(|object| {
            object.type_key == 668
                && object
                    .property(4)
                    .and_then(|property| property.value.as_str())
                    == Some(name)
        })
        .and_then(|object| {
            object
                .property(5)
                .and_then(|property| property.value.as_uint())
        })
        .unwrap_or_else(|| panic!("no SemanticData parent for {name}"))
}

#[test]
fn semantic_data_target_parents_to_the_named_object() {
    let dir = temp_project();
    fs::write(
        dir.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="200">
    <Node name="Play" x="100" y="100">
      <SemanticData name="PlaySemantics" role="button" label="Play"/>
    </Node>
    <SemanticData name="PlayTarget" role="button" label="Play" target="Play"/>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    let compiled = compile_project(&dir);
    assert!(
        compiled.diagnostics.iter().all(|d| !d.is_error()),
        "{:?}",
        compiled.diagnostics
    );
    let nested_parent = semantic_parent(&compiled, "PlaySemantics");
    let targeted_parent = semantic_parent(&compiled, "PlayTarget");
    assert_eq!(targeted_parent, nested_parent);
    assert_ne!(targeted_parent, 0);
}

#[test]
fn semantic_data_missing_target_is_an_error() {
    let dir = temp_project();
    fs::write(
        dir.join("scene/main.rml"),
        r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="200">
    <SemanticData name="Orphan" role="button" label="Play" target="Missing"/>
  </Artboard>
</Rive>
"#,
    )
    .unwrap();
    let compiled = compile_project(&dir);
    assert!(
        compiled.diagnostics.iter().any(|d| d.is_error() && d.message.contains("Missing")),
        "{:?}",
        compiled.diagnostics
    );
}
