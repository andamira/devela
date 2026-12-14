//
//! Image codecs backed by the `image` crate. Enable individual formats with `image_png`.
//

crate::mods_in! {
    mod_ image_rs;
}
crate::mods_out! {
    _mods {
        pub use super::image_rs::ImageCodecError;
        #[cfg(feature = "image_png")]
        pub use super::image_rs::ImagePng;
    }
}
