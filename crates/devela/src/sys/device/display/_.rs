//
#![doc = crate::_DOC_SYS_DEVICE_DISPLAY!()] // public
//
#![cfg_attr(all(unix, feature = "x11", not(feature = "safe_sys")),
    doc = crate::_doc!(modules: crate::sys::device; display: x11))]
#![cfg_attr(not(all(unix, feature = "x11", not(feature = "safe_sys"))),
    doc = crate::_doc!(modules: crate::sys::device; display))]
#![doc = crate::_doc!(flat:"sys")]
#![doc = crate::_doc!(hr)]
//!
//! Unlike hosted environments (e.g. browsers),
//! display backends expose process-owned windows and event loops.
//

crate::mods_in! {
    #[cfg(all(feature = "ui", feature = "bitfont", not(feature = "safe_sys"),
        any(feature = "android", all(unix, feature = "x11"))))]
    mod software;

    #[cfg(all(feature = "android", not(feature = "safe_sys")))]
    pub mod_ android;

    // #[cfg(feature = "cocoa")]
    // pub mod_ cocoa;
    // #[cfg(feature = "gdi")]
    // pub mod_ gdi;

    #[cfg(all(unix, feature = "x11", not(feature = "safe_sys")))]
    pub mod_ x11;
}
crate::mods_out! { // _pub_mods, _reexports, _crate_internals
    _pub_mods {
        #[cfg(all(feature = "android", not(feature = "safe_sys")))]
        pub use super::android::_all::*;

        // #[cfg(feature = "cocoa")]
        // pub use super::cocoa::*;
        // #[cfg(feature = "gdi")]
        // pub use super::gdi::*;

        #[cfg(all(unix, feature = "x11", not(feature = "safe_sys")))]
        pub use super::x11::_all::*;
    }
    _reexports {
        #[doc(inline)]
        #[cfg(all(feature = "android", not(feature = "safe_sys")))]
        pub use super::android::{AndroidSurfaceFrame, AndroidWindow, AndroidWindowError};
        #[doc(inline)]
        #[cfg(all(unix, feature = "x11", not(feature = "safe_sys")))]
        pub use super::x11::{XDisplay, XFrontend, XWindow};
    }
    _crate_internals {
        #[cfg(all(unix, feature = "x11", not(feature = "safe_sys")))]
        pub(crate) use super::x11::_crate_internals::*;
    }
}
