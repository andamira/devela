//
//! Media adapters.
//

crate::mods_in! {
    pub mod_ visual;
}
crate::mods_out! {
    _pub_mods {
        pub use super::visual::_all::*;
    }
}
