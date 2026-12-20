//! Native window bindings from android/native_window.h.

use core::ffi::c_void;

#[repr(C)]
pub(super) struct Buffer {
    pub width: i32,
    pub height: i32,
    pub stride: i32,
    pub format: i32,
    pub bits: *mut c_void,
    _reserved: [u32; 6],
}

pub(super) const RGBA_8888: i32 = 1;
pub(super) const RGBX_8888: i32 = 2;

#[link(name = "android")]
unsafe extern "C" {
    pub(super) fn ANativeWindow_setBuffersGeometry(w: *mut c_void, x: i32, y: i32, fmt: i32)
    -> i32;
    pub(super) fn ANativeWindow_lock(w: *mut c_void, buf: *mut Buffer, dirty: *mut c_void) -> i32;
    pub(super) fn ANativeWindow_unlockAndPost(w: *mut c_void) -> i32;
}
