use riv_format::{
    read_riv, signature_required, splash_findings, RivFile, TYPE_SCRIPT_ASSET, TYPE_SHADER_ASSET,
};
use riv_runtime::{runtime_available, NativePlayer, RuntimeError};

pub use riv_runtime::AudioCapture;

#[derive(Clone, Debug, Default)]
pub struct ReportedEvent {
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct SignatureDiagnostic {
    pub code: String,
    pub message: String,
}

pub struct Player {
    native: NativePlayer,
    bytes: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Player {
    pub fn load(bytes: &[u8]) -> Result<Self, RuntimeError> {
        Self::load_with_assets(bytes, None, None)
    }

    pub fn load_with_assets(
        bytes: &[u8],
        asset_dir: Option<&std::path::Path>,
        artboard: Option<&str>,
    ) -> Result<Self, RuntimeError> {
        let dir = asset_dir.and_then(|path| path.to_str());
        let mut native = NativePlayer::load_with_assets(bytes, dir)?;
        if let Some(name) = artboard {
            native.select_artboard(name)?;
        }
        Ok(Self {
            native,
            bytes: bytes.to_vec(),
        })
    }

    pub fn hit_name(&self) -> String {
        self.native.hit_name()
    }

    pub fn runtime_linked() -> bool {
        runtime_available()
    }

    pub fn artboard_count(&self) -> usize {
        self.native.artboard_count()
    }

    pub fn artboard_name(&self, index: usize) -> Option<String> {
        self.native.artboard_name(index)
    }

    pub fn artboard_size(&self) -> Result<(f32, f32), RuntimeError> {
        self.native.artboard_size()
    }

    pub fn play(&mut self) -> Result<(), RuntimeError> {
        self.native.advance(0.0)
    }

    pub fn pause(&self) {}

    pub fn seek(&mut self, seconds: f32) -> Result<(), RuntimeError> {
        self.native.seek(seconds)
    }

    pub fn apply_animation(&mut self, name: Option<&str>, seconds: f32) -> Result<(), RuntimeError> {
        self.native.apply_animation(name, seconds)
    }

    pub fn pointer(&mut self, action: i32, x: f32, y: f32) -> Result<bool, RuntimeError> {
        self.native.pointer(action, x, y)
    }

    pub fn select_artboard(&mut self, name: &str) -> Result<(), RuntimeError> {
        self.native.select_artboard(name)
    }

    pub fn bind_instance(&mut self, instance: Option<&str>) -> Result<(), RuntimeError> {
        self.native.bind_instance(instance)
    }

    pub fn data_dump(&mut self, time: f32) -> Result<String, RuntimeError> {
        self.native.data_dump(time)
    }

    pub fn data_set(&mut self, path: &str, value: &str) -> Result<(), RuntimeError> {
        self.native.data_set(path, value)
    }

    pub fn data_fire(&mut self, path: &str) -> Result<(), RuntimeError> {
        self.native.data_fire(path)
    }

    pub fn semantics(&mut self, time: f32) -> Result<String, RuntimeError> {
        self.native.semantics(time)
    }

    pub fn touch(&mut self, action: i32, id: i32, x: f32, y: f32) -> Result<bool, RuntimeError> {
        self.native.touch(action, id, x, y)
    }

    pub fn semantic_action(&mut self, action: i32, id: u32) -> Result<(), RuntimeError> {
        self.native.semantic_action(action, id)
    }

    pub fn semantic_focus(&mut self, id: u32) -> Result<(), RuntimeError> {
        self.native.semantic_focus(id)
    }

    pub fn semantic_clear(&mut self) -> Result<(), RuntimeError> {
        self.native.semantic_clear()
    }

    pub fn advance_scene(&mut self, seconds: f32) -> Result<(), RuntimeError> {
        self.native.advance_scene(seconds)
    }

    pub fn events(&mut self) -> Vec<ReportedEvent> {
        self.native
            .events()
            .into_iter()
            .map(|name| ReportedEvent { name })
            .collect()
    }

    pub fn render_audio(
        &mut self,
        animation: Option<&str>,
        time: f32,
        duration: Option<f32>,
        sample_rate: u32,
    ) -> Result<AudioCapture, RuntimeError> {
        self.native
            .render_audio(animation, time, duration, sample_rate)
    }

    pub fn key(&mut self, key: i32, modifiers: i32, pressed: bool) -> Result<(), RuntimeError> {
        self.native.key(key, modifiers, pressed)
    }

    pub fn gamepad_connect(&mut self, device: i32) -> Result<(), RuntimeError> {
        self.native.gamepad_connect(device)
    }

    pub fn gamepad_change(
        &mut self,
        device: i32,
        kind: i32,
        index: i32,
        value: f32,
    ) -> Result<(), RuntimeError> {
        self.native.gamepad_change(device, kind, index, value)
    }

    pub fn gamepad_disconnect(&mut self, device: i32) -> Result<(), RuntimeError> {
        self.native.gamepad_disconnect(device)
    }

    pub fn has_state_machine(&self) -> bool {
        read_riv(&self.bytes)
            .map(|file| file.objects.iter().any(|object| object.type_key == 53))
            .unwrap_or(false)
    }

    pub fn has_animation(&self) -> bool {
        read_riv(&self.bytes)
            .map(|file| file.objects.iter().any(|object| object.type_key == 31))
            .unwrap_or(false)
    }

    pub fn draw_held(
        &mut self,
        width: u32,
        height: u32,
        seed: u32,
    ) -> Result<Frame, RuntimeError> {
        validate_screenshot_size(width, height).map_err(|message| RuntimeError { message })?;
        let rgba = self.native.draw_rgba(width, height, seed, 0.0)?;
        Ok(Frame {
            width,
            height,
            rgba,
        })
    }

    pub fn signature_diagnostics(&self) -> Vec<SignatureDiagnostic> {
        let Ok(file) = read_riv(&self.bytes) else {
            return Vec::new();
        };
        signature_diagnostics(&file)
    }

    pub fn screenshot(
        &mut self,
        time: f32,
        width: u32,
        height: u32,
        seed: u32,
    ) -> Result<Frame, RuntimeError> {
        self.screenshot_with_fit(time, width, height, seed, 1)
    }

    pub fn screenshot_animation(
        &mut self,
        animation: Option<&str>,
        time: f32,
        width: u32,
        height: u32,
        seed: u32,
    ) -> Result<Frame, RuntimeError> {
        validate_screenshot_size(width, height).map_err(|message| RuntimeError { message })?;
        self.native.apply_animation(animation, time)?;
        let rgba = self.native.draw_rgba(width, height, seed, time)?;
        Ok(Frame {
            width,
            height,
            rgba,
        })
    }

    pub fn screenshot_with_fit(
        &mut self,
        time: f32,
        width: u32,
        height: u32,
        seed: u32,
        fit: u32,
    ) -> Result<Frame, RuntimeError> {
        validate_screenshot_size(width, height).map_err(|message| RuntimeError { message })?;
        self.native.seek(time)?;
        let rgba = self.native.draw_rgba_fit(width, height, seed, time, fit)?;
        Ok(Frame {
            width,
            height,
            rgba,
        })
    }
}

pub fn fit_code(name: &str) -> Option<u32> {
    Some(match name {
        "fill" => 0,
        "contain" => 1,
        "cover" => 2,
        "fitWidth" => 3,
        "fitHeight" => 4,
        "none" => 5,
        "scaleDown" => 6,
        "layout" => 7,
        _ => return None,
    })
}

pub fn validate_screenshot_size(width: u32, height: u32) -> Result<(), String> {
    riv_runtime::rgba_buffer_len(width, height)
        .map(|_| ())
        .map_err(|err| err.message)
}

pub fn signature_diagnostics(file: &RivFile) -> Vec<SignatureDiagnostic> {
    let mut out = Vec::new();
    let required = signature_required(file);
    for (type_key, code, content) in [
        (TYPE_SCRIPT_ASSET, "signature.luau", "Luau"),
        (TYPE_SHADER_ASSET, "signature.shader", "shaders"),
    ] {
        if required
            .iter()
            .any(|&index| file.objects[index].type_key == type_key)
        {
            out.push(SignatureDiagnostic {
                code: code.into(),
                message: format!(
                    "file contains {content}; official product runtimes refuse {content} without a valid Rive signature. This stack does not verify signatures, and does not forge or claim a Rive signature."
                ),
            });
        }
    }
    for finding in splash_findings(file) {
        out.push(SignatureDiagnostic {
            code: "splash.present".into(),
            message: finding.reason,
        });
    }
    out
}

pub fn write_png(path: &std::path::Path, frame: &Frame) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(file, frame.width, frame.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer
        .write_image_data(&frame.rgba)
        .map_err(|e| e.to_string())?;
    Ok(())
}
