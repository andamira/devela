//
//! Android host environment.
//!
//! Low-level Android OS concepts and native interfaces live here. Portable
//! application lifecycle, normalized events, and media/rendering models belong
//! in their corresponding `run`, `ui`, and `media` modules.
//

crate::mods_in! {
    #[cfg(all(feature = "alloc", feature = "event", not(feature = "safe_sys")))]
    mod_ activity;
    // mod_ asset;
    mod define;
    // mod_ ffi;
    #[cfg(all(feature = "event", not(feature = "safe_sys")))]
    mod_ input;
    mod_ log; // AndroidLog*
}
crate::mods_out! { // _mods
    _mods {
        #[cfg(all(feature = "event", not(feature = "safe_sys")))]
        pub use super::input::_all::*;
        #[cfg(all(feature = "alloc", feature = "event", not(feature = "safe_sys")))]
        pub use super::activity::_all::*;
        pub use super::{
            // asset::_all::*,
            define::Android,
            // ffi::_all::*,
            log::_all::*,
        };
    }
}
