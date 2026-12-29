//
//!
//

#[path = "arch/_.rs"]
mod arch;
#[path = "mem/_.rs"]
mod mem;

crate::boot::meta::mods_out! { // _mods, _crate_internals, _hidden
    _mods {
        pub use super::{arch::_all::*, mem::_all::*};
    }
    _crate_internals {
        pub(crate) use super::mem::_crate_internals::*;
    }
    _hidden {
        pub use super::arch::_hidden::*;
    }
}
