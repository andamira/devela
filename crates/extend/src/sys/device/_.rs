//
//! Device adapters.
//

crate::mods_in! {
    pub mod_ audio;
    pub mod_ display;
    pub mod_ gamepad;
    pub mod_ midi;
}
crate::mods_out! {
    _pub_mods {
        pub use super::audio::_all::*;
        pub use super::display::_all::*;
        pub use super::gamepad::_all::*;
        pub use super::midi::_all::*;
    }
}
