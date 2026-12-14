//
//! Visual media adapters.
//

crate::mods_in! {
    pub mod_ image;
}
crate::mods_out! {
    _pub_mods {
        pub use super::image::_all::*;
    }
}
