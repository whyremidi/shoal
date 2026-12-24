use crate::diagnostic::Diagnostic;
use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Deserialize)]
pub struct Manifest {
    #[serde(default = "default_artboard")]
    pub default_artboard: String,
    #[serde(default)]
    pub assets: Vec<String>,
    #[serde(default)]
    pub scripts: ScriptSettings,
    #[serde(default)]
    pub gpu: GpuSettings,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ScriptSettings {
    #[serde(default)]
    pub enable_unsigned_local: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct GpuSettings {
    #[serde(default = "default_true")]
    pub enable_gpu_canvas: bool,
}

impl Default for GpuSettings {
    fn default() -> Self {
        Self {
            enable_gpu_canvas: true,
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_artboard() -> String {
    "Main".into()
}

pub fn manifest_path(project: &Path) -> std::path::PathBuf {
    let current = project.join(crate::PROJECT_MANIFEST);
    if current.exists() {
        return current;
    }
    let legacy = project.join(crate::LEGACY_PROJECT_MANIFEST);
    if legacy.exists() {
        return legacy;
    }
    current
}

pub fn load_manifest(project: &Path) -> Result<Manifest, Vec<Diagnostic>> {
    let path = manifest_path(project);
    let text = fs::read_to_string(&path).map_err(|err| {
        vec![Diagnostic::error(
            "manifest.missing",
            path.display().to_string(),
            1,
            1,
            format!("cannot read manifest: {err}"),
        )]
    })?;
    parse_manifest(&text).map_err(|message| {
        vec![Diagnostic::error(
            "manifest.parse",
            path.display().to_string(),
            1,
            1,
            message,
        )]
    })
}

fn parse_manifest(text: &str) -> Result<Manifest, String> {
    let mut manifest = Manifest {
        default_artboard: default_artboard(),
        assets: Vec::new(),
        scripts: ScriptSettings::default(),
        gpu: GpuSettings::default(),
    };
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("line {} is not a key/value pair", index + 1));
        };
        let key = key.trim();
        let value = value.trim().trim_matches('"');
        match key {
            "default_artboard" => manifest.default_artboard = value.to_string(),
            "enable_unsigned_local" => manifest.scripts.enable_unsigned_local = value == "true",
            "enable_gpu_canvas" => manifest.gpu.enable_gpu_canvas = value != "false",
            "assets" => {}
            other => return Err(format!("unknown manifest key {other}")),
        }
    }
    Ok(manifest)
}
