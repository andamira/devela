//
//! Operating system adapters.
//

crate::mods_in! {
    pub mod_ clipboard;
    pub mod_ term;
}
crate::mods_out! {
    _pub_mods {
        pub use super::clipboard::_all::*;
        pub use super::term::_all::*;
    }
}
