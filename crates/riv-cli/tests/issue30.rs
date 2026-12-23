//! Issue 30 acceptance checks: `data-dump`, `semantics`, `render-audio`, and
//! `drive` for touch, semantic action, and data set.
//!
//! These tests encode the frozen Phase 4 CLI contract. They do not implement
//! those commands. WAV capture must succeed with no audio device.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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
        "shoal-issue30-{label}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(args: &[&str]) -> Output {
    Command::new(bin()).args(args).output().unwrap()
}

fn run_env(args: &[&str], extra: &[(&str, &str)]) -> Output {
    let mut command = Command::new(bin());
    command.args(args);
    for (key, value) in extra {
        command.env(key, value);
    }
    command.env_remove("PULSE_SERVER");
    command.env_remove("PIPEWIRE_REMOTE");
    command.output().unwrap()
}

fn stdout_text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn json_object(output: &Output, command: &str) -> serde_json::Value {
    let stdout = stdout_text(output);
    serde_json::from_str(&stdout).unwrap_or_else(|err| {
        panic!(
            "{command} must write one JSON object: {err}; stdout={stdout}; stderr={}",
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn json_ok(output: &Output, command: &str) -> serde_json::Value {
    let json = json_object(output, command);
    assert_eq!(
        json["ok"],
        true,
        "{command} failed: stdout={} stderr={}",
        stdout_text(output),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(json["command"], command);
    assert!(
        json["diagnostics"].is_array(),
        "{command} diagnostics must be an array: {json}"
    );
    json
}

fn command_is_recognized(output: &Output, command: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = stdout_text(output);
    assert!(
        !stderr.contains("unrecognized subcommand") && !stdout.contains("unrecognized subcommand"),
        "{command} must be a CLI command: stdout={stdout} stderr={stderr}"
    );
}

fn drive_line_is_accepted(output: &Output, kind: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = stdout_text(output);
    let blob = format!("{stdout}\n{stderr}");
    assert_ne!(
        output.status.code(),
        Some(2),
        "{kind} drive lines must be valid Phase 4 input: stdout={stdout} stderr={stderr}"
    );
    assert!(
        !blob.contains("not time, pointer, key, or gamepad"),
        "{kind} drive lines must be accepted, not rejected as unknown: {blob}"
    );
}

fn value_by_path<'a>(dump: &'a serde_json::Value, path: &str) -> &'a serde_json::Value {
    dump["result"]["values"]
        .as_array()
        .unwrap_or_else(|| panic!("data-dump values missing: {dump}"))
        .iter()
        .find(|item| item["path"].as_str() == Some(path))
        .unwrap_or_else(|| panic!("data-dump missing path {path}: {dump}"))
}

fn node_by_label<'a>(tree: &'a serde_json::Value, label: &str) -> &'a serde_json::Value {
    tree["result"]["nodes"]
        .as_array()
        .unwrap_or_else(|| panic!("semantics nodes missing: {tree}"))
        .iter()
        .find(|node| node["label"].as_str() == Some(label))
        .unwrap_or_else(|| panic!("semantics tree missing label {label}: {tree}"))
}

fn wav_info(path: &Path) -> (u32, u16, u16, u32, f32) {
    let bytes = fs::read(path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()));
    assert!(
        bytes.len() >= 44 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WAVE",
        "render-audio must write a WAV, got {} bytes",
        bytes.len()
    );
    let mut offset = 12usize;
    let mut sample_rate = 0u32;
    let mut channels = 0u16;
    let mut bits = 0u16;
    let mut data = &[][..];
    while offset + 8 <= bytes.len() {
        let id = &bytes[offset..offset + 4];
        let size = u32::from_le_bytes(bytes[offset + 4..offset + 8].try_into().unwrap()) as usize;
        let start = offset + 8;
        let end = (start + size).min(bytes.len());
        if id == b"fmt " && size >= 16 {
            channels = u16::from_le_bytes(bytes[start + 2..start + 4].try_into().unwrap());
            sample_rate = u32::from_le_bytes(bytes[start + 4..start + 8].try_into().unwrap());
            bits = u16::from_le_bytes(bytes[start + 14..start + 16].try_into().unwrap());
        } else if id == b"data" {
            data = &bytes[start..end];
        }
        offset = start + size + (size % 2);
    }
    assert_eq!(bits, 16, "render-audio WAV is PCM 16-bit");
    assert!(
        channels == 1 || channels == 2,
        "channels is 1 or 2, got {channels}"
    );
    let mut peak = 0.0f32;
    for chunk in data.chunks_exact(2) {
        let sample = i16::from_le_bytes(chunk.try_into().unwrap()) as f32 / 32768.0;
        peak = peak.max(sample.abs());
    }
    let frames = if channels == 0 {
        0
    } else {
        (data.len() / 2 / channels as usize) as u32
    };
    (sample_rate, channels, bits, frames, peak)
}

fn drive(path: &Path, script: &Path, output: &Path) -> (Output, serde_json::Value) {
    let result = run(&[
        "drive",
        path.to_str().unwrap(),
        "--script",
        script.to_str().unwrap(),
        "--output",
        output.to_str().unwrap(),
        "--format=json",
    ]);
    let json = json_object(&result, "drive");
    (result, json)
}

#[test]
fn help_lists_data_dump_semantics_and_render_audio() {
    let help = run(&["--help"]);
    assert!(help.status.success());
    let text = String::from_utf8(help.stdout).unwrap();
    for command in ["data-dump", "semantics", "render-audio"] {
        assert!(
            text.lines()
                .any(|line| line.trim_start().starts_with(command)),
            "help must list {command}:\n{text}"
        );
    }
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
        "preview",
    ] {
        assert!(text.contains(earlier), "earlier command {earlier} missing from help");
    }
}

#[test]
fn data_dump_prints_bound_values_as_json() {
    let project = fixture("cli-data-dump");
    let verify = run(&["verify", project.to_str().unwrap(), "--format=json"]);
    json_ok(&verify, "verify");

    let dump = run(&[
        "data-dump",
        project.to_str().unwrap(),
        "--artboard",
        "Main",
        "--instance",
        "Car1",
        "--time",
        "0",
        "--format=json",
    ]);
    command_is_recognized(&dump, "data-dump");
    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping data-dump values: MIT runtime is not linked");
        return;
    }
    assert!(
        dump.status.success(),
        "data-dump should print bound values: stdout={} stderr={}",
        stdout_text(&dump),
        String::from_utf8_lossy(&dump.stderr)
    );
    let json = json_ok(&dump, "data-dump");
    let result = &json["result"];
    assert_eq!(result["artboard"], "Main");
    assert_eq!(result["viewModel"], "Car");
    assert_eq!(result["instance"], "Car1");
    assert_eq!(result["time"].as_f64(), Some(0.0));
    let speed = value_by_path(&json, "speed");
    assert_eq!(speed["type"], "number");
    assert_eq!(speed["value"].as_f64(), Some(12.0));
    let name = value_by_path(&json, "name");
    assert_eq!(name["type"], "string");
    assert_eq!(name["value"], "Shoal");
    let on = value_by_path(&json, "on");
    assert_eq!(on["type"], "boolean");
    assert_eq!(on["value"], false);
    let paint = value_by_path(&json, "paint");
    assert_eq!(paint["type"], "color");
    assert_eq!(paint["value"], "FF3366FF");
    let mode = value_by_path(&json, "mode");
    assert_eq!(mode["type"], "enum");
    assert_eq!(mode["value"], "idle");
    let go = value_by_path(&json, "go");
    assert_eq!(go["type"], "trigger");
    assert_eq!(go["value"], false);
    let team = value_by_path(&json, "team/name");
    assert_eq!(team["type"], "string");
    assert_eq!(team["value"], "A");

    let dir = temp_dir("dump-riv");
    let riv = dir.join("car.riv");
    let export = run(&[
        "export",
        project.to_str().unwrap(),
        "--output",
        riv.to_str().unwrap(),
        "--format=json",
    ]);
    json_ok(&export, "export");
    let from_riv = run(&[
        "data-dump",
        riv.to_str().unwrap(),
        "--artboard",
        "Main",
        "--instance",
        "Car1",
        "--format=json",
    ]);
    command_is_recognized(&from_riv, "data-dump");
    let riv_json = json_ok(&from_riv, "data-dump");
    assert_eq!(value_by_path(&riv_json, "name")["value"], "Shoal");

    let missing = run(&[
        "data-dump",
        project.to_str().unwrap(),
        "--artboard",
        "Missing",
        "--format=json",
    ]);
    command_is_recognized(&missing, "data-dump");
    assert_eq!(
        missing.status.code(),
        Some(1),
        "missing artboard must exit 1: stdout={} stderr={}",
        stdout_text(&missing),
        String::from_utf8_lossy(&missing.stderr)
    );

    let empty = fixture("cli-data-dump-empty");
    let empty_dump = run(&["data-dump", empty.to_str().unwrap(), "--format=json"]);
    command_is_recognized(&empty_dump, "data-dump");
    let empty_json = json_ok(&empty_dump, "data-dump");
    assert_eq!(
        empty_json["result"]["values"].as_array().map(Vec::len),
        Some(0),
        "a file with no view model dumps an empty values array: {empty_json}"
    );
}

#[test]
fn semantics_prints_tree_as_json() {
    let riv = fixture("cli-semantics").join("tabtest.riv");
    assert!(riv.is_file(), "missing {}", riv.display());
    let tree = run(&[
        "semantics",
        riv.to_str().unwrap(),
        "--artboard",
        "Artboard",
        "--time",
        "0",
        "--format=json",
    ]);
    command_is_recognized(&tree, "semantics");
    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping semantics tree: MIT runtime is not linked");
        return;
    }
    assert!(
        tree.status.success(),
        "semantics should read the fixture tree: stdout={} stderr={}",
        stdout_text(&tree),
        String::from_utf8_lossy(&tree.stderr)
    );
    let json = json_ok(&tree, "semantics");
    assert_eq!(json["result"]["artboard"], "Artboard");
    assert_eq!(json["result"]["time"].as_f64(), Some(0.0));
    assert!(json["result"]["root"].as_u64().is_some(), "{json}");
    let nodes = json["result"]["nodes"]
        .as_array()
        .unwrap_or_else(|| panic!("semantics nodes missing: {json}"));
    assert!(
        !nodes.is_empty(),
        "tabtest.riv must expose semantic nodes: {json}"
    );
    for node in nodes {
        for field in [
            "id",
            "parentId",
            "role",
            "label",
            "value",
            "hint",
            "headingLevel",
            "traitFlags",
            "stateFlags",
            "minX",
            "minY",
            "maxX",
            "maxY",
            "children",
        ] {
            assert!(node.get(field).is_some(), "semantics node missing {field}: {node}");
        }
        assert!(
            node["children"].is_array(),
            "children must be an array: {node}"
        );
    }
    let child = node_by_label(&json, "Child");
    assert_eq!(child["role"], "tab");
    let parent = node_by_label(&json, "Parent");
    assert_eq!(parent["role"], "tab");
    let all = node_by_label(&json, "All");
    assert_eq!(all["role"], "tab");

    let collapse = fixture("cli-semantics").join("nested_collapse.riv");
    let collapse_tree = run(&[
        "semantics",
        collapse.to_str().unwrap(),
        "--format=json",
    ]);
    command_is_recognized(&collapse_tree, "semantics");
    let collapse_json = json_ok(&collapse_tree, "semantics");
    let toggle = node_by_label(&collapse_json, "Hide or show");
    assert_eq!(toggle["role"], "button");

    let project = fixture("cli-semantics");
    let project_tree = run(&[
        "semantics",
        project.to_str().unwrap(),
        "--format=json",
    ]);
    command_is_recognized(&project_tree, "semantics");
    let project_json = json_ok(&project_tree, "semantics");
    assert!(
        project_json["result"]["nodes"].is_array(),
        "semantics on a project must still write a nodes array: {project_json}"
    );
}

#[test]
fn render_audio_writes_wav_without_an_audio_device() {
    let project = fixture("cli-audio");
    let verify = run(&["verify", project.to_str().unwrap(), "--format=json"]);
    json_ok(&verify, "verify");

    if !riv_player::Player::runtime_linked() {
        let probe = run_env(
            &[
                "render-audio",
                project.to_str().unwrap(),
                "--output",
                temp_dir("audio-probe").join("probe.wav").to_str().unwrap(),
                "--format=json",
            ],
            &[("AUDIODEV", "/no/such/shoal-audio-device")],
        );
        command_is_recognized(&probe, "render-audio");
        eprintln!("skipping WAV capture: MIT runtime is not linked");
        return;
    }

    let dir = temp_dir("audio");
    let wav = dir.join("clip.wav");
    let render = run_env(
        &[
            "render-audio",
            project.to_str().unwrap(),
            "--output",
            wav.to_str().unwrap(),
            "--animation",
            "tone",
            "--duration",
            "0.5",
            "--sample-rate",
            "48000",
            "--format=json",
        ],
        &[("AUDIODEV", "/no/such/shoal-audio-device")],
    );
    command_is_recognized(&render, "render-audio");
    assert!(
        render.status.success(),
        "render-audio must capture with no audio device: stdout={} stderr={}",
        stdout_text(&render),
        String::from_utf8_lossy(&render.stderr)
    );
    let json = json_ok(&render, "render-audio");
    let result = &json["result"];
    assert_eq!(result["sampleRate"], 48000);
    assert!(
        result["channels"] == 1 || result["channels"] == 2,
        "channels {}",
        result["channels"]
    );
    assert!(result["frames"].as_u64().unwrap_or(0) > 0, "{result}");
    assert_eq!(result["duration"].as_f64(), Some(0.5));
    let reported_peak = result["peak"].as_f64().unwrap_or(0.0);
    assert!(
        reported_peak > 0.05,
        "captured clip must be audible, peak={reported_peak}"
    );
    assert!(wav.is_file(), "render-audio must write {}", wav.display());
    let (sample_rate, channels, _bits, frames, peak) = wav_info(&wav);
    assert_eq!(sample_rate, 48000);
    assert!(channels == 1 || channels == 2);
    assert!(frames > 0);
    assert!(peak > 0.05, "WAV samples must contain the clip, peak={peak}");

    let silent = dir.join("silent.wav");
    let empty = fixture("cli-data-dump-empty");
    let silent_render = run_env(
        &[
            "render-audio",
            empty.to_str().unwrap(),
            "--output",
            silent.to_str().unwrap(),
            "--duration",
            "0.25",
            "--sample-rate",
            "48000",
            "--format=json",
        ],
        &[("AUDIODEV", "/no/such/shoal-audio-device")],
    );
    let silent_json = json_ok(&silent_render, "render-audio");
    assert_eq!(silent_json["result"]["duration"].as_f64(), Some(0.25));
    let (_rate, _ch, _bits, silent_frames, silent_peak) = wav_info(&silent);
    assert_eq!(silent_frames, 12_000, "silent capture keeps the requested duration");
    assert!(
        silent_peak < 0.01,
        "a file with no audio still writes a silent WAV, peak={silent_peak}"
    );
}

#[test]
fn drive_touch_hits_target_and_keeps_json_fields() {
    let project = fixture("cli-touch");
    json_ok(
        &run(&["verify", project.to_str().unwrap(), "--format=json"]),
        "verify",
    );
    let dir = temp_dir("touch");
    let script = dir.join("touch.txt");
    fs::write(&script, "touch down 1 200 200\ntouch up 1 200 200\n").unwrap();
    let frame = dir.join("touch.png");
    let probe = run(&[
        "drive",
        project.to_str().unwrap(),
        "--script",
        script.to_str().unwrap(),
        "--output",
        frame.to_str().unwrap(),
        "--format=json",
    ]);
    drive_line_is_accepted(&probe, "touch");

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping touch playback: MIT runtime is not linked");
        return;
    }
    let (output, json) = drive(&project, &script, &frame);
    assert!(
        output.status.success() && json["ok"] == true,
        "touch drive should hit Target: stdout={} stderr={}",
        stdout_text(&output),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(json["command"], "drive");
    for field in ["path", "width", "height", "hit", "hitName", "time"] {
        assert!(json["result"].get(field).is_some(), "drive missing {field}: {json}");
    }
    assert_eq!(json["result"]["hit"], true, "touch must set hit: {json}");
    assert_eq!(json["result"]["hitName"], "Target");

    fs::write(&script, "touch down 1 10 10\ntouch up 1 10 10\n").unwrap();
    let miss_frame = dir.join("touch-miss.png");
    let (miss, miss_json) = drive(&project, &script, &miss_frame);
    assert!(miss.status.success() && miss_json["ok"] == true, "{miss_json}");
    assert_eq!(
        miss_json["result"]["hit"], false,
        "touch outside Target must not report a hit: {miss_json}"
    );
}

#[test]
fn drive_semantic_tap_uses_semantics_ids() {
    let riv = fixture("cli-semantics").join("tabtest.riv");
    let tree = run(&[
        "semantics",
        riv.to_str().unwrap(),
        "--artboard",
        "Artboard",
        "--format=json",
    ]);
    command_is_recognized(&tree, "semantics");
    if !riv_player::Player::runtime_linked() {
        let dir = temp_dir("semantic-unlinked");
        let script = dir.join("semantic.txt");
        fs::write(&script, "semantic tap 1\n").unwrap();
        let probe = run(&[
            "drive",
            riv.to_str().unwrap(),
            "--script",
            script.to_str().unwrap(),
            "--output",
            dir.join("semantic.png").to_str().unwrap(),
            "--format=json",
        ]);
        drive_line_is_accepted(&probe, "semantic");
        eprintln!("skipping semantic drive: MIT runtime is not linked");
        return;
    }
    let json = json_ok(&tree, "semantics");
    let id = node_by_label(&json, "All")["id"]
        .as_u64()
        .unwrap_or_else(|| panic!("All node needs an id: {json}"));

    let dir = temp_dir("semantic");
    let script = dir.join("semantic.txt");
    fs::write(
        &script,
        format!("semantic tap {id}\nsemantic increase {id}\nsemantic decrease {id}\n"),
    )
    .unwrap();
    let frame = dir.join("semantic.png");
    let probe = run(&[
        "drive",
        riv.to_str().unwrap(),
        "--script",
        script.to_str().unwrap(),
        "--output",
        frame.to_str().unwrap(),
        "--format=json",
    ]);
    drive_line_is_accepted(&probe, "semantic");

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping semantic drive: MIT runtime is not linked");
        return;
    }
    let (output, drive_json) = drive(&riv, &script, &frame);
    assert!(
        output.status.success() && drive_json["ok"] == true,
        "semantic tap/increase/decrease should run: stdout={} stderr={}",
        stdout_text(&output),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(drive_json["command"], "drive");
    assert!(frame.is_file(), "semantic drive must still capture a frame");
}

#[test]
fn drive_data_set_changes_dumped_value() {
    let project = fixture("cli-data-dump");
    json_ok(
        &run(&["verify", project.to_str().unwrap(), "--format=json"]),
        "verify",
    );
    let dir = temp_dir("data-set");
    let script = dir.join("data.txt");
    fs::write(&script, "data set speed 40\ntime 0\n").unwrap();
    let frame = dir.join("data.png");
    let probe = run(&[
        "drive",
        project.to_str().unwrap(),
        "--script",
        script.to_str().unwrap(),
        "--output",
        frame.to_str().unwrap(),
        "--format=json",
    ]);
    drive_line_is_accepted(&probe, "data set");

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping data set playback: MIT runtime is not linked");
        return;
    }
    let (output, json) = drive(&project, &script, &frame);
    assert!(
        output.status.success() && json["ok"] == true,
        "data set should write the bound number: stdout={} stderr={}",
        stdout_text(&output),
        String::from_utf8_lossy(&output.stderr)
    );

    let dump = run(&[
        "data-dump",
        project.to_str().unwrap(),
        "--instance",
        "Car1",
        "--format=json",
    ]);
    let before = json_ok(&dump, "data-dump");
    assert_eq!(value_by_path(&before, "speed")["value"].as_f64(), Some(12.0));

    // Drive is a separate process, so the durable check is that later time
    // lines in the same script see the new value: the bound bar is wider.
    let before_png = dir.join("before.png");
    let after_png = dir.join("after.png");
    assert!(run(&[
        "screenshot",
        project.to_str().unwrap(),
        "--output",
        before_png.to_str().unwrap(),
    ])
    .status
    .success());
    fs::write(&script, "data set speed 320\ntime 0\n").unwrap();
    let (driven, driven_json) = drive(&project, &script, &after_png);
    assert!(
        driven.status.success() && driven_json["ok"] == true,
        "{driven_json}"
    );
    assert_ne!(
        fs::read(&before_png).unwrap(),
        fs::read(&after_png).unwrap(),
        "data set speed 320 must change the bound rectangle before the capture"
    );
}

#[test]
fn earlier_commands_still_work() {
    let dir = temp_dir("earlier");
    let project = dir.join("proj");
    assert!(run(&["create", project.to_str().unwrap()]).status.success());
    json_ok(
        &run(&["verify", project.to_str().unwrap(), "--format=json"]),
        "verify",
    );
    json_ok(
        &run(&["inspect", project.to_str().unwrap(), "--format=json"]),
        "inspect",
    );
    let schema = json_ok(
        &run(&["schema", "Artboard", "--format=json"]),
        "schema",
    );
    assert_eq!(schema["result"]["types"][0]["name"], "Artboard");

    let riv = dir.join("starter.riv");
    json_ok(
        &run(&[
            "export",
            project.to_str().unwrap(),
            "--output",
            riv.to_str().unwrap(),
            "--format=json",
        ]),
        "export",
    );

    let bound = fixture("data-number-bind");
    json_ok(
        &run(&["verify", bound.to_str().unwrap(), "--format=json"]),
        "verify",
    );
    json_ok(
        &run(&["verify", fixture("cli-audio").to_str().unwrap(), "--format=json"]),
        "verify",
    );

    if !riv_player::Player::runtime_linked() {
        eprintln!("skipping earlier playback: MIT runtime is not linked");
        return;
    }
    let png = dir.join("starter.png");
    json_ok(
        &run(&[
            "screenshot",
            project.to_str().unwrap(),
            "--output",
            png.to_str().unwrap(),
            "--format=json",
        ]),
        "screenshot",
    );
    let script = dir.join("pointer.txt");
    fs::write(&script, "pointer move 200 200\npointer down 200 200\n").unwrap();
    let frame = dir.join("pointer.png");
    let (output, json) = drive(&project, &script, &frame);
    assert!(output.status.success() && json["ok"] == true, "{json}");
    assert_eq!(json["result"]["hit"], true);
    assert_eq!(json["result"]["hitName"], "Box");
}
