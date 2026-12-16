//
//!
//

mod bit;
mod byte;

crate::boot::meta::mods_out! { // _mods, _crate_internals
    _mods {
        pub use super::{
            bit::BitSized,
            byte::ByteSized,
        };
    }
    _crate_internals {
        pub(crate) use super::byte::_ptr_size_ratio;
    }
}
