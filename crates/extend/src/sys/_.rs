//
//! System adapters.
//

crate::mods_in! {
    pub mod_ os;
}
crate::mods_out! {
    _pub_mods {
        pub use super::os::_all::*;
    }
}
