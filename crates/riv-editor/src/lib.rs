//! Minimal preview editor. It is not a visual authoring tool.

use riv_format::write_riv;
use riv_player::{write_png, HostFlags, Player};
use riv_project::{compile_project, parse_project_rml};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;

pub fn phase() -> u8 {
    2
}

pub fn hierarchy(project: &Path) -> Result<String, String> {
    let scene = parse_project_rml(project);
    let mut out = String::new();
    for root in &scene.roots {
        write_node(root, 0, &mut out);
    }
    Ok(out)
}

fn write_node(node: &riv_project::rml_node::RmlNode, depth: usize, out: &mut String) {
    out.push_str(&"  ".repeat(depth));
    out.push_str(&node.name);
    if let Some(name) = node.attrs.get("name") {
        out.push(' ');
        out.push_str(name);
    }
    out.push('\n');
    for child in &node.children {
        write_node(child, depth + 1, out);
    }
}

pub fn set_property(project: &Path, object: &str, attribute: &str, value: &str) -> Result<(), String> {
    let scene_dir = project.join("scene");
    let mut files = Vec::new();
    collect_rml(&scene_dir, &mut files);
    for file in files {
        let text = fs::read_to_string(&file).map_err(|err| err.to_string())?;
        if let Some(updated) = replace_attr(&text, object, attribute, value) {
            fs::write(&file, updated).map_err(|err| err.to_string())?;
            return Ok(());
        }
    }
    Err(format!("no object named {object} with attribute {attribute}"))
}

fn replace_attr(text: &str, object: &str, attribute: &str, value: &str) -> Option<String> {
    let needle = format!("name=\"{object}\"");
    let name_at = text.find(&needle)?;
    let tag_start = text[..name_at].rfind('<')?;
    let tag_end = text[name_at..].find('>')? + name_at;
    let tag = &text[tag_start..=tag_end];
    let key = format!("{attribute}=\"");
    let updated_tag = if let Some(at) = tag.find(&key) {
        let start = at + key.len();
        let end = tag[start..].find('"')? + start;
        format!("{}{}{}", &tag[..start], value, &tag[end..])
    } else {
        let insert_at = tag.len() - if tag.ends_with("/>") { 2 } else { 1 };
        format!("{} {}=\"{}\"{}", &tag[..insert_at], attribute, value, &tag[insert_at..])
    };
    Some(format!("{}{}{}", &text[..tag_start], updated_tag, &text[tag_end + 1..]))
}

fn collect_rml(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rml(&path, out);
        } else if path.extension().and_then(|s| s.to_str()) == Some("rml") {
            out.push(path);
        }
    }
}

pub fn export_same(project: &Path, output: &Path) -> Result<usize, String> {
    let compiled = compile_project(project);
    if compiled.diagnostics.iter().any(|d| d.severity == riv_project::Severity::Error) {
        return Err("project failed verify".into());
    }
    let bytes = write_riv(&compiled.file);
    fs::write(output, &bytes).map_err(|err| err.to_string())?;
    Ok(bytes.len())
}

pub fn serve(project: &Path, port: u16) -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|err| err.to_string())?;
    eprintln!("preview http://127.0.0.1:{port}");
    for stream in listener.incoming() {
        let mut stream = stream.map_err(|err| err.to_string())?;
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf).unwrap_or(0);
        let request = String::from_utf8_lossy(&buf[..n]);
        let path = request
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .unwrap_or("/");
        if path == "/.preview.png" {
            let shot = project.join(".preview.png");
            if let Ok(bytes) = fs::read(&shot) {
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    bytes.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(&bytes);
                continue;
            }
        }
        let body = page(project, &request);
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(response.as_bytes());
    }
    Ok(())
}

fn page(project: &Path, request: &str) -> String {
    if let Some(query) = request.lines().next().and_then(|line| line.split_whitespace().nth(1)) {
        if let Some(query) = query.strip_prefix("/set?") {
            let mut object = String::new();
            let mut attribute = String::new();
            let mut value = String::new();
            for pair in query.split('&') {
                let mut parts = pair.splitn(2, '=');
                let key = parts.next().unwrap_or("");
                let val = parts.next().unwrap_or("");
                match key {
                    "object" => object = val.to_string(),
                    "attribute" => attribute = val.to_string(),
                    "value" => value = val.to_string(),
                    _ => {}
                }
            }
            let _ = set_property(project, &object, &attribute, &value);
        }
    }
    let tree = hierarchy(project).unwrap_or_else(|err| err);
    let shot = project.join(".preview.png");
    let compiled = compile_project(project);
    let mut image = String::new();
    if Player::runtime_linked() {
        let bytes = write_riv(&compiled.file);
        let manifest = riv_project::load_manifest(project).ok();
        let flags = manifest.as_ref().map(|manifest| HostFlags {
            enable_gpu_canvas: manifest.gpu.enable_gpu_canvas,
        });
        let artboard = manifest.map(|manifest| manifest.default_artboard);
        if let Ok(mut player) = Player::load_with_flags(
            &bytes,
            Some(project),
            artboard.as_deref(),
            flags.unwrap_or_default(),
        ) {
            if let Ok(frame) = player.screenshot(0.0, 400, 400, 1) {
                let _ = write_png(&shot, &frame);
                image = format!("<img alt=\"preview\" src=\"/.preview.png\" width=\"400\" height=\"400\">");
            }
        }
    }
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>Preview</title></head><body><h1>Preview</h1><p>Small edits only. No pen tool, graph editor, or state-machine canvas.</p>{image}<pre>{}</pre><form action=\"/set\"><input name=\"object\" placeholder=\"object\"><input name=\"attribute\" placeholder=\"attribute\"><input name=\"value\" placeholder=\"value\"><button>Save</button></form></body></html>",
        html_escape(&tree)
    )
}

fn html_escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
