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
