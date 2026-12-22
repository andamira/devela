//
//! Prefixes of the NDK activity and callback structures.
//

use crate::{c_int, c_void};

type Life = unsafe extern "C" fn(*mut Activity);
type Resource = unsafe extern "C" fn(*mut Activity, *mut c_void);

// android/native_activity.h. Android owns both structures and their trailing fields.
#[repr(C)]
pub struct Activity {
    pub callbacks: *mut Callbacks,
    _vm: *mut c_void,
    _env: *mut c_void,
    _clazz: *mut c_void,
    pub internal: *const u8,
    _external: *const u8,
    pub sdk: i32,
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

unsafe extern "C" {
    pub fn malloc(size: usize) -> *mut c_void;
    pub fn ANativeActivity_finish(activity: *mut Activity);
}
