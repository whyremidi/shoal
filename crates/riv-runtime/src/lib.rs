//! The only crate allowed to contain unsafe FFI to the MIT runtime.

use std::ffi::CStr;
use std::os::raw::{c_char, c_int};
use std::ptr;

#[repr(C)]
struct RawPlayer {
    _private: [u8; 0],
}

extern "C" {
    fn rive_stack_runtime_available() -> c_int;
    fn rive_stack_load(
        bytes: *const u8,
        len: usize,
        err: *mut c_char,
        err_len: usize,
    ) -> *mut RawPlayer;
    fn rive_stack_load_with_assets(
        bytes: *const u8,
        len: usize,
        asset_dir: *const c_char,
        allow_gpu_canvas: c_int,
        err: *mut c_char,
        err_len: usize,
    ) -> *mut RawPlayer;
    fn rive_stack_gpu_canvas(player: *const RawPlayer) -> c_int;
    fn rive_stack_select_artboard(player: *mut RawPlayer, name: *const c_char) -> c_int;
    fn rive_stack_hit_name(player: *const RawPlayer, out: *mut c_char, out_len: usize) -> c_int;
    fn rive_stack_free(player: *mut RawPlayer);
    fn rive_stack_artboard_count(player: *const RawPlayer) -> usize;
    fn rive_stack_artboard_name(
        player: *const RawPlayer,
        index: usize,
        out: *mut c_char,
        out_len: usize,
    ) -> c_int;
    fn rive_stack_artboard_size(player: *const RawPlayer, width: *mut f32, height: *mut f32) -> c_int;
    fn rive_stack_advance(player: *mut RawPlayer, seconds: f32) -> c_int;
    fn rive_stack_seek(player: *mut RawPlayer, seconds: f32) -> c_int;
    fn rive_stack_apply_animation(player: *mut RawPlayer, name: *const c_char, seconds: f32) -> c_int;
    fn rive_stack_pointer(player: *mut RawPlayer, action: c_int, x: f32, y: f32) -> c_int;
    fn rive_stack_key(player: *mut RawPlayer, key: c_int, modifiers: c_int, pressed: c_int) -> c_int;
    fn rive_stack_gamepad_connect(player: *mut RawPlayer, device: c_int) -> c_int;
    fn rive_stack_gamepad_change(
        player: *mut RawPlayer,
        device: c_int,
        kind: c_int,
        index: c_int,
        value: f32,
    ) -> c_int;
    fn rive_stack_gamepad_disconnect(player: *mut RawPlayer, device: c_int) -> c_int;
    fn rive_stack_advance_scene(player: *mut RawPlayer, seconds: f32) -> c_int;
    fn rive_stack_event_count(player: *mut RawPlayer) -> c_int;
    fn rive_stack_event_name(
        player: *mut RawPlayer,
        index: c_int,
        out: *mut c_char,
        out_len: usize,
    ) -> c_int;
    fn rive_stack_render_audio(
        player: *mut RawPlayer,
        animation: *const c_char,
        time: f32,
        duration: f32,
        sample_rate: u32,
        samples: *mut f32,
        max_frames: u32,
        out_frames: *mut u32,
        out_channels: *mut u32,
        out_rate: *mut u32,
        out_duration: *mut f32,
        err: *mut c_char,
        err_len: usize,
    ) -> c_int;
    fn rive_stack_draw_rgba(
        player: *mut RawPlayer,
        width: u32,
        height: u32,
        seed: u32,
        time: f32,
        pixels: *mut u8,
        err: *mut c_char,
        err_len: usize,
    ) -> c_int;
    fn rive_stack_draw_rgba_fit(
        player: *mut RawPlayer,
        width: u32,
        height: u32,
        seed: u32,
        time: f32,
        fit: u32,
        pixels: *mut u8,
        err: *mut c_char,
        err_len: usize,
    ) -> c_int;
    fn rive_stack_last_error() -> *const c_char;
    fn rive_stack_bind_instance(
        player: *mut RawPlayer,
        instance: *const c_char,
        err: *mut c_char,
        err_len: usize,
    ) -> c_int;
    fn rive_stack_data_dump(
        player: *mut RawPlayer,
        time: f32,
        err: *mut c_char,
        err_len: usize,
    ) -> c_int;
    fn rive_stack_data_set(
        player: *mut RawPlayer,
        path: *const c_char,
        value: *const c_char,
        err: *mut c_char,
        err_len: usize,
    ) -> c_int;
    fn rive_stack_data_fire(
        player: *mut RawPlayer,
        path: *const c_char,
        err: *mut c_char,
        err_len: usize,
    ) -> c_int;
    fn rive_stack_semantics(
        player: *mut RawPlayer,
        time: f32,
        err: *mut c_char,
        err_len: usize,
    ) -> c_int;
    fn rive_stack_json_len(player: *mut RawPlayer) -> usize;
    fn rive_stack_json_copy(player: *mut RawPlayer, out: *mut c_char, out_len: usize) -> c_int;
    fn rive_stack_touch(player: *mut RawPlayer, action: c_int, id: c_int, x: f32, y: f32) -> c_int;
    fn rive_stack_semantic_action(player: *mut RawPlayer, action: c_int, id: u32) -> c_int;
    fn rive_stack_semantic_focus(player: *mut RawPlayer, id: u32) -> c_int;
    fn rive_stack_semantic_clear(player: *mut RawPlayer) -> c_int;
}

#[derive(Debug)]
pub struct RuntimeError {
    pub message: String,
}

#[derive(Clone, Debug)]
pub struct AudioCapture {
    pub sample_rate: u32,
    pub channels: u32,
    pub frames: u32,
    pub duration: f32,
    pub samples: Vec<f32>,
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for RuntimeError {}

/// How a loaded file relates to GPU Canvas, the offscreen GPU features.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuCanvas {
    NotNeeded,
    On,
    /// The file needs it and the caller did not allow it.
    Disabled,
    /// The file needs it and this host has no GPU render context.
    NoDevice,
}

pub fn runtime_available() -> bool {
    unsafe { rive_stack_runtime_available() == 1 }
}

pub struct NativePlayer {
    raw: *mut RawPlayer,
}

unsafe impl Send for NativePlayer {}

impl NativePlayer {
    pub fn load(bytes: &[u8]) -> Result<Self, RuntimeError> {
        Self::load_with_assets(bytes, None, true)
    }

    pub fn load_with_assets(
        bytes: &[u8],
        asset_dir: Option<&str>,
        allow_gpu_canvas: bool,
    ) -> Result<Self, RuntimeError> {
        if !runtime_available() {
            return Err(RuntimeError {
                message: last_error_or("MIT runtime is not linked"),
            });
        }
        let mut err = vec![0u8; 512];
        let dir = std::ffi::CString::new(asset_dir.unwrap_or("")).unwrap_or_default();
        let raw = unsafe {
            rive_stack_load_with_assets(
                bytes.as_ptr(),
                bytes.len(),
                dir.as_ptr(),
                c_int::from(allow_gpu_canvas),
                err.as_mut_ptr() as *mut c_char,
                err.len(),
            )
        };
        if raw.is_null() {
            return Err(RuntimeError {
                message: c_buf_to_string(&err),
            });
        }
        Ok(Self { raw })
    }

    pub fn gpu_canvas(&self) -> GpuCanvas {
        match unsafe { rive_stack_gpu_canvas(self.raw) } {
            1 => GpuCanvas::On,
            2 => GpuCanvas::Disabled,
            3 => GpuCanvas::NoDevice,
            _ => GpuCanvas::NotNeeded,
        }
    }

    pub fn select_artboard(&mut self, name: &str) -> Result<(), RuntimeError> {
        let c_name = std::ffi::CString::new(name).unwrap_or_default();
        let ok = unsafe { rive_stack_select_artboard(self.raw, c_name.as_ptr()) };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: format!("artboard {name} was not found"),
            })
        }
    }

    pub fn hit_name(&self) -> String {
        let mut buf = vec![0u8; 256];
        let ok = unsafe {
            rive_stack_hit_name(self.raw, buf.as_mut_ptr() as *mut c_char, buf.len())
        };
        if ok == 1 {
            c_buf_to_string(&buf)
        } else {
            String::new()
        }
    }

    pub fn artboard_count(&self) -> usize {
        unsafe { rive_stack_artboard_count(self.raw) }
    }

    pub fn artboard_name(&self, index: usize) -> Option<String> {
        let mut buf = vec![0u8; 256];
        let ok = unsafe {
            rive_stack_artboard_name(
                self.raw,
                index,
                buf.as_mut_ptr() as *mut c_char,
                buf.len(),
            )
        };
        if ok == 1 {
            Some(c_buf_to_string(&buf))
        } else {
            None
        }
    }

    pub fn artboard_size(&self) -> Result<(f32, f32), RuntimeError> {
        let mut w = 0.0f32;
        let mut h = 0.0f32;
        let ok = unsafe { rive_stack_artboard_size(self.raw, &mut w, &mut h) };
        if ok == 1 {
            Ok((w, h))
        } else {
            Err(RuntimeError {
                message: last_error_or("artboard size unavailable"),
            })
        }
    }

    pub fn advance(&mut self, seconds: f32) -> Result<(), RuntimeError> {
        let ok = unsafe { rive_stack_advance(self.raw, seconds) };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: last_error_or("advance failed"),
            })
        }
    }

    pub fn seek(&mut self, seconds: f32) -> Result<(), RuntimeError> {
        let ok = unsafe { rive_stack_seek(self.raw, seconds) };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: last_error_or("seek failed"),
            })
        }
    }

    pub fn apply_animation(&mut self, name: Option<&str>, seconds: f32) -> Result<(), RuntimeError> {
        let c_name = std::ffi::CString::new(name.unwrap_or("")).unwrap_or_default();
        let ok = unsafe { rive_stack_apply_animation(self.raw, c_name.as_ptr(), seconds) };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: last_error_or("animation was not found"),
            })
        }
    }

    pub fn pointer(&mut self, action: i32, x: f32, y: f32) -> Result<bool, RuntimeError> {
        let ok = unsafe { rive_stack_pointer(self.raw, action, x, y) };
        if ok == 0 {
            Err(RuntimeError {
                message: last_error_or("pointer failed"),
            })
        } else {
            Ok(ok == 2)
        }
    }

    pub fn key(&mut self, key: i32, modifiers: i32, pressed: bool) -> Result<(), RuntimeError> {
        let ok = unsafe { rive_stack_key(self.raw, key, modifiers, i32::from(pressed)) };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: last_error_or("key input failed"),
            })
        }
    }

    pub fn gamepad_connect(&mut self, device: i32) -> Result<(), RuntimeError> {
        let ok = unsafe { rive_stack_gamepad_connect(self.raw, device) };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: last_error_or("gamepad connect failed"),
            })
        }
    }

    pub fn gamepad_change(
        &mut self,
        device: i32,
        kind: i32,
        index: i32,
        value: f32,
    ) -> Result<(), RuntimeError> {
        let ok = unsafe { rive_stack_gamepad_change(self.raw, device, kind, index, value) };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: last_error_or("gamepad input failed"),
            })
        }
    }

    pub fn gamepad_disconnect(&mut self, device: i32) -> Result<(), RuntimeError> {
        let ok = unsafe { rive_stack_gamepad_disconnect(self.raw, device) };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: last_error_or("gamepad disconnect failed"),
            })
        }
    }

    pub fn advance_scene(&mut self, seconds: f32) -> Result<(), RuntimeError> {
        let ok = unsafe { rive_stack_advance_scene(self.raw, seconds) };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: last_error_or("scene advance failed"),
            })
        }
    }

    pub fn events(&mut self) -> Vec<String> {
        let count = unsafe { rive_stack_event_count(self.raw) }.max(0) as usize;
        let mut names = Vec::with_capacity(count);
        for index in 0..count {
            let mut buf = vec![0u8; 256];
            let ok = unsafe {
                rive_stack_event_name(
                    self.raw,
                    index as c_int,
                    buf.as_mut_ptr() as *mut c_char,
                    buf.len(),
                )
            };
            if ok == 1 {
                names.push(c_buf_to_string(&buf));
            }
        }
        names
    }

    pub fn render_audio(
        &mut self,
        animation: Option<&str>,
        time: f32,
        duration: Option<f32>,
        sample_rate: u32,
    ) -> Result<AudioCapture, RuntimeError> {
        let rate = if sample_rate == 0 { 48_000 } else { sample_rate };
        let capture_hint = duration.unwrap_or(1.0).max(0.0);
        let max_frames = ((capture_hint * rate as f32).ceil() as u32).saturating_add(rate);
        let max_channels = 2u32;
        let mut samples = vec![0f32; (max_frames as usize).saturating_mul(max_channels as usize)];
        let mut frames = 0u32;
        let mut channels = 0u32;
        let mut out_rate = 0u32;
        let mut out_duration = 0f32;
        let mut err = vec![0u8; 512];
        let c_animation = std::ffi::CString::new(animation.unwrap_or("")).unwrap_or_default();
        let ok = unsafe {
            rive_stack_render_audio(
                self.raw,
                c_animation.as_ptr(),
                time,
                duration.unwrap_or(-1.0),
                rate,
                samples.as_mut_ptr(),
                max_frames,
                &mut frames,
                &mut channels,
                &mut out_rate,
                &mut out_duration,
                err.as_mut_ptr() as *mut c_char,
                err.len(),
            )
        };
        if ok != 1 {
            return Err(RuntimeError {
                message: c_buf_to_string(&err),
            });
        }
        let count = (frames as usize).saturating_mul(channels.max(1) as usize);
        samples.truncate(count);
        Ok(AudioCapture {
            sample_rate: out_rate,
            channels,
            frames,
            duration: out_duration,
            samples,
        })
    }

    pub fn draw_rgba(
        &mut self,
        width: u32,
        height: u32,
        seed: u32,
        time: f32,
    ) -> Result<Vec<u8>, RuntimeError> {
        self.draw_rgba_fit(width, height, seed, time, 1)
    }

    pub fn draw_rgba_fit(
        &mut self,
        width: u32,
        height: u32,
        seed: u32,
        time: f32,
        fit: u32,
    ) -> Result<Vec<u8>, RuntimeError> {
        let len = rgba_buffer_len(width, height)?;
        let mut pixels = vec![0u8; len];
        let mut err = vec![0u8; 512];
        let ok = unsafe {
            rive_stack_draw_rgba_fit(
                self.raw,
                width,
                height,
                seed,
                time,
                fit,
                pixels.as_mut_ptr(),
                err.as_mut_ptr() as *mut c_char,
                err.len(),
            )
        };
        if ok == 1 {
            Ok(pixels)
        } else {
            Err(RuntimeError {
                message: c_buf_to_string(&err),
            })
        }
    }

    fn json_payload(&mut self) -> Result<String, RuntimeError> {
        let len = unsafe { rive_stack_json_len(self.raw) };
        let mut buf = vec![0u8; len.saturating_add(1)];
        let ok = unsafe {
            rive_stack_json_copy(self.raw, buf.as_mut_ptr() as *mut c_char, buf.len())
        };
        if ok == 1 {
            Ok(c_buf_to_string(&buf))
        } else {
            Err(RuntimeError {
                message: last_error_or("json payload unavailable"),
            })
        }
    }

    pub fn bind_instance(&mut self, instance: Option<&str>) -> Result<(), RuntimeError> {
        let c_instance = std::ffi::CString::new(instance.unwrap_or("")).unwrap_or_default();
        let mut err = vec![0u8; 512];
        let ok = unsafe {
            rive_stack_bind_instance(
                self.raw,
                c_instance.as_ptr(),
                err.as_mut_ptr() as *mut c_char,
                err.len(),
            )
        };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: c_buf_to_string(&err),
            })
        }
    }

    pub fn data_dump(&mut self, time: f32) -> Result<String, RuntimeError> {
        let mut err = vec![0u8; 512];
        let ok = unsafe {
            rive_stack_data_dump(self.raw, time, err.as_mut_ptr() as *mut c_char, err.len())
        };
        if ok == 1 {
            self.json_payload()
        } else {
            Err(RuntimeError {
                message: c_buf_to_string(&err),
            })
        }
    }

    pub fn data_set(&mut self, path: &str, value: &str) -> Result<(), RuntimeError> {
        let c_path = std::ffi::CString::new(path).unwrap_or_default();
        let c_value = std::ffi::CString::new(value).unwrap_or_default();
        let mut err = vec![0u8; 512];
        let ok = unsafe {
            rive_stack_data_set(
                self.raw,
                c_path.as_ptr(),
                c_value.as_ptr(),
                err.as_mut_ptr() as *mut c_char,
                err.len(),
            )
        };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: c_buf_to_string(&err),
            })
        }
    }

    pub fn data_fire(&mut self, path: &str) -> Result<(), RuntimeError> {
        let c_path = std::ffi::CString::new(path).unwrap_or_default();
        let mut err = vec![0u8; 512];
        let ok = unsafe {
            rive_stack_data_fire(
                self.raw,
                c_path.as_ptr(),
                err.as_mut_ptr() as *mut c_char,
                err.len(),
            )
        };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: c_buf_to_string(&err),
            })
        }
    }

    pub fn semantics(&mut self, time: f32) -> Result<String, RuntimeError> {
        let mut err = vec![0u8; 512];
        let ok = unsafe {
            rive_stack_semantics(self.raw, time, err.as_mut_ptr() as *mut c_char, err.len())
        };
        if ok == 1 {
            self.json_payload()
        } else {
            Err(RuntimeError {
                message: c_buf_to_string(&err),
            })
        }
    }

    pub fn touch(&mut self, action: i32, id: i32, x: f32, y: f32) -> Result<bool, RuntimeError> {
        let ok = unsafe { rive_stack_touch(self.raw, action, id, x, y) };
        if ok == 0 {
            Err(RuntimeError {
                message: last_error_or("touch failed"),
            })
        } else {
            Ok(ok == 2)
        }
    }

    pub fn semantic_action(&mut self, action: i32, id: u32) -> Result<(), RuntimeError> {
        let ok = unsafe { rive_stack_semantic_action(self.raw, action, id) };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: last_error_or("semantic action failed"),
            })
        }
    }

    pub fn semantic_focus(&mut self, id: u32) -> Result<(), RuntimeError> {
        let ok = unsafe { rive_stack_semantic_focus(self.raw, id) };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: last_error_or("semantic focus failed"),
            })
        }
    }

    pub fn semantic_clear(&mut self) -> Result<(), RuntimeError> {
        let ok = unsafe { rive_stack_semantic_clear(self.raw) };
        if ok == 1 {
            Ok(())
        } else {
            Err(RuntimeError {
                message: last_error_or("semantic clear failed"),
            })
        }
    }
}

impl Drop for NativePlayer {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe { rive_stack_free(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}

/// Largest screenshot edge accepted by the player host.
pub const MAX_SCREENSHOT_EDGE: u32 = 8192;

pub fn rgba_buffer_len(width: u32, height: u32) -> Result<usize, RuntimeError> {
    if width == 0 || height == 0 {
        return Err(RuntimeError {
            message: "screenshot width and height must be greater than 0".into(),
        });
    }
    if width > MAX_SCREENSHOT_EDGE || height > MAX_SCREENSHOT_EDGE {
        return Err(RuntimeError {
            message: format!(
                "screenshot size {width}x{height} exceeds the {MAX_SCREENSHOT_EDGE} pixel limit"
            ),
        });
    }
    (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| RuntimeError {
            message: format!("screenshot size {width}x{height} is too large"),
        })
}

fn last_error_or(fallback: &str) -> String {
    unsafe {
        let ptr = rive_stack_last_error();
        if ptr.is_null() {
            fallback.to_string()
        } else {
            CStr::from_ptr(ptr).to_string_lossy().into_owned()
        }
    }
}

fn c_buf_to_string(buf: &[u8]) -> String {
    let end = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..end]).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extreme_screenshot_size_is_an_error() {
        let overflow = rgba_buffer_len(u32::MAX, u32::MAX).unwrap_err();
        assert!(overflow.message.contains("exceeds") || overflow.message.contains("too large"));
        let huge = rgba_buffer_len(u32::MAX, 2).unwrap_err();
        assert!(huge.message.contains("exceeds") || huge.message.contains("too large"));
        assert_eq!(rgba_buffer_len(64, 64).unwrap(), 64 * 64 * 4);
    }
}
