//! Android software window surfaces.

crate::mods_in! {
    #[crate::macro_apply(crate::_android)]
    mod _raw;
    #[cfg(all(feature = "ui", feature = "bitfont"))]
    mod ui;
    mod window;
}
crate::mods_out! {
    _mods {
        #[cfg(all(feature = "ui", feature = "bitfont"))]
        pub use super::ui::AndroidSurfaceUi;
        pub use super::window::{AndroidSurfaceFrame, AndroidWindow, AndroidWindowError};
    }
}
