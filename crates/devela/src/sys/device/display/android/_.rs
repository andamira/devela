//! Android software window surfaces.

crate::mods_in! {
    mod _raw;
    mod window;
}
crate::mods_out! {
    _mods {
        pub use super::window::{AndroidSurfaceFrame, AndroidWindow, AndroidWindowError};
    }
}
