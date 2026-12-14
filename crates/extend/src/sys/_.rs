//
//! System adapters.
//

crate::mods_in! {
    pub mod_ device;
    pub mod_ os;
}
crate::mods_out! {
    _pub_mods {
        pub use super::device::_all::*;
        pub use super::os::_all::*;
    }
}
