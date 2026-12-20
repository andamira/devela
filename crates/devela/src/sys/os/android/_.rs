//! Android host environment.
//!
//! Low-level Android OS concepts and native interfaces live here. Portable
//! application lifecycle, normalized events, and media/rendering models belong
//! in their corresponding `run`, `ui`, and `media` modules.

crate::mods_in! {
    // mod_ activity;
    // mod_ asset;
    mod define;
    // mod_ ffi;
    #[cfg(all(feature = "event", not(feature = "safe_sys")))]
    #[crate::macro_apply(crate::_android)]
    mod_ input;
    mod_ log; // AndroidLog*
}
crate::mods_out! { // _mods
    _mods {
        #[cfg(all(feature = "event", not(feature = "safe_sys")))]
        #[crate::macro_apply(crate::_android)]
        pub use super::input::_all::*;
        pub use super::{
            // activity::_all::*,
            // asset::_all::*,
            define::Android,
            // ffi::_all::*,
            log::_all::*,
        };
    }
}
