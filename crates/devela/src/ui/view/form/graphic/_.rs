//
//! Graphic forms: UI drawn as pixels.
//

crate::mods_in! {
    #[cfg(all(feature = "bitfont", feature = "image"))]
    mod raster; // RasterUi
    #[cfg(all(feature = "bitfont", any(
        feature = "image",
        all(not(feature = "safe_sys"), any(feature = "android", all(unix, feature = "x11"))),
    )))]
    mod rows; // (UiRows)
}
crate::mods_out! { // _mods, _crate_internals
    _mods {
        #[cfg(all(feature = "bitfont", feature = "image"))]
        pub use super::raster::*;
    }
    _crate_internals {
        #[cfg(all(feature = "bitfont", any(
            feature = "image",
            all(not(feature = "safe_sys"), any(feature = "android", all(unix, feature = "x11"))),
        )))]
        pub(crate) use super::rows::UiRows;
    }
}
