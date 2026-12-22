//! Issue 28 acceptance checks: an audio clip exports and `render-audio` can
//! capture it, and events appear in player event output.
//!
//! These tests encode the frozen Phase 4 contract. They do not implement audio
//! or events. Script audio is out of scope.

use riv_format::{read_riv, splash_findings};
use riv_player::Player;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const TYPE_FILE_ASSET_CONTENTS: u16 = 106;
const TYPE_EVENT: u16 = 128;
const TYPE_OPEN_URL_EVENT: u16 = 131;
const TYPE_AUDIO_ASSET: u16 = 406;
const TYPE_AUDIO_EVENT: u16 = 407;
const PROP_FILE_BYTES: u16 = 212;
const PROP_ASSET_NAME: u16 = 203;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_shoal"))
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shoal-issue28-{label}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_project(dir: &Path, rml: &str) -> PathBuf {
    let project = dir.join("proj");
    assert!(
        Command::new(bin())
            .args(["create", project.to_str().unwrap()])
            .status()
            .unwrap()
            .success()
    );
    fs::write(project.join("scene/main.rml"), rml).unwrap();
    project
}

fn json_cmd(args: &[&str]) -> (std::process::Output, serde_json::Value) {
    let output = Command::new(bin()).args(args).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let value = serde_json::from_str(stdout.trim()).unwrap_or_else(|err| {
        panic!(
            "expected one JSON object from shoal {}: {err}; stdout={stdout:?} stderr={}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        )
    });
    (output, value)
}

/// 0.25 s, 48 kHz, mono, 16-bit PCM sine at amplitude 0.8.
fn write_tone_wav(path: &Path) {
    let sample_rate = 48_000u32;
    let frames = 12_000u32;
    let channels = 1u16;
    let bits = 16u16;
    let data_bytes = frames * u32::from(channels) * u32::from(bits / 8);
    let mut bytes = Vec::with_capacity(44 + data_bytes as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&channels.to_le_bytes());
    bytes.extend_from_slice(&sample_rate.to_le_bytes());
    let byte_rate = sample_rate * u32::from(channels) * u32::from(bits / 8);
    bytes.extend_from_slice(&byte_rate.to_le_bytes());
    let block_align = channels * (bits / 8);
    bytes.extend_from_slice(&block_align.to_le_bytes());
    bytes.extend_from_slice(&bits.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());
    for i in 0..frames {
        let t = i as f32 / sample_rate as f32;
        let sample = (t * 440.0 * std::f32::consts::TAU).sin() * 0.8;
        let pcm = (sample * i16::MAX as f32) as i16;
        bytes.extend_from_slice(&pcm.to_le_bytes());
    }
    fs::write(path, bytes).unwrap();
}

fn wav_peak(path: &Path) -> (u32, u16, u16, u32, f32) {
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
    assert!(channels == 1 || channels == 2, "channels is 1 or 2, got {channels}");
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

fn exported_file(project: &Path, riv: &Path) -> riv_format::RivFile {
    let export = Command::new(bin())
        .args([
            "export",
            project.to_str().unwrap(),
            "--output",
            riv.to_str().unwrap(),
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(
        export.status.success(),
        "export failed: stdout={} stderr={}",
        String::from_utf8_lossy(&export.stdout),
        String::from_utf8_lossy(&export.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&export.stdout).unwrap();
    assert_eq!(json["ok"], true);
    let bytes = fs::read(riv).unwrap();
    assert!(bytes.starts_with(b"RIVE"));
    let file = read_riv(&bytes).expect("exported bytes should be a .riv file");
    assert!(
        splash_findings(&file).is_empty(),
        "export must stay splash-free"
    );
    file
}

const AUDIO_CLIP: &str = r#"<Rive version="1" kind="fragment">
  <AudioAsset name="beep" asset="beep.wav" volume="1"/>
  <Artboard name="Main" width="400" height="400">
    <Shape name="Dot" x="200" y="200">
      <Ellipse width="80" height="80"/>
      <Fill><SolidColor colorValue="FF3366FF"/></Fill>
    </Shape>
    <AudioEvent name="Beep" asset="beep.wav"/>
    <LinearAnimation name="tone" fps="60" duration="30" loop="oneshot">
      <KeyedObject object="Beep">
        <KeyedProperty property="trigger">
          <KeyFrameCallback frame="1"/>
        </KeyedProperty>
      </KeyedObject>
    </LinearAnimation>
  </Artboard>
</Rive>
"#;

const EVENTS: &str = r#"<Rive version="1" kind="fragment">
  <Artboard name="Main" width="400" height="400" defaultStateMachine="Main">
    <Shape name="Hit" x="200" y="200">
      <Rectangle width="160" height="160"/>
      <Fill><SolidColor colorValue="FF3366FF"/></Fill>
    </Shape>
    <Event name="Ping"/>
    <OpenUrlEvent name="Docs" url="https://example.invalid/shoal" target="blank"/>
    <LinearAnimation name="idle" fps="60" duration="30" loop="loop">
      <KeyedObject object="Hit">
        <KeyedProperty property="opacity">
          <KeyFrameDouble frame="0" value="1"/>
          <KeyFrameDouble frame="30" value="1"/>
        </KeyedProperty>
      </KeyedObject>
    </LinearAnimation>
    <StateMachine name="Main">
      <StateMachineLayer name="Layer">
        <EntryState name="Entry"><StateTransition to="Idle"/></EntryState>
        <AnyState name="Any"/>
        <ExitState name="Exit"/>
        <AnimationState name="Idle" animation="idle"/>
      </StateMachineLayer>
      <StateMachineListener target="Hit" listener="click">
        <ListenerFireEvent event="Ping"/>
      </StateMachineListener>
      <StateMachineListener target="Hit" listener="click">
        <ListenerFireEvent event="Docs"/>
      </StateMachineListener>
    </StateMachine>
  </Artboard>
</Rive>
"#;

/// Host API named by the spec: the player reports events.
/// A default empty implementation keeps this test compiling on main, where
/// `Player` has no event output yet. An inherent `Player::events` wins.
trait PlayerEventOutput {
    fn events(&mut self) -> Vec<ReportedEvent> {
        Vec::new()
    }
}

#[derive(Clone, Debug, Default)]
struct ReportedEvent {
    #[allow(dead_code)]
    name: String,
}

impl PlayerEventOutput for Player {}

fn player_event_output(player: &mut Player) -> String {
    format!("{:?}", player.events())
}

#[test]
fn audio_clip_exports() {
    let dir = temp_dir("clip-export");
    let project = write_project(&dir, AUDIO_CLIP);
    fs::create_dir_all(project.join("assets")).unwrap();
    write_tone_wav(&project.join("assets/beep.wav"));

    let (verify, verify_json) = json_cmd(&[
        "verify",
        project.to_str().unwrap(),
        "--format=json",
    ]);
    assert!(
        verify.status.success(),
        "audio clip project should verify: {}",
        String::from_utf8_lossy(&verify.stdout)
    );
    assert_eq!(verify_json["ok"], true);
    let diagnostics = verify_json["diagnostics"].as_array().cloned().unwrap_or_default();
    assert!(
        diagnostics.iter().all(|item| item["severity"] != "error"),
        "{diagnostics:?}"
    );

    let riv = dir.join("clip.riv");
    let file = exported_file(&project, &riv);
    assert!(
        file.objects.iter().any(|object| object.type_key == TYPE_AUDIO_ASSET),
        "export must write an AudioAsset clip"
    );
    let audio = file
        .objects
        .iter()
        .find(|object| object.type_key == TYPE_AUDIO_ASSET)
        .unwrap();
    let asset_name = audio
        .property(PROP_ASSET_NAME)
        .and_then(|property| property.value.as_str())
        .unwrap_or("");
    assert!(
        asset_name.contains("beep"),
        "AudioAsset name should identify the clip, got {asset_name:?}"
    );
    let embedded = file.objects.iter().any(|object| {
        object.type_key == TYPE_FILE_ASSET_CONTENTS
            && object
                .property(PROP_FILE_BYTES)
                .and_then(|property| match &property.value {
                    riv_format::PropertyValue::Bytes(bytes) => Some(bytes.as_slice()),
                    _ => None,
                })
                .is_some_and(|bytes| bytes.starts_with(b"RIFF") && bytes.len() > 44)
    });
    assert!(embedded, "embedded export must write the clip bytes");
    assert!(
        file.objects.iter().any(|object| object.type_key == TYPE_AUDIO_EVENT),
        "export must write the AudioEvent that plays the clip"
    );
}

#[test]
fn render_audio_captures_exported_clip() {
    if !Player::runtime_linked() {
        eprintln!("skipping render-audio: MIT runtime is not linked");
        return;
    }
    let dir = temp_dir("clip-render");
    let project = write_project(&dir, AUDIO_CLIP);
    fs::create_dir_all(project.join("assets")).unwrap();
    write_tone_wav(&project.join("assets/beep.wav"));
    let riv = dir.join("clip.riv");
    let _ = exported_file(&project, &riv);

    let wav = dir.join("clip.wav");
    let render = Command::new(bin())
        .args([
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
        ])
        .output()
        .unwrap();
    assert!(
        render.status.success(),
        "render-audio should capture the clip: stdout={} stderr={}",
        String::from_utf8_lossy(&render.stdout),
        String::from_utf8_lossy(&render.stderr)
    );
    let json: serde_json::Value = serde_json::from_str(String::from_utf8_lossy(&render.stdout).trim())
        .unwrap_or_else(|err| {
            panic!(
                "render-audio --format=json must write one object: {err}; stdout={}",
                String::from_utf8_lossy(&render.stdout)
            )
        });
    assert_eq!(json["ok"], true);
    assert_eq!(json["command"], "render-audio");
    let result = &json["result"];
    assert_eq!(result["sampleRate"], 48000);
    assert!(
        result["channels"] == 1 || result["channels"] == 2,
        "channels {}",
        result["channels"]
    );
    assert!(result["frames"].as_u64().unwrap_or(0) > 0, "{result}");
    let reported_peak = result["peak"].as_f64().unwrap_or(0.0);
    assert!(
        reported_peak > 0.05,
        "captured clip must be audible, peak={reported_peak}"
    );

    assert!(wav.is_file(), "render-audio must write {}", wav.display());
    let (sample_rate, channels, _bits, frames, peak) = wav_peak(&wav);
    assert_eq!(sample_rate, 48000);
    assert!(channels == 1 || channels == 2);
    assert!(frames > 0);
    assert!(
        peak > 0.05,
        "WAV samples must contain the clip, peak={peak}"
    );

    let riv_wav = dir.join("from-riv.wav");
    let from_riv = Command::new(bin())
        .args([
            "render-audio",
            riv.to_str().unwrap(),
            "--output",
            riv_wav.to_str().unwrap(),
            "--animation",
            "tone",
            "--duration",
            "0.5",
            "--format=json",
        ])
        .output()
        .unwrap();
    assert!(
        from_riv.status.success(),
        "render-audio should also capture the exported .riv: stdout={} stderr={}",
        String::from_utf8_lossy(&from_riv.stdout),
        String::from_utf8_lossy(&from_riv.stderr)
    );
    let (_rate, _ch, _bits, _frames, riv_peak) = wav_peak(&riv_wav);
    assert!(
        riv_peak > 0.05,
        "exported .riv clip must stay audible, peak={riv_peak}"
    );
}

#[test]
fn events_export() {
    let dir = temp_dir("events-export");
    let project = write_project(&dir, EVENTS);
    let (verify, verify_json) = json_cmd(&[
        "verify",
        project.to_str().unwrap(),
        "--format=json",
    ]);
    assert!(
        verify.status.success(),
        "event project should verify: {}",
        String::from_utf8_lossy(&verify.stdout)
    );
    assert_eq!(verify_json["ok"], true);

    let riv = dir.join("events.riv");
    let file = exported_file(&project, &riv);
    assert!(
        file.objects.iter().any(|object| object.type_key == TYPE_EVENT && object.name() == Some("Ping")),
        "export must write Event Ping"
    );
    assert!(
        file.objects
            .iter()
            .any(|object| object.type_key == TYPE_OPEN_URL_EVENT && object.name() == Some("Docs")),
        "export must write OpenUrlEvent Docs"
    );
}

#[test]
fn events_appear_in_player_event_output() {
    if !Player::runtime_linked() {
        eprintln!("skipping player events: MIT runtime is not linked");
        return;
    }
    let dir = temp_dir("events-play");
    let project = write_project(&dir, EVENTS);
    let riv = dir.join("events.riv");
    let file = exported_file(&project, &riv);
    let bytes = fs::read(&riv).unwrap();
    let mut player = Player::load_with_assets(&bytes, Some(&project), Some("Main"))
        .expect("exported event file should load");

    player.advance_scene(0.0).expect("state machine should start");
    let before = player_event_output(&mut player);
    assert!(
        !before.contains("Ping") && !before.contains("Docs"),
        "events should not appear before they fire, got {before}"
    );

    player.pointer(0, 200.0, 200.0).unwrap();
    player.pointer(1, 200.0, 200.0).unwrap();
    player.pointer(2, 200.0, 200.0).unwrap();
    player.advance_scene(0.05).expect("click should advance the machine");

    let output = player_event_output(&mut player);
    assert!(
        output.contains("Ping"),
        "player event output should include Ping, got {output}"
    );
    assert!(
        output.contains("Docs"),
        "player event output should include Docs, got {output}"
    );

    let _ = file;
}
