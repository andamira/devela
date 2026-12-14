//
//! Device adapters.
//

crate::mods_in! {
    pub mod_ audio;
    pub mod_ display;
}
crate::mods_out! {
    _pub_mods {
        pub use super::audio::_all::*;
        pub use super::display::_all::*;
    }
}
