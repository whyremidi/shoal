use riv_project::{compile_project, lookup_schema, parse_project_rml, SchemaQuery};
use std::fs;
use std::path::PathBuf;

fn temp_project() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rive-stack-project-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(dir.join("scene")).unwrap();
    fs::write(
        dir.join("rive-stack.toml"),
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
