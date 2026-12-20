//! Android input and looper bindings.

use core::ffi::{c_int, c_void};

#[link(name = "android")]
unsafe extern "C" {
    pub(super) fn ALooper_forThread() -> *mut c_void;
    pub(super) fn AInputQueue_attachLooper(
        q: *mut c_void,
        looper: *mut c_void,
        ident: c_int,
        callback: unsafe extern "C" fn(c_int, c_int, *mut c_void) -> c_int,
        data: *mut c_void,
    );
    pub(super) fn AInputQueue_detachLooper(q: *mut c_void);
    pub(super) fn AInputQueue_getEvent(q: *mut c_void, event: *mut *mut c_void) -> i32;
    pub(super) fn AInputQueue_preDispatchEvent(q: *mut c_void, event: *mut c_void) -> i32;
    pub(super) fn AInputQueue_finishEvent(q: *mut c_void, event: *mut c_void, handled: c_int);
}

pub(super) const MOTION: i32 = 2;
pub(super) const TOUCHSCREEN: i32 = 0x1002;
pub(super) const DOWN: i32 = 0;
pub(super) const UP: i32 = 1;
pub(super) const MOVE: i32 = 2;
pub(super) const CANCEL: i32 = 3;
pub(super) const POINTER_DOWN: i32 = 5;
pub(super) const POINTER_UP: i32 = 6;

unsafe extern "C" {
    pub(super) fn AMotionEvent_getPointerCount(event: *const c_void) -> usize;
    pub(super) fn AMotionEvent_getPointerId(event: *const c_void, index: usize) -> i32;
    pub(super) fn AMotionEvent_getPressure(event: *const c_void, index: usize) -> f32;
    pub(super) fn AMotionEvent_getFlags(event: *const c_void) -> i32;
    pub(super) fn AInputEvent_getType(event: *const c_void) -> i32;
    pub(super) fn AInputEvent_getSource(event: *const c_void) -> i32;
    pub(super) fn AMotionEvent_getAction(event: *const c_void) -> i32;
    pub(super) fn AMotionEvent_getX(event: *const c_void, index: usize) -> f32;
    pub(super) fn AMotionEvent_getY(event: *const c_void, index: usize) -> f32;
}
