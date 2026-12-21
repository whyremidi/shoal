use riv_format::{read_riv, write_riv, FieldKind, PropertyValue, RivFile, RivObject};
use std::fs;
use std::path::PathBuf;

fn fixture(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/corpus")
        .join(name);
    fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

#[test]
fn rejects_bad_fingerprint_without_panic() {
    let err = read_riv(b"NOPE").unwrap_err();
    assert!(err.message.contains("fingerprint"));
}

#[test]
fn rejects_truncated_header_without_panic() {
    let err = read_riv(b"RIVE").unwrap_err();
    assert!(err.message.contains("ended") || err.message.contains("fingerprint") || !err.message.is_empty());
}

#[test]
fn rejects_major_6() {
    let mut bytes = b"RIVE".to_vec();
    bytes.push(6);
    bytes.push(0);
    bytes.push(0);
    bytes.push(0);
    let err = read_riv(&bytes).unwrap_err();
    assert!(err.message.contains("major"));
}

#[test]
fn paintless_trim_round_trips_objects() {
    let original = fixture("paintless_trim.riv");
    let file = read_riv(&original).expect("read fixture");
    assert_eq!(file.header.major, 7);
    assert!(file.objects.len() >= 3);
    assert!(file.objects.iter().any(|o| o.type_key == 1));
    let written = write_riv(&file);
    let again = read_riv(&written).expect("reread written");
    assert_eq!(file.objects, again.objects);
    assert_eq!(file.header.toc, again.header.toc);
}

#[test]
fn corpus_round_trip_keeps_unknown_objects() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/corpus");
    let mut checked = 0usize;
    let mut failed = Vec::new();
    for entry in walk(&root) {
        if entry.extension().and_then(|s| s.to_str()) != Some("riv") {
            continue;
        }
        let bytes = fs::read(&entry).unwrap();
        match read_riv(&bytes) {
            Ok(file) => {
                let written = write_riv(&file);
                match read_riv(&written) {
                    Ok(again) => {
                        if file.objects != again.objects {
                            failed.push(format!("{}: objects changed", entry.display()));
                        }
                    }
                    Err(err) => failed.push(format!("{}: rewrite unreadable: {err}", entry.display())),
                }
                checked += 1;
            }
            Err(err) => failed.push(format!("{}: {err}", entry.display())),
        }
    }
    assert!(checked > 20, "expected a public corpus, got {checked}");
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn two_writes_of_same_model_are_identical() {
    let mut file = RivFile::new_empty();
    let mut board = RivObject::new(1);
    board.set(7, FieldKind::Float, PropertyValue::Float(400.0));
    board.set(8, FieldKind::Float, PropertyValue::Float(400.0));
    file.objects.push(board);
    let a = write_riv(&file);
    let b = write_riv(&file);
    assert_eq!(a, b);
}

#[test]
fn empty_input_is_rejected() {
    let err = read_riv(&[]).unwrap_err();
    assert!(!err.message.is_empty());
}

#[test]
fn truncated_object_stream_is_rejected() {
    let original = fixture("paintless_trim.riv");
    let err = read_riv(&original[..original.len() / 2]).unwrap_err();
    assert!(!err.message.is_empty());
}

#[test]
fn rejects_major_8() {
    let mut bytes = b"RIVE".to_vec();
    bytes.extend_from_slice(&[8, 0, 0, 0]);
    let err = read_riv(&bytes).unwrap_err();
    assert!(err.message.contains("major"));
}

#[test]
fn header_fields_survive_round_trip() {
    let original = fixture("paintless_trim.riv");
    let file = read_riv(&original).expect("read fixture");
    assert_eq!(file.header.major, riv_format::FORMAT_MAJOR);
    let written = write_riv(&file);
    let again = read_riv(&written).expect("reread");
    assert_eq!(file.header.major, again.header.major);
    assert_eq!(file.header.minor, again.header.minor);
    assert_eq!(file.header.file_id, again.header.file_id);
    assert_eq!(file.header.toc, again.header.toc);
}

#[test]
fn paintless_trim_round_trip_is_byte_identical() {
    let original = fixture("paintless_trim.riv");
    let file = read_riv(&original).expect("read fixture");
    let written = write_riv(&file);
    assert_eq!(written, original);
    let unknown: Vec<u16> = file
        .objects
        .iter()
        .map(|object| object.type_key)
        .filter(|key| !matches!(*key, 1 | 3 | 7 | 18 | 20 | 23))
        .collect();
    assert!(unknown.contains(&24), "Stroke should survive: {unknown:?}");
    assert!(unknown.contains(&47), "TrimPath should survive: {unknown:?}");
    assert!(unknown.contains(&94), "type 94 should survive: {unknown:?}");
}

#[test]
fn unknown_property_key_round_trips_through_toc() {
    let unknown_key = (1u16..=u16::MAX)
        .find(|key| riv_format::property_fields::property_field_id(*key) < 0)
        .expect("registry should leave at least one property key unknown");
    let mut file = RivFile::new_empty();
    let mut object = RivObject::new(40000);
    object.set(
        unknown_key,
        FieldKind::Bytes,
        PropertyValue::Bytes(b"keep-me".to_vec()),
    );
    file.objects.push(object);
    let written = write_riv(&file);
    let again = read_riv(&written).expect("unknown key should read back");
    assert_eq!(again.objects.len(), 1);
    assert_eq!(again.objects[0].type_key, 40000);
    let property = again.objects[0]
        .property(unknown_key)
        .expect("unknown property");
    assert_eq!(property.value, PropertyValue::Bytes(b"keep-me".to_vec()));
    assert_eq!(write_riv(&again), written);
}

#[test]
fn every_field_kind_round_trips() {
    let mut file = RivFile::new_empty();
    file.header.file_id = 42;
    let mut object = RivObject::new(1);
    object.set(4, FieldKind::Bytes, PropertyValue::Bytes(b"Main".to_vec()));
    object.set(7, FieldKind::Float, PropertyValue::Float(320.0));
    object.set(37, FieldKind::Color, PropertyValue::Color(0xFF3366FF));
    object.set(5, FieldKind::Uint, PropertyValue::Uint(9));
    object.set(32, FieldKind::Bool, PropertyValue::Bool(true));
    file.objects.push(object);
    let written = write_riv(&file);
    let again = read_riv(&written).unwrap();
    assert_eq!(again.header.file_id, 42);
    assert_eq!(again.objects[0].name(), Some("Main"));
    assert_eq!(
        again.objects[0].property(7).unwrap().value.as_f32(),
        Some(320.0)
    );
    assert_eq!(
        again.objects[0].property(37).unwrap().value.as_color(),
        Some(0xFF3366FF)
    );
    assert_eq!(again.objects[0].property(5).unwrap().value.as_uint(), Some(9));
    assert_eq!(
        again.objects[0].property(32).unwrap().value,
        PropertyValue::Bool(true)
    );
}

#[test]
fn corpus_rewrite_is_readable_and_stable() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/corpus");
    let mut checked = 0usize;
    for entry in walk(&root) {
        if entry.extension().and_then(|s| s.to_str()) != Some("riv") {
            continue;
        }
        let bytes = fs::read(&entry).unwrap();
        let file = read_riv(&bytes).unwrap_or_else(|err| panic!("{}: {err}", entry.display()));
        let written = write_riv(&file);
        let again = read_riv(&written).unwrap();
        assert_eq!(file.objects, again.objects, "{}", entry.display());
        assert_eq!(write_riv(&again), written, "{}", entry.display());
        checked += 1;
    }
    assert_eq!(checked, 334);
}

#[test]
fn splash_findings_ignore_manifest_assets_and_ordinary_rive_names() {
    let mut clean = RivFile::new_empty();
    let mut board = RivObject::new(riv_format::TYPE_ARTBOARD);
    board.set(
        riv_format::PROP_NAME,
        FieldKind::Bytes,
        PropertyValue::Bytes(b"Main".to_vec()),
    );
    clean.objects.push(board);
    assert!(riv_format::splash_findings(&clean).is_empty());

    let mut branded = clean.clone();
    branded.objects[0].set(
        riv_format::PROP_NAME,
        FieldKind::Bytes,
        PropertyValue::Bytes(b"Rive Splash".to_vec()),
    );
    assert!(!riv_format::splash_findings(&branded).is_empty());

    let mut ordinary = clean.clone();
    ordinary.objects[0].set(
        riv_format::PROP_NAME,
        FieldKind::Bytes,
        PropertyValue::Bytes(b"NuRiveWordmark01".to_vec()),
    );
    assert!(riv_format::splash_findings(&ordinary).is_empty());

    let mut manifest = RivFile::new_empty();
    manifest
        .objects
        .push(RivObject::new(riv_format::TYPE_MANIFEST_ASSET));
    assert!(riv_format::splash_findings(&manifest).is_empty());
}

#[test]
fn splash_findings_flag_enabled_watermark_section() {
    let mut file = RivFile::new_empty();
    file.objects
        .push(RivObject::new(riv_format::TYPE_MANIFEST_ASSET));
    let mut contents = RivObject::new(riv_format::TYPE_FILE_ASSET_CONTENTS);
    // section id 2, size 3, version 1, flags 1, artboard index 0
    contents.set(
        riv_format::PROP_FILE_BYTES,
        FieldKind::Bytes,
        PropertyValue::Bytes(vec![2, 3, 1, 1, 0]),
    );
    file.objects.push(contents);
    assert!(!riv_format::splash_findings(&file).is_empty());
}

#[test]
fn type_names_cover_phase1_objects() {
    assert_eq!(riv_format::type_name(1), Some("Artboard"));
    assert_eq!(riv_format::type_name(7), Some("Rectangle"));
    assert_eq!(riv_format::type_name(20), Some("Fill"));
}

#[test]
fn indexes_find_the_artboard() {
    let file = read_riv(&fixture("paintless_trim.riv")).unwrap();
    let indexes = riv_format::resolve_indexes(&file);
    assert!(!indexes.artboards.is_empty());
    assert_eq!(indexes.objects, file.objects.len());
}

fn walk(root: &PathBuf) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(path);
            }
        }
    }
    out
}
