//
//!
//

mod cswap;
#[path = "slice/_.rs"]
mod slice;
#[path = "size/_.rs"]
mod size;

crate::boot::meta::mods_out! { // _mods, _crate_internals
    _mods {
        pub use super::{
            cswap::cswap,
            size::_all::*,
            slice::_all::*,
        };
    }
    _crate_internals {
        pub(crate) use super::size::_crate_internals::*;
    }
}
