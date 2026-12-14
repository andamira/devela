//
//! Operating system adapters.
//

crate::mods_in! {
    pub mod_ term;
}
crate::mods_out! {
    _pub_mods {
        pub use super::term::_all::*;
    }
}
