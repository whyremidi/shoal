//! Issue 32 acceptance checks for the Phase 5 interface freeze.
//! These tests read `docs/interfaces/phase-5.md`. They do not require the
//! `test` command, AnimaScript compilation, or GPU playback to ship yet.

use riv_format::read_riv;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_shoal"))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn contract_path() -> PathBuf {
    repo_root().join("docs/interfaces/phase-5.md")
}

fn contract() -> String {
    let path = contract_path();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shoal-phase5-{label}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn section<'a>(doc: &'a str, heading: &str) -> &'a str {
    let start = doc
        .find(heading)
        .unwrap_or_else(|| panic!("missing heading {heading}"));
    let rest = &doc[start + heading.len()..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    &rest[..end]
}

fn json_block_after(doc: &str, heading: &str) -> serde_json::Value {
    let body = section(doc, heading);
    let fence = body
        .find("```json")
        .unwrap_or_else(|| panic!("missing JSON sample under {heading}"));
    let after = &body[fence + "```json".len()..];
    let end = after.find("```").expect("unterminated JSON sample");
    serde_json::from_str(after[..end].trim()).unwrap_or_else(|e| panic!("{heading} JSON: {e}"))
}

fn schema_type_rows(doc: &str) -> HashMap<String, u64> {
    let body = section(doc, "## Schema rows");
    let mut rows = HashMap::new();
    let mut in_table = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("| Type | type_key |") {
            in_table = true;
            continue;
        }
        if in_table && trimmed.starts_with("| ---") {
            continue;
        }
        if in_table {
            if !trimmed.starts_with('|') {
                break;
            }
            let cells: Vec<&str> = trimmed
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            assert_eq!(cells.len(), 2, "{trimmed}");
            let name = cells[0].trim_matches('`').to_string();
            let key: u64 = cells[1].parse().unwrap_or_else(|_| panic!("{trimmed}"));
            assert!(
                rows.insert(name.clone(), key).is_none(),
                "duplicate schema row {name}"
            );
        }
    }
    assert!(!rows.is_empty(), "schema type table is empty");
    rows
}

fn schema_property_rows(doc: &str) -> Vec<(String, String, u64, String)> {
    let body = section(doc, "## Schema rows");
    let mut rows = Vec::new();
    let mut in_table = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("| Type | Property | key | kind |") {
            in_table = true;
            continue;
        }
        if in_table && trimmed.starts_with("| ---") {
            continue;
        }
        if in_table {
            if !trimmed.starts_with('|') {
                break;
            }
            let cells: Vec<&str> = trimmed
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            assert_eq!(cells.len(), 4, "{trimmed}");
            let key: u64 = cells[2].parse().unwrap_or_else(|_| panic!("{trimmed}"));
            rows.push((
                cells[0].trim_matches('`').to_string(),
                cells[1].trim_matches('`').to_string(),
                key,
                cells[3].to_string(),
            ));
        }
    }
    assert!(!rows.is_empty(), "schema property table is empty");
    rows
}

fn walk(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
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

const REQUIRED_SCHEMA_ROWS: &[(&str, u64)] = &[
    ("ScriptAsset", 529),
    ("ScriptModuleAsset", 1071),
    ("ShaderAsset", 970),
    ("TextAsset", 971),
    ("FileAssetContents", 106),
    ("ScriptedDrawable", 603),
    ("ScriptedLayout", 637),
    ("ScriptedDataConverter", 629),
    ("ScriptedPathEffect", 640),
    ("ScriptedListenerAction", 646),
    ("ScriptedTransitionCondition", 647),
    ("ScriptedTransition", 110),
    ("ScriptedInterpolator", 972),
    ("ScriptInputNumber", 611),
    ("ScriptInputString", 627),
    ("ScriptInputBoolean", 631),
    ("ScriptInputColor", 626),
    ("ScriptInputTrigger", 618),
    ("ScriptInputViewModelProperty", 612),
    ("ScriptInputArtboard", 621),
    ("ScriptInputBytes", 195),
    ("ScriptInputComponent", 199),
    ("ScriptInputVector", 205),
    ("ScriptExport", 198),
    ("BitmapCache", 136),
    ("LayerMask", 154),
    ("Feather", 533),
    ("Mesh", 109),
];

const REQUIRED_PROPERTY_KEYS: &[(&str, &str, u64, &str)] = &[
    ("ScriptAsset", "name", 203, "string"),
    ("ScriptAsset", "generatorFunctionRef", 893, "uint"),
    ("ScriptAsset", "isModule", 914, "bool"),
    ("ScriptAsset", "serializedImplementedMethods", 1022, "uint"),
    ("ScriptModuleAsset", "language", 1087, "uint"),
    ("ShaderAsset", "name", 203, "string"),
    ("TextAsset", "folderPath", 926, "string"),
    ("FileAssetContents", "bytes", 212, "bytes"),
    ("FileAssetContents", "signature", 911, "bytes"),
    ("ScriptedDrawable", "scriptAssetId", 848, "id"),
    ("ScriptedDataConverter", "scriptAssetId", 892, "id"),
    ("ScriptedPathEffect", "scriptAssetId", 912, "id"),
    ("ScriptedListenerAction", "scriptAssetId", 930, "id"),
    ("ScriptedTransitionCondition", "scriptAssetId", 931, "id"),
    ("ScriptedInterpolator", "scriptAssetId", 1015, "id"),
    ("BitmapCache", "resolution", 417, "float"),
    ("BitmapCache", "cacheFlags", 418, "uint"),
    ("LayerMask", "sourceId", 459, "id"),
    ("LayerMask", "maskFlags", 460, "uint"),
    ("Feather", "strength", 749, "float"),
];

const DIAGNOSTIC_CODES: &[&str] = &[
    "signature.required",
    "signature.luau",
    "signature.shader",
];

#[test]
fn phase5_contract_exists_and_names_scripting_signatures_gpu_and_test() {
    let path = contract_path();
    assert!(path.is_file(), "missing {}", path.display());
    let doc = contract();
    for heading in [
        "### Scripting",
        "### Preserve-only Luau and shaders",
        "### GPU",
        "## Schema rows",
        "## Diagnostics",
        "## `test`",
        "## Compatibility",
    ] {
        assert!(doc.contains(heading), "contract missing {heading}");
    }
    for name in [
        "animascript",
        "luau",
        "shader",
        "gpu canvas",
        "signature",
        "test",
    ] {
        assert!(
            doc.to_ascii_lowercase().contains(name),
            "contract does not name {name}"
        );
    }
    let scripting = section(&doc, "### Scripting");
    assert!(scripting.contains("AnimaScript"));
    assert!(scripting.contains("ScriptAsset"));
    assert!(scripting.contains("ScriptModuleAsset"));
    assert!(
        scripting.to_ascii_lowercase().contains("feasibility"),
        "scripting section must name the AnimaScript feasibility gate"
    );
    let preserve = section(&doc, "### Preserve-only Luau and shaders");
    assert!(preserve.contains("Luau"));
    assert!(preserve.contains("ShaderAsset") || preserve.contains("shader"));
    assert!(preserve.contains("signature"));
    let gpu = section(&doc, "### GPU");
    assert!(gpu.contains("GPU Canvas") || gpu.contains("gpuCanvas"));
    assert!(gpu.contains("Rive Renderer"));
    assert!(
        doc.contains("does not add `test`"),
        "contract should freeze `test` JSON without claiming that CLI command exists yet"
    );
}

#[test]
fn phase5_script_asset_records_and_schema_rows_are_listed() {
    let doc = contract();
    let schema = section(&doc, "## `schema`");
    assert!(schema.contains("result.types"));
    assert!(schema.contains("type_key"));
    assert!(schema.contains("\"name\", \"key\", \"kind\", \"animatable\", \"bindable\""));

    let rows = schema_type_rows(&doc);
    for (name, key) in REQUIRED_SCHEMA_ROWS {
        let got = rows
            .get(*name)
            .unwrap_or_else(|| panic!("schema row missing {name}"));
        assert_eq!(*got, *key, "{name} type_key");
    }

    let scripting = section(&doc, "### Scripting");
    for protocol in [
        "node",
        "layout",
        "converter",
        "path effect",
        "transition condition",
        "transition",
        "listener action",
        "blank",
        "test",
        "file format",
        "text file format",
    ] {
        assert!(
            scripting.to_ascii_lowercase().contains(protocol),
            "AnimaScript protocol missing: {protocol}"
        );
    }
    assert!(scripting.contains("fetch"));
    assert!(scripting.contains("decodeFile"));
    assert!(
        scripting.to_ascii_lowercase().contains("off"),
        "script fetch stays off until the host enables it"
    );

    let properties = schema_property_rows(&doc);
    for (ty, prop, key, kind) in REQUIRED_PROPERTY_KEYS {
        assert!(
            properties
                .iter()
                .any(|(t, p, k, kd)| t == ty && p == prop && k == key && kd == kind),
            "missing property key {ty}.{prop} = {key} ({kind})"
        );
    }
    assert!(doc.contains("`ScriptAsset` stays type key 529"));
    assert!(doc.contains("`ShaderAsset` stays type key 970"));
    assert!(doc.contains("`FileAssetContents` stays type key 106"));
}

#[test]
fn phase5_unsigned_signature_diagnostic_codes_are_shared() {
    let doc = contract();
    let diagnostics = section(&doc, "## Diagnostics");
    for code in DIAGNOSTIC_CODES {
        assert!(
            diagnostics.contains(&format!("`{code}`")),
            "shared diagnostic code missing {code}"
        );
    }
    for field in ["severity", "code", "file", "line", "column", "message"] {
        assert!(
            diagnostics.contains(field),
            "diagnostic object missing {field}"
        );
    }
    assert!(
        diagnostics
            .to_ascii_lowercase()
            .contains("official")
            && diagnostics.to_ascii_lowercase().contains("refuse"),
        "diagnostics must say official product runtimes refuse unsigned Luau or shaders"
    );
    assert!(
        diagnostics.to_ascii_lowercase().contains("does not claim")
            || diagnostics.to_ascii_lowercase().contains("does not forge")
            || doc.to_ascii_lowercase().contains("does not forge"),
        "contract must say this stack does not forge or claim a Rive signature"
    );
    assert!(
        diagnostics.contains("verify") || diagnostics.contains("inspect"),
        "unsigned official-runtime refusal is reported by verify or inspect"
    );
}

#[test]
fn phase5_gpu_host_flags_are_specified() {
    let doc = contract();
    let gpu = section(&doc, "### GPU");
    for name in [
        "GPU Canvas",
        "Rive Renderer",
        "bitmap cache",
        "layer mask",
        "feather",
        "shader",
        "3D",
        "camera",
        "light",
    ] {
        assert!(
            gpu.to_ascii_lowercase().contains(&name.to_ascii_lowercase()),
            "GPU section missing {name}"
        );
    }
    assert!(
        gpu.contains("gpuCanvas") || gpu.contains("enableGpuCanvas") || gpu.contains("GPU Canvas"),
        "GPU host flag for Canvas enablement is missing"
    );
    assert!(
        gpu.to_ascii_lowercase().contains("canvas2d")
            || gpu.to_ascii_lowercase().contains("canvas 2d"),
        "GPU section must say Canvas2D-only playback is not complete"
    );
    let rows = schema_type_rows(&doc);
    assert_eq!(rows.get("BitmapCache"), Some(&136));
    assert_eq!(rows.get("LayerMask"), Some(&154));
    assert_eq!(rows.get("Feather"), Some(&533));
    assert_eq!(rows.get("ShaderAsset"), Some(&970));
}

#[test]
fn phase5_test_command_json_is_specified() {
    let doc = contract();
    let test_cmd = section(&doc, "## `test`");
    assert!(test_cmd.contains("shoal test <project-or-riv>"));
    assert!(test_cmd.contains("`command` is `test`"));
    assert!(
        test_cmd.contains("exit code 3") || test_cmd.contains("exit 3"),
        "`test` contract must name exit code 3 on test failure"
    );
    assert!(
        test_cmd.to_ascii_lowercase().contains("diagnostic"),
        "missing script support exits with a diagnostic"
    );
    let sample = json_block_after(&doc, "## `test`");
    for field in ["ok", "command", "diagnostics", "result"] {
        assert!(sample.get(field).is_some(), "test JSON missing {field}");
    }
    assert_eq!(sample["command"], "test");
    assert!(sample["diagnostics"].is_array());
    let result = &sample["result"];
    for field in ["passed", "failed", "tests"] {
        assert!(result.get(field).is_some(), "test result missing {field}");
    }
    let tests = result["tests"].as_array().expect("test result tests array");
    assert!(!tests.is_empty(), "test JSON sample needs at least one test row");
    for item in tests {
        assert!(item["name"].as_str().is_some(), "test row missing name");
        assert!(item["ok"].is_boolean(), "test row missing ok");
    }
}

#[test]
fn phase5_contract_does_not_claim_features_or_forged_signatures() {
    let doc = contract();
    let lower = doc.to_ascii_lowercase();
    assert!(
        lower.contains("does not forge") || lower.contains("do not forge"),
        "contract must forbid forged signatures"
    );
    assert!(
        !lower.contains("we signed") && !lower.contains("forged signature is written"),
        "contract must not claim a forged signature"
    );
    assert!(
        lower.contains("does not claim") && lower.contains("official"),
        "contract must not claim official runtimes play newly authored unsigned Luau or shaders"
    );
    assert!(
        doc.contains("This issue freezes the contract")
            || doc.contains("freezes the contract"),
        "contract should say this issue freezes the interface"
    );
    assert!(
        doc.contains("enable_unsigned_local"),
        "contract must name the existing script host flag enable_unsigned_local"
    );
}

#[test]
fn earlier_phase_fixtures_still_parse() {
    let corpus = repo_root().join("testdata/corpus");
    let mut checked = 0usize;
    let mut failed = Vec::new();
    for path in walk(&corpus) {
        if path.extension().and_then(|s| s.to_str()) != Some("riv") {
            continue;
        }
        let bytes = fs::read(&path).unwrap();
        match read_riv(&bytes) {
            Ok(file) => {
                assert_eq!(file.header.major, 7, "{}", path.display());
                checked += 1;
            }
            Err(err) => failed.push(format!("{}: {err}", path.display())),
        }
    }
    assert!(checked > 20, "expected a public corpus, got {checked}");
    assert!(failed.is_empty(), "{}", failed.join("\n"));

    for root in ["examples", "fixtures"] {
        let dir = repo_root().join(root);
        for path in walk(&dir) {
            if path.file_name().and_then(|s| s.to_str()) != Some("shoal.toml") {
                continue;
            }
            let project = path.parent().unwrap();
            let verify = Command::new(bin())
                .args(["verify", project.to_str().unwrap(), "--format=json"])
                .output()
                .unwrap();
            let json: serde_json::Value =
                serde_json::from_slice(&verify.stdout).unwrap_or_else(|_| {
                    panic!(
                        "verify {} stdout: {}",
                        project.display(),
                        String::from_utf8_lossy(&verify.stdout)
                    )
                });
            assert_eq!(
                json["ok"],
                true,
                "{}: {}",
                project.display(),
                String::from_utf8_lossy(&verify.stdout)
            );
        }
    }

    let dir = temp_dir("starter");
    let project = dir.join("proj");
    assert!(Command::new(bin())
        .args(["create", project.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    let verify = Command::new(bin())
        .args(["verify", project.to_str().unwrap(), "--format=json"])
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&verify.stdout).unwrap();
    assert_eq!(json["ok"], true);
    assert_eq!(json["command"], "verify");

    let schema = Command::new(bin())
        .args(["schema", "StateMachine", "--format=json"])
        .output()
        .unwrap();
    assert!(schema.status.success());
    let schema_json: serde_json::Value = serde_json::from_slice(&schema.stdout).unwrap();
    assert_eq!(schema_json["ok"], true);
    assert_eq!(schema_json["result"]["types"][0]["name"], "StateMachine");

    let help = Command::new(bin()).arg("--help").output().unwrap();
    assert!(help.status.success());
    let text = String::from_utf8(help.stdout).unwrap();
    for earlier in [
        "create",
        "verify",
        "inspect",
        "schema",
        "export",
        "screenshot",
        "import",
        "sheet",
        "drive",
        "data-dump",
        "semantics",
        "render-audio",
        "preview",
    ] {
        assert!(
            text.lines()
                .any(|line| line.trim_start().starts_with(earlier) || line.contains(earlier)),
            "earlier command {earlier} should stay in help:\n{text}"
        );
    }
}
