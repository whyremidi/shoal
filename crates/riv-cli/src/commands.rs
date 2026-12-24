use riv_format::{read_riv, splash_findings, write_riv};
use riv_player::{signature_diagnostics, write_png, Player, SignatureDiagnostic};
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
        (path.join("shoal.toml"), MANIFEST),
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
    let mut compiled = compile_project(path);
    compiled
        .diagnostics
        .extend(signature_warnings(signature_diagnostics(&compiled.file), path));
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
    let mut compiled = compile_project(path);
    compiled
        .diagnostics
        .extend(signature_warnings(signature_diagnostics(&compiled.file), path));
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
            let problems = signature_warnings(signature_diagnostics(&file), path);
            emit(
                json_out,
                true,
                "inspect",
                problems.clone(),
                json!({"objects": objects, "problems": problems}),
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
    fit: Option<&str>,
    animation: Option<&str>,
    json_out: bool,
) -> u8 {
    let fit_code = match fit {
        None => 1,
        Some(name) => match riv_player::fit_code(name) {
            Some(code) => code,
            None => {
                return emit(
                    json_out,
                    false,
                    "screenshot",
                    vec![],
                    json!({}),
                    &format!("unknown fit {name}"),
                    2,
                );
            }
        },
    };
    if let (Some(width), Some(height)) = (width, height) {
        if let Err(err) = riv_player::validate_screenshot_size(width, height) {
            return emit(json_out, false, "screenshot", vec![], json!({}), &err, 1);
        }
    }
    let mut player = match load_player(path) {
        Ok(player) => player,
        Err(message) => {
            return emit(json_out, false, "screenshot", vec![], json!({}), &message, 1);
        }
    };
    let (art_w, art_h) = player.artboard_size().unwrap_or((400.0, 400.0));
    let width = width.unwrap_or(art_w.max(1.0) as u32);
    let height = height.unwrap_or(art_h.max(1.0) as u32);
    if let Err(err) = riv_player::validate_screenshot_size(width, height) {
        return emit(json_out, false, "screenshot", vec![], json!({}), &err, 1);
    }
    let frame = if let Some(name) = animation {
        player.screenshot_animation(Some(name), time, width, height, seed)
    } else {
        player.screenshot_with_fit(time, width, height, seed, fit_code)
    };
    match frame {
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

pub fn sheet(
    path: &Path,
    output: &Path,
    animation: Option<&str>,
    frames: u32,
    columns: u32,
    seed: u32,
    json_out: bool,
) -> u8 {
    let mut player = match load_player(path) {
        Ok(player) => player,
        Err(message) => return emit(json_out, false, "sheet", vec![], json!({}), &message, 1),
    };
    let (art_w, art_h) = player.artboard_size().unwrap_or((400.0, 400.0));
    let width = art_w.max(1.0) as u32;
    let height = art_h.max(1.0) as u32;
    let frames = frames.max(1);
    let columns = columns.max(1);
    let rows = frames.div_ceil(columns);
    let mut sheet = vec![0u8; (width * columns * height * rows * 4) as usize];
    let mut times = Vec::new();
    let machine_sheet = animation.is_none() && player.has_state_machine();
    let mut previous = 0.0f32;
    for index in 0..frames {
        let time = if frames == 1 { 0.0 } else { index as f32 / (frames - 1) as f32 };
        times.push(time);
        let frame = if machine_sheet {
            let delta = (time - previous).max(0.0);
            previous = time;
            if player.advance_scene(delta).is_err() {
                player.screenshot(time, width, height, seed)
            } else {
                player.draw_held(width, height, seed)
            }
        } else {
            let applied = player.apply_animation(animation, time).is_ok();
            if applied {
                player.draw_held(width, height, seed)
            } else {
                player.screenshot(time, width, height, seed)
            }
        };
        let frame = match frame {
            Ok(frame) => frame,
            Err(err) => return emit(json_out, false, "sheet", vec![], json!({}), &err.message, 1),
        };
        let col = index % columns;
        let row = index / columns;
        for y in 0..height {
            let src = (y * width * 4) as usize;
            let dst = (((row * height + y) * width * columns + col * width) * 4) as usize;
            sheet[dst..dst + (width * 4) as usize].copy_from_slice(&frame.rgba[src..src + (width * 4) as usize]);
        }
    }
    let sheet_w = width * columns;
    let sheet_h = height * rows;
    if let Err(err) = write_rgba_png(output, sheet_w, sheet_h, &sheet) {
        return emit(json_out, false, "sheet", vec![], json!({}), &err, 1);
    }
    emit(
        json_out,
        true,
        "sheet",
        signature_warnings(player.signature_diagnostics(), path),
        json!({"path": output.display().to_string(), "width": sheet_w, "height": sheet_h, "frames": frames, "times": times, "animation": animation}),
        &format!("wrote {}", output.display()),
        0,
    )
}

pub fn drive(
    path: &Path,
    script: &Path,
    output: &Path,
    animation: Option<&str>,
    seed: u32,
    json_out: bool,
) -> u8 {
    let text = match fs::read_to_string(script) {
        Ok(text) => text,
        Err(err) => return emit(json_out, false, "drive", vec![], json!({}), &err.to_string(), 1),
    };
    let mut player = match load_player(path) {
        Ok(player) => player,
        Err(message) => return emit(json_out, false, "drive", vec![], json!({}), &message, 1),
    };
    let mut time = 0.0f32;
    let mut hit = false;
    let mut hit_name = String::new();
    let machine = animation.is_none() && player.has_state_machine();
    if animation.is_some() {
        let _ = player.apply_animation(animation, 0.0);
    } else if machine {
        let _ = player.advance_scene(0.0);
    }
    for (line_no, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let result = match parts.as_slice() {
            ["time", seconds] => {
                let next = seconds.parse().unwrap_or(0.0);
                let outcome = if animation.is_some() || (!machine && player.has_animation()) {
                    player.apply_animation(animation, next)
                } else if machine {
                    player.advance_scene((next - time).max(0.0))
                } else if player.apply_animation(animation, next).is_err() {
                    player.advance_scene(next)
                } else {
                    Ok(())
                };
                time = next;
                outcome
            }
            ["pointer", kind, x, y] => {
                let action = match *kind {
                    "down" => 1,
                    "up" => 2,
                    _ => 0,
                };
                match player.pointer(action, x.parse().unwrap_or(0.0), y.parse().unwrap_or(0.0)) {
                    Ok(found) => {
                        if found {
                            hit = true;
                            hit_name = player.hit_name();
                        }
                        Ok(())
                    }
                    Err(err) => Err(err),
                }
            }
            ["key", phase, name, rest @ ..] => {
                let pressed = *phase != "up";
                let mut modifiers = 0;
                for flag in rest {
                    modifiers |= match *flag {
                        "shift" => 1,
                        "ctrl" => 2,
                        "alt" => 4,
                        "meta" => 8,
                        _ => 0,
                    };
                }
                player.key(key_code(name), modifiers, pressed)
            }
            ["gamepad", "connect", device] => player.gamepad_connect(device.parse().unwrap_or(0)),
            ["gamepad", "disconnect", device] => player.gamepad_disconnect(device.parse().unwrap_or(0)),
            ["gamepad", "button", device, index, phase] => player.gamepad_change(
                device.parse().unwrap_or(0),
                0,
                index.parse().unwrap_or(0),
                if *phase == "up" { 0.0 } else { 1.0 },
            ),
            ["gamepad", "axis", device, index, value] => player.gamepad_change(
                device.parse().unwrap_or(0),
                1,
                index.parse().unwrap_or(0),
                value.parse().unwrap_or(0.0),
            ),
            ["touch", kind, id, x, y] => {
                let action = match *kind {
                    "down" => 1,
                    "up" => 2,
                    "cancel" => 3,
                    _ => 0,
                };
                match player.touch(
                    action,
                    id.parse().unwrap_or(0),
                    x.parse().unwrap_or(0.0),
                    y.parse().unwrap_or(0.0),
                ) {
                    Ok(found) => {
                        if found {
                            hit = true;
                            hit_name = player.hit_name();
                        }
                        Ok(())
                    }
                    Err(err) => Err(err),
                }
            }
            ["semantic", "tap", id] => player.semantic_action(0, id.parse().unwrap_or(0)),
            ["semantic", "increase", id] => player.semantic_action(1, id.parse().unwrap_or(0)),
            ["semantic", "decrease", id] => player.semantic_action(2, id.parse().unwrap_or(0)),
            ["semantic", "focus", id] => player.semantic_focus(id.parse().unwrap_or(0)),
            ["semantic", "clear"] => player.semantic_clear(),
            ["data", "set", path, rest @ ..] if !rest.is_empty() => {
                player.data_set(path, &rest.join(" "))
            }
            ["data", "fire", path] => player.data_fire(path),
            _ => {
                return emit(
                    json_out,
                    false,
                    "drive",
                    vec![],
                    json!({}),
                    &format!(
                        "drive script line {} is not time, pointer, key, gamepad, touch, semantic, or data",
                        line_no + 1
                    ),
                    2,
                );
            }
        };
        if let Err(err) = result {
            return emit(json_out, false, "drive", vec![], json!({}), &err.message, 1);
        }
    }
    let (art_w, art_h) = player.artboard_size().unwrap_or((400.0, 400.0));
    match player.draw_held(art_w.max(1.0) as u32, art_h.max(1.0) as u32, seed) {
        Ok(frame) => {
            if let Err(err) = write_png(output, &frame) {
                return emit(json_out, false, "drive", vec![], json!({}), &err, 1);
            }
            emit(
                json_out,
                true,
                "drive",
                signature_warnings(player.signature_diagnostics(), path),
                json!({"path": output.display().to_string(), "width": frame.width, "height": frame.height, "hit": hit, "hitName": hit_name, "time": time}),
                &format!("wrote {}", output.display()),
                0,
            )
        }
        Err(err) => emit(json_out, false, "drive", vec![], json!({}), &err.message, 1),
    }
}

pub fn data_dump(
    path: &Path,
    artboard: Option<&str>,
    instance: Option<&str>,
    time: f32,
    json_out: bool,
) -> u8 {
    let mut player = match load_player_artboard(path, artboard) {
        Ok(player) => player,
        Err(message) => return emit(json_out, false, "data-dump", vec![], json!({}), &message, 1),
    };
    if let Err(err) = player.bind_instance(instance) {
        return emit(json_out, false, "data-dump", vec![], json!({}), &err.message, 1);
    }
    match player.data_dump(time) {
        Ok(payload) => {
            let result = serde_json::from_str(&payload).unwrap_or(json!({}));
            let warnings = signature_warnings(player.signature_diagnostics(), path);
            emit(json_out, true, "data-dump", warnings, result, "dumped", 0)
        }
        Err(err) => emit(json_out, false, "data-dump", vec![], json!({}), &err.message, 1),
    }
}

pub fn semantics(path: &Path, artboard: Option<&str>, time: f32, json_out: bool) -> u8 {
    let mut player = match load_player_artboard(path, artboard) {
        Ok(player) => player,
        Err(message) => return emit(json_out, false, "semantics", vec![], json!({}), &message, 1),
    };
    match player.semantics(time) {
        Ok(payload) => {
            let result = serde_json::from_str(&payload).unwrap_or(json!({}));
            let warnings = signature_warnings(player.signature_diagnostics(), path);
            emit(json_out, true, "semantics", warnings, result, "semantics", 0)
        }
        Err(err) => emit(json_out, false, "semantics", vec![], json!({}), &err.message, 1),
    }
}

pub fn render_audio(
    path: &Path,
    output: &Path,
    animation: Option<&str>,
    time: f32,
    duration: Option<f32>,
    sample_rate: u32,
    json_out: bool,
) -> u8 {
    let mut player = match load_player(path) {
        Ok(player) => player,
        Err(message) => {
            return emit(json_out, false, "render-audio", vec![], json!({}), &message, 1);
        }
    };
    let duration = duration.or_else(|| default_audio_duration(path, animation));
    match player.render_audio(animation, time, duration, sample_rate) {
        Ok(capture) => {
            if let Err(err) = write_wav(output, &capture) {
                return emit(json_out, false, "render-audio", vec![], json!({}), &err, 1);
            }
            let peak = capture
                .samples
                .iter()
                .map(|sample| sample.abs())
                .fold(0.0f32, f32::max)
                .clamp(0.0, 1.0);
            emit(
                json_out,
                true,
                "render-audio",
                signature_warnings(player.signature_diagnostics(), path),
                json!({
                    "path": output.display().to_string(),
                    "sampleRate": capture.sample_rate,
                    "channels": capture.channels,
                    "frames": capture.frames,
                    "duration": capture.duration,
                    "peak": peak,
                }),
                &format!("wrote {}", output.display()),
                0,
            )
        }
        Err(err) => emit(
            json_out,
            false,
            "render-audio",
            vec![],
            json!({}),
            &err.message,
            1,
        ),
    }
}

fn default_audio_duration(path: &Path, animation: Option<&str>) -> Option<f32> {
    let bytes = load_riv_bytes(path).ok()?;
    let file = read_riv(&bytes).ok()?;
    if animation.is_none() && file.objects.iter().any(|object| object.type_key == 53) {
        return Some(1.0);
    }
    let animations: Vec<_> = file
        .objects
        .iter()
        .filter(|object| object.type_key == 31)
        .collect();
    let chosen = if let Some(name) = animation {
        animations.iter().copied().find(|object| {
            object
                .property(55)
                .and_then(|property| property.value.as_str())
                == Some(name)
        })
    } else {
        animations.first().copied()
    }?;
    let fps = chosen
        .property(56)
        .and_then(|property| property.value.as_uint())
        .unwrap_or(60)
        .max(1) as f32;
    let frames = chosen
        .property(57)
        .and_then(|property| property.value.as_uint())
        .unwrap_or(0) as f32;
    Some(frames / fps)
}

fn write_wav(path: &Path, capture: &riv_player::AudioCapture) -> Result<(), String> {
    let channels = capture.channels.max(1) as u16;
    let bits = 16u16;
    let frames = capture.frames;
    let data_bytes = frames * u32::from(channels) * u32::from(bits / 8);
    let mut bytes = Vec::with_capacity(44 + data_bytes as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&channels.to_le_bytes());
    bytes.extend_from_slice(&capture.sample_rate.to_le_bytes());
    let byte_rate = capture.sample_rate * u32::from(channels) * u32::from(bits / 8);
    bytes.extend_from_slice(&byte_rate.to_le_bytes());
    let block_align = channels * (bits / 8);
    bytes.extend_from_slice(&block_align.to_le_bytes());
    bytes.extend_from_slice(&bits.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());
    for sample in &capture.samples {
        let pcm = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        bytes.extend_from_slice(&pcm.to_le_bytes());
    }
    fs::write(path, bytes).map_err(|err| err.to_string())
}

pub fn preview(path: &Path, port: u16, set: &[String], save: bool, json_out: bool) -> u8 {
    if set.len() == 3 {
        if let Err(err) = riv_editor::set_property(path, &set[0], &set[1], &set[2]) {
            return emit(json_out, false, "preview", vec![], json!({}), &err, 1);
        }
        if save {
            return emit(
                json_out,
                true,
                "preview",
                vec![],
                json!({"object": set[0], "attribute": set[1], "value": set[2]}),
                "saved",
                0,
            );
        }
    } else if !set.is_empty() {
        return emit(json_out, false, "preview", vec![], json!({}), "preview --set needs object attribute value", 2);
    }
    if save && set.is_empty() {
        return emit(json_out, false, "preview", vec![], json!({}), "preview --save needs --set", 2);
    }
    for warning in signature_warnings(signature_diagnostics(&compile_project(path).file), path) {
        eprintln!("{}: {}", warning.code, warning.message);
    }
    match riv_editor::serve(path, port) {
        Ok(()) => 0,
        Err(err) => emit(json_out, false, "preview", vec![], json!({}), &err, 1),
    }
}

fn write_rgba_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let file = fs::File::create(path).map_err(|err| err.to_string())?;
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|err| err.to_string())?;
    writer.write_image_data(rgba).map_err(|err| err.to_string())
}

fn key_code(name: &str) -> i32 {
    match name {
        "space" => 32,
        "enter" => 257,
        "tab" => 258,
        "escape" => 256,
        "left" => 263,
        "right" => 262,
        "up" => 265,
        "down" => 264,
        other if other.len() == 1 => other.chars().next().unwrap().to_ascii_uppercase() as i32,
        other => other.parse().unwrap_or(32),
    }
}

/// Warnings only: unsigned content still runs and exports here.
fn signature_warnings(found: Vec<SignatureDiagnostic>, input: &Path) -> Vec<Diagnostic> {
    let preserved = input.join("preserved/source.riv");
    let source = if preserved.exists() { preserved } else { input.to_path_buf() };
    found
        .into_iter()
        .filter(|found| found.code.starts_with("signature."))
        .map(|found| Diagnostic::warning(found.code, source.display().to_string(), 1, 1, found.message))
        .collect()
}

fn load_player(path: &Path) -> Result<Player, String> {
    load_player_artboard(path, None)
}

fn load_player_artboard(path: &Path, artboard: Option<&str>) -> Result<Player, String> {
    let bytes = load_riv_bytes(path)?;
    let (dir, default_artboard) = playback_context(path);
    let chosen = artboard.or(default_artboard.as_deref());
    Player::load_with_assets(&bytes, dir.as_deref(), chosen).map_err(|err| err.message)
}

fn playback_context(path: &Path) -> (Option<PathBuf>, Option<String>) {
    if path.extension().and_then(|s| s.to_str()) == Some("riv") {
        return (path.parent().map(|dir| dir.to_path_buf()), None);
    }
    let artboard = riv_project::load_manifest(path)
        .ok()
        .map(|manifest| manifest.default_artboard);
    (Some(path.to_path_buf()), artboard)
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
