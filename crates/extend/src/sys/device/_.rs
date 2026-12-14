//
//! Device adapters.
//

crate::mods_in! {
    pub mod_ audio;
}
crate::mods_out! {
    _pub_mods {
        pub use super::audio::_all::*;
    }
}
