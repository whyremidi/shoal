use crate::diagnostic::Diagnostic;
use std::fs;
use std::path::{Path, PathBuf};

pub struct LoadedAsset {
    pub name: String,
    pub kind: AssetKind,
    pub bytes: Vec<u8>,
    pub path: PathBuf,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AssetKind {
    Image,
    Font,
    Audio,
    Blob,
}

pub fn asset_kind(name: &str) -> Option<AssetKind> {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".png")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".webp")
    {
        Some(AssetKind::Image)
    } else if lower.ends_with(".ttf") || lower.ends_with(".otf") {
        Some(AssetKind::Font)
    } else {
        None
    }
}

pub fn read_asset(project: &Path, name: &str, diagnostics: &mut Vec<Diagnostic>) -> Option<LoadedAsset> {
    let path = if Path::new(name).is_absolute() {
        PathBuf::from(name)
    } else if project.join(name).exists() {
        project.join(name)
    } else {
        project.join("assets").join(name)
    };
    match fs::read(&path) {
        Ok(bytes) => Some(LoadedAsset {
            name: Path::new(name)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(name)
                .to_string(),
            kind: asset_kind(name).unwrap_or(AssetKind::Image),
            bytes,
            path,
        }),
        Err(err) => {
            diagnostics.push(Diagnostic::error(
                "asset.missing",
                path.display().to_string(),
                1,
                1,
                format!("cannot read asset {name}: {err}"),
            ));
            None
        }
    }
}

pub struct SvgShape {
    pub kind: SvgKind,
    pub fill: String,
}

pub enum SvgKind {
    Rect { x: f32, y: f32, w: f32, h: f32 },
    Ellipse { x: f32, y: f32, w: f32, h: f32 },
    Polygon { points: Vec<(f32, f32)> },
}

pub fn parse_svg(bytes: &[u8]) -> Result<Vec<SvgShape>, String> {
    let text = std::str::from_utf8(bytes).map_err(|err| err.to_string())?;
    let mut shapes = Vec::new();
    for tag in tags(text) {
        let fill = attr(&tag, "fill").unwrap_or_else(|| "FF3366FF".into());
        if tag.starts_with("rect") {
            shapes.push(SvgShape {
                kind: SvgKind::Rect {
                    x: num(&tag, "x", 0.0),
                    y: num(&tag, "y", 0.0),
                    w: num(&tag, "width", 0.0),
                    h: num(&tag, "height", 0.0),
                },
                fill,
            });
        } else if tag.starts_with("circle") {
            let r = num(&tag, "r", 0.0);
            shapes.push(SvgShape {
                kind: SvgKind::Ellipse {
                    x: num(&tag, "cx", 0.0) - r,
                    y: num(&tag, "cy", 0.0) - r,
                    w: r * 2.0,
                    h: r * 2.0,
                },
                fill,
            });
        } else if tag.starts_with("ellipse") {
            let rx = num(&tag, "rx", 0.0);
            let ry = num(&tag, "ry", 0.0);
            shapes.push(SvgShape {
                kind: SvgKind::Ellipse {
                    x: num(&tag, "cx", 0.0) - rx,
                    y: num(&tag, "cy", 0.0) - ry,
                    w: rx * 2.0,
                    h: ry * 2.0,
                },
                fill,
            });
        } else if tag.starts_with("polygon") || tag.starts_with("polyline") {
            let raw = attr(&tag, "points").unwrap_or_default();
            let mut points = Vec::new();
            let nums: Vec<f32> = raw
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter(|s| !s.is_empty())
                .filter_map(|s| s.parse().ok())
                .collect();
            for pair in nums.chunks(2) {
                if pair.len() == 2 {
                    points.push((pair[0], pair[1]));
                }
            }
            shapes.push(SvgShape {
                kind: SvgKind::Polygon { points },
                fill,
            });
        } else if tag.starts_with("path") {
            if let Some(points) = path_points(&attr(&tag, "d").unwrap_or_default()) {
                shapes.push(SvgShape {
                    kind: SvgKind::Polygon { points },
                    fill,
                });
            }
        }
    }
    if shapes.is_empty() {
        Err("svg has no rect, circle, ellipse, polygon, or straight path".into())
    } else {
        Ok(shapes)
    }
}

fn tags(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        rest = &rest[start + 1..];
        if rest.starts_with('/') || rest.starts_with('!') || rest.starts_with('?') {
            continue;
        }
        let end = rest.find('>').unwrap_or(rest.len());
        out.push(rest[..end].trim().to_string());
        rest = &rest[end.min(rest.len())..];
    }
    out
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let key = format!("{name}=\"");
    let start = tag.find(&key)? + key.len();
    let end = tag[start..].find('"')?;
    Some(tag[start..start + end].to_string())
}

fn num(tag: &str, name: &str, default: f32) -> f32 {
    attr(tag, name)
        .and_then(|v| v.trim_end_matches("px").parse().ok())
        .unwrap_or(default)
}

fn path_points(d: &str) -> Option<Vec<(f32, f32)>> {
    let mut points = Vec::new();
    let mut nums = Vec::new();
    let mut cur = String::new();
    for ch in d.chars() {
        if ch.is_ascii_alphabetic() {
            if !cur.is_empty() {
                nums.push(cur.parse::<f32>().ok()?);
                cur.clear();
            }
        } else if ch == ',' || ch.is_whitespace() {
            if !cur.is_empty() {
                nums.push(cur.parse::<f32>().ok()?);
                cur.clear();
            }
        } else {
            cur.push(ch);
        }
    }
    if !cur.is_empty() {
        nums.push(cur.parse().ok()?);
    }
    for pair in nums.chunks(2) {
        if pair.len() == 2 {
            points.push((pair[0], pair[1]));
        }
    }
    if points.len() >= 2 {
        Some(points)
    } else {
        None
    }
}

pub struct PsdLayer {
    pub name: String,
    pub png: Vec<u8>,
    pub x: f32,
    pub y: f32,
}

pub fn parse_psd(bytes: &[u8]) -> Result<Vec<PsdLayer>, String> {
    if bytes.len() < 26 || &bytes[0..4] != b"8BPS" {
        return Err("not a PSD file".into());
    }
    let channels = u16::from_be_bytes([bytes[12], bytes[13]]);
    let height = u32::from_be_bytes(bytes[14..18].try_into().unwrap());
    let width = u32::from_be_bytes(bytes[18..22].try_into().unwrap());
    let depth = u16::from_be_bytes([bytes[22], bytes[23]]);
    let mode = u16::from_be_bytes([bytes[24], bytes[25]]);
    if depth != 8 || mode != 3 || channels < 3 {
        return Err("PSD import supports 8-bit RGB files".into());
    }
    let mut at = 26usize;
    at = skip_section(bytes, at)?;
    at = skip_section(bytes, at)?;
    if at + 4 > bytes.len() {
        return Err("PSD layer section is missing".into());
    }
    let layer_section = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    at += 4;
    let section_end = at + layer_section;
    if layer_section == 0 || at + 4 > bytes.len() {
        return composite_layer(bytes, width, height, channels);
    }
    let layer_info = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    at += 4;
    if layer_info == 0 {
        return composite_layer(bytes, width, height, channels);
    }
    let count = i16::from_be_bytes([bytes[at], bytes[at + 1]]).unsigned_abs() as usize;
    at += 2;
    let mut records = Vec::new();
    for _ in 0..count {
        if at + 18 > bytes.len() {
            return Err("PSD layer record is truncated".into());
        }
        let top = i32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        let left = i32::from_be_bytes(bytes[at + 4..at + 8].try_into().unwrap());
        let bottom = i32::from_be_bytes(bytes[at + 8..at + 12].try_into().unwrap());
        let right = i32::from_be_bytes(bytes[at + 12..at + 16].try_into().unwrap());
        let channel_count = u16::from_be_bytes([bytes[at + 16], bytes[at + 17]]) as usize;
        at += 18;
        let mut channel_lens = Vec::new();
        for _ in 0..channel_count {
            let id = i16::from_be_bytes([bytes[at], bytes[at + 1]]);
            let len = u32::from_be_bytes(bytes[at + 2..at + 6].try_into().unwrap()) as usize;
            channel_lens.push((id, len));
            at += 6;
        }
        at += 12; // blend signature, key, opacity, clipping, flags, filler
        let extra = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        at += 4;
        let extra_end = at + extra;
        let name = layer_name(&bytes[at..extra_end.min(bytes.len())]);
        at = extra_end;
        records.push((name, left, top, right, bottom, channel_lens));
    }
    let mut layers = Vec::new();
    for (name, left, top, right, bottom, channel_lens) in records {
        let w = (right - left).max(0) as u32;
        let h = (bottom - top).max(0) as u32;
        let mut planes: Vec<(i16, Vec<u8>)> = Vec::new();
        for (id, len) in channel_lens {
            if at + len > bytes.len() {
                return Err("PSD channel data is truncated".into());
            }
            let plane = decode_channel(&bytes[at..at + len], w, h)?;
            at += len;
            planes.push((id, plane));
        }
        if w == 0 || h == 0 {
            continue;
        }
        let png = rgba_png(w, h, &planes)?;
        layers.push(PsdLayer {
            name,
            png,
            x: left as f32,
            y: top as f32,
        });
    }
    let _ = section_end;
    if layers.is_empty() {
        composite_layer(bytes, width, height, channels)
    } else {
        Ok(layers)
    }
}

fn composite_layer(bytes: &[u8], width: u32, height: u32, channels: u16) -> Result<Vec<PsdLayer>, String> {
    let _ = (bytes, width, height, channels);
    Err("PSD has no readable layers".into())
}

fn skip_section(bytes: &[u8], at: usize) -> Result<usize, String> {
    if at + 4 > bytes.len() {
        return Err("PSD section is truncated".into());
    }
    let len = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    Ok(at + 4 + len)
}

fn layer_name(extra: &[u8]) -> String {
    // Skip mask and blending ranges, then Pascal name.
    if extra.len() < 8 {
        return "Layer".into();
    }
    let mask = u32::from_be_bytes(extra[0..4].try_into().unwrap()) as usize;
    let mut at = 4 + mask;
    if at + 4 > extra.len() {
        return "Layer".into();
    }
    let blend = u32::from_be_bytes(extra[at..at + 4].try_into().unwrap()) as usize;
    at += 4 + blend;
    if at >= extra.len() {
        return "Layer".into();
    }
    let len = extra[at] as usize;
    let start = at + 1;
    let end = (start + len).min(extra.len());
    String::from_utf8_lossy(&extra[start..end]).trim().to_string()
}

fn decode_channel(data: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    if data.len() < 2 {
        return Err("PSD channel is empty".into());
    }
    let compression = u16::from_be_bytes([data[0], data[1]]);
    let payload = &data[2..];
    let expected = (width * height) as usize;
    match compression {
        0 => {
            if payload.len() < expected {
                return Err("PSD raw channel is short".into());
            }
            Ok(payload[..expected].to_vec())
        }
        1 => decode_packbits(payload, width, height),
        other => Err(format!("PSD compression {other} is not supported")),
    }
}

fn decode_packbits(data: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let mut at = 0usize;
    let mut counts = Vec::new();
    for _ in 0..height {
        if at + 2 > data.len() {
            return Err("PSD RLE row table is truncated".into());
        }
        counts.push(u16::from_be_bytes([data[at], data[at + 1]]) as usize);
        at += 2;
    }
    let mut out = Vec::with_capacity((width * height) as usize);
    for count in counts {
        let end = at + count;
        if end > data.len() {
            return Err("PSD RLE row is truncated".into());
        }
        let row = unpack_bits(&data[at..end], width as usize)?;
        out.extend(row);
        at = end;
    }
    Ok(out)
}

fn unpack_bits(data: &[u8], width: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(width);
    let mut at = 0usize;
    while out.len() < width && at < data.len() {
        let header = data[at] as i8;
        at += 1;
        if header >= 0 {
            let n = header as usize + 1;
            if at + n > data.len() {
                return Err("PSD RLE literal is truncated".into());
            }
            out.extend_from_slice(&data[at..at + n]);
            at += n;
        } else if header != -128 {
            let n = (-header) as usize + 1;
            if at >= data.len() {
                return Err("PSD RLE repeat is truncated".into());
            }
            out.extend(std::iter::repeat(data[at]).take(n));
            at += 1;
        }
    }
    out.truncate(width);
    if out.len() < width {
        out.resize(width, 0);
    }
    Ok(out)
}

fn rgba_png(width: u32, height: u32, planes: &[(i16, Vec<u8>)]) -> Result<Vec<u8>, String> {
    let plane = |id: i16| planes.iter().find(|(pid, _)| *pid == id).map(|(_, p)| p.as_slice());
    let r = plane(0).ok_or("PSD layer has no red channel")?;
    let g = plane(1).ok_or("PSD layer has no green channel")?;
    let b = plane(2).ok_or("PSD layer has no blue channel")?;
    let a = plane(-1);
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    for i in 0..(width * height) as usize {
        rgba[i * 4] = *r.get(i).unwrap_or(&0);
        rgba[i * 4 + 1] = *g.get(i).unwrap_or(&0);
        rgba[i * 4 + 2] = *b.get(i).unwrap_or(&0);
        rgba[i * 4 + 3] = a.and_then(|p| p.get(i).copied()).unwrap_or(255);
    }
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|err| err.to_string())?;
        writer.write_image_data(&rgba).map_err(|err| err.to_string())?;
    }
    Ok(png)
}

pub fn outline_text(font: &[u8], text: &str, size: f32) -> Result<Vec<Vec<(f32, f32)>>, String> {
    let face = ttf_parser::Face::parse(font, 0).map_err(|err| err.to_string())?;
    let scale = size / face.units_per_em() as f32;
    let mut x = 0.0f32;
    let mut contours = Vec::new();
    for ch in text.chars() {
        let Some(gid) = face.glyph_index(ch) else {
            continue;
        };
        let mut builder = Outline { contours: Vec::new(), current: Vec::new(), scale, dx: x };
        face.outline_glyph(gid, &mut builder);
        builder.finish();
        contours.extend(builder.contours);
        x += face.glyph_hor_advance(gid).unwrap_or(0) as f32 * scale;
    }
    Ok(contours)
}

struct Outline {
    contours: Vec<Vec<(f32, f32)>>,
    current: Vec<(f32, f32)>,
    scale: f32,
    dx: f32,
}

impl Outline {
    fn finish(&mut self) {
        if self.current.len() >= 2 {
            self.contours.push(std::mem::take(&mut self.current));
        } else {
            self.current.clear();
        }
    }
}

impl ttf_parser::OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.finish();
        self.current.push((self.dx + x * self.scale, -y * self.scale));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.current.push((self.dx + x * self.scale, -y * self.scale));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (x0, y0) = self.current.last().copied().unwrap_or((self.dx, 0.0));
        let cx = self.dx + x1 * self.scale;
        let cy = -y1 * self.scale;
        let x = self.dx + x * self.scale;
        let y = -y * self.scale;
        for step in 1..=4 {
            let t = step as f32 / 4.0;
            let u = 1.0 - t;
            self.current.push((
                u * u * x0 + 2.0 * u * t * cx + t * t * x,
                u * u * y0 + 2.0 * u * t * cy + t * t * y,
            ));
        }
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (x0, y0) = self.current.last().copied().unwrap_or((self.dx, 0.0));
        for step in 1..=4 {
            let t = step as f32 / 4.0;
            let u = 1.0 - t;
            let px = u * u * u * x0
                + 3.0 * u * u * t * (self.dx + x1 * self.scale)
                + 3.0 * u * t * t * (self.dx + x2 * self.scale)
                + t * t * t * (self.dx + x * self.scale);
            let py = u * u * u * y0
                + 3.0 * u * u * t * (-y1 * self.scale)
                + 3.0 * u * t * t * (-y2 * self.scale)
                + t * t * t * (-y * self.scale);
            self.current.push((px, py));
        }
    }
    fn close(&mut self) {
        self.finish();
    }
}
