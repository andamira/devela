//
//! Media adapters.
//

crate::mods_in! {
    pub mod_ audio;
    pub mod_ font;
    pub mod_ visual;
}
crate::mods_out! {
    _pub_mods {
        pub use super::audio::_all::*;
        pub use super::font::_all::*;
        pub use super::visual::_all::*;
    }
}
