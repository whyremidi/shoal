//! Audio assets, blob assets, and events.

use crate::compile::{parse_f32, remember, set_name, Ctx, Pending};
use crate::diagnostic::Diagnostic;
use crate::rml::RmlNode;
use riv_format::{FieldKind, PropertyValue, RivFile, RivObject, PROP_PARENT_ID};

pub const TYPE_EVENT: u16 = 128;
pub const TYPE_OPEN_URL_EVENT: u16 = 131;
pub const TYPE_AUDIO_ASSET: u16 = 406;
pub const TYPE_AUDIO_EVENT: u16 = 407;
pub const TYPE_BLOB_ASSET: u16 = 649;
pub const TYPE_KEYFRAME_CALLBACK: u16 = 171;

pub const PROP_ASSET_NAME: u16 = 203;
pub const PROP_ASSET_ID: u16 = 204;
pub const PROP_AUDIO_VOLUME: u16 = 530;
pub const PROP_OPEN_URL: u16 = 248;
pub const PROP_OPEN_URL_TARGET: u16 = 249;
pub const PROP_AUDIO_EVENT_ASSET: u16 = 408;
pub const PROP_EVENT_TRIGGER: u16 = 395;
pub const PROP_KEYFRAME_FRAME: u16 = 67;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeclaredAsset {
    Audio,
    Blob,
}

pub fn is_audio_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".mp3") || lower.ends_with(".wav") || lower.ends_with(".flac")
}

pub fn asset_declarations(nodes: &[RmlNode]) -> Vec<(String, DeclaredAsset, Option<String>, Option<String>)> {
    let mut out = Vec::new();
    fn walk(
        node: &RmlNode,
        out: &mut Vec<(String, DeclaredAsset, Option<String>, Option<String>)>,
    ) {
        if node.name == "AudioAsset" || node.name == "BlobAsset" {
            if let Some(asset) = node.attrs.get("asset") {
                let kind = if node.name == "BlobAsset" {
                    DeclaredAsset::Blob
                } else {
                    DeclaredAsset::Audio
                };
                out.push((
                    asset.clone(),
                    kind,
                    node.attrs.get("name").cloned(),
                    node.attrs.get("volume").cloned(),
                ));
            }
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    for node in nodes {
        walk(node, &mut out);
    }
    out
}

pub fn declared_kind(
    declarations: &[(String, DeclaredAsset, Option<String>, Option<String>)],
    name: &str,
) -> Option<DeclaredAsset> {
    declarations
        .iter()
        .find(|(asset, _, _, _)| asset == name)
        .map(|(_, kind, _, _)| *kind)
}

pub fn declared_name(
    declarations: &[(String, DeclaredAsset, Option<String>, Option<String>)],
    name: &str,
) -> Option<String> {
    declarations
        .iter()
        .find(|(asset, _, _, _)| asset == name)
        .and_then(|(_, _, authored, _)| authored.clone())
}

pub fn declared_volume(
    declarations: &[(String, DeclaredAsset, Option<String>, Option<String>)],
    name: &str,
) -> Option<f32> {
    declarations
        .iter()
        .find(|(asset, _, _, _)| asset == name)
        .and_then(|(_, _, _, volume)| volume.as_ref())
        .and_then(|value| value.parse().ok())
}

pub fn compile_child(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) -> bool {
    match node.name.as_str() {
        "Event" | "OpenUrlEvent" | "AudioEvent" => {
            compile_event(node, parent_id, next_index, file, ctx);
            true
        }
        "AudioAsset" | "BlobAsset" => true,
        _ => false,
    }
}

fn compile_event(
    node: &RmlNode,
    parent_id: u64,
    next_index: &mut u64,
    file: &mut RivFile,
    ctx: &mut Ctx,
) {
    let index = *next_index;
    *next_index += 1;
    let type_key = match node.name.as_str() {
        "OpenUrlEvent" => TYPE_OPEN_URL_EVENT,
        "AudioEvent" => TYPE_AUDIO_EVENT,
        _ => TYPE_EVENT,
    };
    let mut event = RivObject::new(type_key);
    set_name(&mut event, node);
    event.set(PROP_PARENT_ID, FieldKind::Uint, PropertyValue::Uint(parent_id));
    if node.name == "OpenUrlEvent" {
        if let Some(url) = node.attrs.get("url") {
            event.set(
                PROP_OPEN_URL,
                FieldKind::Bytes,
                PropertyValue::Bytes(url.clone().into_bytes()),
            );
        }
        // Runtime targets: blank 0, parent 1, self 2.
        let target = match node.attrs.get("target").map(String::as_str) {
            Some("self") | Some("_self") => 2,
            Some("parent") | Some("_parent") => 1,
            _ => 0,
        };
        event.set(
            PROP_OPEN_URL_TARGET,
            FieldKind::Uint,
            PropertyValue::Uint(target),
        );
    }
    remember(&mut event, node, index, ctx);
    let object_index = file.objects.len();
    file.objects.push(event);
    if node.name == "AudioEvent" {
        if let Some(asset) = node.attrs.get("asset") {
            ctx.pending.push(Pending::Asset {
                object: object_index,
                key: PROP_AUDIO_EVENT_ASSET,
                name: asset.clone(),
                node: node.clone(),
            });
        } else {
            ctx.diagnostics.push(Diagnostic::error(
                "rml.asset",
                node.file.clone(),
                node.line,
                node.column,
                "AudioEvent needs an asset",
            ));
        }
    }
    for child in &node.children {
        if crate::data::is_bind_node(child) {
            continue;
        }
        if !compile_child(child, index, next_index, file, ctx) {
            crate::data::compile_artboard_child(child, index, next_index, file, ctx);
        }
    }
    crate::data::compile_bind_children(node, node.name.as_str(), file, ctx);
}

pub fn write_keyframe_callback(frame: &RmlNode, file: &mut RivFile, ctx: &mut Ctx) {
    let mut keyframe = RivObject::new(TYPE_KEYFRAME_CALLBACK);
    keyframe.set(
        PROP_KEYFRAME_FRAME,
        FieldKind::Uint,
        PropertyValue::Uint(parse_f32(frame, "frame", 0.0, ctx.diagnostics) as u64),
    );
    file.objects.push(keyframe);
}
