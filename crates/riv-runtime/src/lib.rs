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
    fn rive_stack_last_error() -> *const c_char;
}

#[derive(Debug)]
pub struct RuntimeError {
    pub message: String,
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for RuntimeError {}

pub fn runtime_available() -> bool {
    unsafe { rive_stack_runtime_available() == 1 }
}

pub struct NativePlayer {
    raw: *mut RawPlayer,
}

unsafe impl Send for NativePlayer {}

impl NativePlayer {
    pub fn load(bytes: &[u8]) -> Result<Self, RuntimeError> {
        if !runtime_available() {
            return Err(RuntimeError {
                message: last_error_or("MIT runtime is not linked"),
            });
        }
        let mut err = vec![0u8; 512];
        let raw = unsafe {
            rive_stack_load(
                bytes.as_ptr(),
                bytes.len(),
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

    pub fn draw_rgba(
        &mut self,
        width: u32,
        height: u32,
        seed: u32,
        time: f32,
    ) -> Result<Vec<u8>, RuntimeError> {
        let len = rgba_buffer_len(width, height)?;
        let mut pixels = vec![0u8; len];
        let mut err = vec![0u8; 512];
        let ok = unsafe {
            rive_stack_draw_rgba(
                self.raw,
                width,
                height,
                seed,
                time,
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
