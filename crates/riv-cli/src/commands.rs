use riv_format::{read_riv, splash_findings, write_riv};
use riv_player::{write_png, Player};
use riv_project::{
    compile_project, import_riv, lookup_schema, Diagnostic, SchemaQuery, Severity,
};
use serde::Serialize;
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

const STARTER_RML: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400" originX="0" originY="0">
    <Shape name="Box" x="200" y="200">
      <Rectangle name="Path" width="160" height="160" originX="0.5" originY="0.5"/>
      <Fill name="Fill">
        <SolidColor name="Color" colorValue="FF3366FF"/>
      </Fill>
    </Shape>
  </Artboard>
</Rive>
"#;

const MANIFEST: &str = "default_artboard = \"Main\"\nassets = []\n\n[scripts]\nenable_unsigned_local = false\n";

pub fn create(path: &Path, json_out: bool) -> u8 {
    if let Err(err) = fs::create_dir_all(path.join("scene")).and_then(|_| fs::create_dir_all(path.join("assets")))
    {
        return emit(json_out, false, "create", vec![], json!({}), &err.to_string(), 1);
    }
    let writes = [
        (path.join("rive-stack.toml"), MANIFEST),
        (path.join("scene/main.rml"), STARTER_RML),
        (path.join("AGENTS.md"), riv_project::agents_md()),
    ];
    for (file, body) in writes {
        if let Err(err) = fs::write(&file, body) {
            return emit(json_out, false, "create", vec![], json!({}), &err.to_string(), 1);
        }
    }
    emit(
        json_out,
        true,
        "create",
        vec![],
        json!({"path": path.display().to_string()}),
        &format!("created {}", path.display()),
        0,
    )
}

pub fn verify(path: &Path, json_out: bool) -> u8 {
    let compiled = compile_project(path);
    let ok = compiled.diagnostics.iter().all(|d| d.severity != Severity::Error);
    emit(
        json_out,
        ok,
        "verify",
        compiled.diagnostics,
        json!({}),
        if ok { "ok" } else { "verify failed" },
        if ok { 0 } else { 1 },
    )
}

pub fn inspect(path: &Path, json_out: bool) -> u8 {
    if path.extension().and_then(|s| s.to_str()) == Some("riv") {
        return inspect_riv(path, json_out);
    }
    let compiled = compile_project(path);
    let objects: Vec<_> = compiled
        .file
        .objects
        .iter()
        .map(|o| {
            json!({
                "type_key": o.type_key,
                "name": o.name(),
            })
        })
        .collect();
    let problems: Vec<_> = compiled
        .diagnostics
        .iter()
        .filter(|d| d.severity != Severity::Info)
        .cloned()
        .collect();
    let ok = compiled.diagnostics.iter().all(|d| d.severity != Severity::Error);
    emit(
        json_out,
        ok,
        "inspect",
        compiled.diagnostics,
        json!({
            "default_artboard": compiled.default_artboard,
            "objects": objects,
            "problems": problems,
        }),
        if ok { "inspected" } else { "inspect failed" },
        if ok { 0 } else { 1 },
    )
}

fn inspect_riv(path: &Path, json_out: bool) -> u8 {
    match fs::read(path).ok().and_then(|b| read_riv(&b).ok()) {
        Some(file) => {
            let objects: Vec<_> = file
                .objects
                .iter()
                .map(|o| json!({"type_key": o.type_key, "name": o.name()}))
                .collect();
            emit(
                json_out,
                true,
                "inspect",
                vec![],
                json!({"objects": objects, "problems": []}),
                "inspected",
                0,
            )
        }
        None => emit(
            json_out,
            false,
            "inspect",
            vec![Diagnostic::error(
                "inspect.read",
                path.display().to_string(),
                1,
                1,
                "could not read .riv",
            )],
            json!({}),
            "inspect failed",
            1,
        ),
    }
}

pub fn schema(
    name: Option<String>,
    search: Option<String>,
    animatable: bool,
    bindable: bool,
    json_out: bool,
) -> u8 {
    let result = lookup_schema(&SchemaQuery {
        name,
        search,
        animatable,
        bindable,
    });
    emit(
        json_out,
        true,
        "schema",
        vec![],
        serde_json::to_value(result).unwrap_or(json!({})),
        "schema",
        0,
    )
}

pub fn export(path: &Path, output: &Path, json_out: bool) -> u8 {
    let compiled = compile_project(path);
    if compiled.diagnostics.iter().any(|d| d.severity == Severity::Error) {
        return emit(
            json_out,
            false,
            "export",
            compiled.diagnostics,
            json!({}),
            "export failed",
            1,
        );
    }
    // Imported files keep their original objects, including a ManifestAsset or
    // an ordinary artboard name. Splash findings on those files are warnings.
    // Authored projects must not write splash this stack would be inserting.
    if !compiled.imported {
        let findings = splash_findings(&compiled.file);
        if !findings.is_empty() {
            let mut diagnostics = compiled.diagnostics;
            for finding in findings {
                diagnostics.push(Diagnostic::error(
                    "splash.refused",
                    path.display().to_string(),
                    1,
                    1,
                    finding.reason,
                ));
            }
            return emit(
                json_out,
                false,
                "export",
                diagnostics,
                json!({}),
                "refusing to export a file with splash findings",
                1,
            );
        }
    }
    let bytes = write_riv(&compiled.file);
    if let Err(err) = fs::write(output, &bytes) {
        return emit(json_out, false, "export", vec![], json!({}), &err.to_string(), 1);
    }
    emit(
        json_out,
        true,
        "export",
        compiled.diagnostics,
        json!({"path": output.display().to_string(), "bytes": bytes.len()}),
        &format!("wrote {}", output.display()),
        0,
    )
}

pub fn screenshot(
    path: &Path,
    output: &Path,
    time: f32,
    width: Option<u32>,
    height: Option<u32>,
    seed: u32,
    json_out: bool,
) -> u8 {
    if let (Some(width), Some(height)) = (width, height) {
        if let Err(err) = riv_player::validate_screenshot_size(width, height) {
            return emit(json_out, false, "screenshot", vec![], json!({}), &err, 1);
        }
    }
    let bytes = match load_riv_bytes(path) {
        Ok(bytes) => bytes,
        Err(message) => {
            return emit(json_out, false, "screenshot", vec![], json!({}), &message, 1);
        }
    };
    let mut player = match Player::load(&bytes) {
        Ok(player) => player,
        Err(err) => {
            return emit(
                json_out,
                false,
                "screenshot",
                vec![],
                json!({}),
                &err.message,
                1,
            );
        }
    };
    let (art_w, art_h) = player.artboard_size().unwrap_or((400.0, 400.0));
    let width = width.unwrap_or(art_w.max(1.0) as u32);
    let height = height.unwrap_or(art_h.max(1.0) as u32);
    if let Err(err) = riv_player::validate_screenshot_size(width, height) {
        return emit(json_out, false, "screenshot", vec![], json!({}), &err, 1);
    }
    match player.screenshot(time, width, height, seed) {
        Ok(frame) => {
            if let Err(err) = write_png(output, &frame) {
                return emit(json_out, false, "screenshot", vec![], json!({}), &err, 1);
            }
            let signatures = player.signature_diagnostics();
            emit(
                json_out,
                true,
                "screenshot",
                vec![],
                json!({
                    "path": output.display().to_string(),
                    "width": frame.width,
                    "height": frame.height,
                    "time": time,
                    "seed": seed,
                    "signatures": signatures.iter().map(|s| json!({"code": s.code, "message": s.message})).collect::<Vec<_>>(),
                }),
                &format!("wrote {}", output.display()),
                0,
            )
        }
        Err(err) => emit(json_out, false, "screenshot", vec![], json!({}), &err.message, 1),
    }
}

pub fn import(riv: &Path, project: &Path, json_out: bool) -> u8 {
    match import_riv(project, riv) {
        Ok(report) => {
            let ok = report.diagnostics.iter().all(|d| d.severity != Severity::Error);
            emit(
                json_out,
                ok,
                "import",
                report.diagnostics,
                json!({"project": project.display().to_string()}),
                "imported",
                if ok { 0 } else { 1 },
            )
        }
        Err(diagnostics) => emit(
            json_out,
            false,
            "import",
            diagnostics,
            json!({}),
            "import failed",
            1,
        ),
    }
}

fn load_riv_bytes(path: &Path) -> Result<Vec<u8>, String> {
    if path.extension().and_then(|s| s.to_str()) == Some("riv") {
        return fs::read(path).map_err(|e| e.to_string());
    }
    let compiled = compile_project(path);
    if compiled.diagnostics.iter().any(|d| d.severity == Severity::Error) {
        return Err("project failed verify".into());
    }
    Ok(write_riv(&compiled.file))
}

fn emit(
    json_out: bool,
    ok: bool,
    command: &str,
    diagnostics: Vec<Diagnostic>,
    result: serde_json::Value,
    text: &str,
    code: u8,
) -> u8 {
    if json_out {
        let diagnostics = json_diagnostics(ok, command, diagnostics, text);
        let payload = json!({
            "ok": ok,
            "command": command,
            "diagnostics": diagnostics,
            "result": result,
        });
        println!("{}", serde_json::to_string(&payload).unwrap());
    } else if ok {
        println!("{text}");
        for diagnostic in diagnostics {
            eprintln!(
                "{}:{}:{}: {}: {}",
                diagnostic.file, diagnostic.line, diagnostic.column, diagnostic.code, diagnostic.message
            );
        }
    } else {
        eprintln!("{text}");
        for diagnostic in diagnostics {
            eprintln!(
                "{}:{}:{}: {}: {}",
                diagnostic.file, diagnostic.line, diagnostic.column, diagnostic.code, diagnostic.message
            );
        }
    }
    let _ = PathBuf::new();
    code
}

fn json_diagnostics(
    ok: bool,
    command: &str,
    mut diagnostics: Vec<Diagnostic>,
    text: &str,
) -> Vec<Diagnostic> {
    if ok {
        return diagnostics;
    }
    let message = text.trim();
    if message.is_empty() {
        return diagnostics;
    }
    if diagnostics.iter().any(|diagnostic| diagnostic.message == message) {
        return diagnostics;
    }
    diagnostics.push(Diagnostic::error(
        format!("{command}.failed"),
        "",
        0,
        0,
        message,
    ));
    diagnostics
}

#[allow(dead_code)]
fn _keep_serialize() {
    let _ = serde_json::to_string(&SerializeHelper { ok: true });
}

#[derive(Serialize)]
struct SerializeHelper {
    ok: bool,
}
