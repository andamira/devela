//! Prefixes of the NDK structures used by this example.

use core::ffi::{c_int, c_void};

type Life = unsafe extern "C" fn(*mut Activity);
type Resource = unsafe extern "C" fn(*mut Activity, *mut c_void);

// android/native_activity.h. Android owns both structures and their trailing fields.
#[repr(C)]
pub struct Activity {
    pub callbacks: *mut Callbacks,
    _vm: *mut c_void,
    _env: *mut c_void,
    _clazz: *mut c_void,
    _internal: *const u8,
    _external: *const u8,
    _sdk: i32,
    pub instance: *mut c_void,
}

#[repr(C)]
pub struct Callbacks {
    pub start: Option<Life>,
    pub resume: Option<Life>,
    pub save: Option<unsafe extern "C" fn(*mut Activity, *mut usize) -> *mut c_void>,
    pub pause: Option<Life>,
    pub stop: Option<Life>,
    pub destroy: Option<Life>,
    _focus: Option<unsafe extern "C" fn(*mut Activity, c_int)>,
    pub created: Option<Resource>,
    pub resized: Option<Resource>,
    pub redraw: Option<Resource>,
    pub destroyed: Option<Resource>,
    pub input_created: Option<Resource>,
    pub input_destroyed: Option<Resource>,
}

#[link(name = "android")]
unsafe extern "C" {
    pub fn ALooper_forThread() -> *mut c_void;
    pub fn AInputQueue_attachLooper(
        q: *mut c_void,
        looper: *mut c_void,
        ident: c_int,
        callback: unsafe extern "C" fn(c_int, c_int, *mut c_void) -> c_int,
        data: *mut c_void,
    );
    pub fn AInputQueue_detachLooper(q: *mut c_void);
    pub fn AInputQueue_getEvent(q: *mut c_void, event: *mut *mut c_void) -> i32;
    pub fn AInputQueue_preDispatchEvent(q: *mut c_void, event: *mut c_void) -> i32;
    pub fn AInputQueue_finishEvent(q: *mut c_void, event: *mut c_void, handled: c_int);
}

pub const MOTION: i32 = 2;
pub const TOUCHSCREEN: i32 = 0x1002;
pub const DOWN: i32 = 0;
pub const UP: i32 = 1;
pub const MOVE: i32 = 2;
pub const CANCEL: i32 = 3;
pub const POINTER_DOWN: i32 = 5;
pub const POINTER_UP: i32 = 6;

unsafe extern "C" {
    pub fn malloc(size: usize) -> *mut c_void;
    pub fn AInputEvent_getType(event: *const c_void) -> i32;
    pub fn AInputEvent_getSource(event: *const c_void) -> i32;
    pub fn AMotionEvent_getAction(event: *const c_void) -> i32;
    pub fn AMotionEvent_getX(event: *const c_void, index: usize) -> f32;
    pub fn AMotionEvent_getY(event: *const c_void, index: usize) -> f32;
}
