//
//!
//

#[path = "access/_.rs"]
mod access;
#[path = "codec/_.rs"]
mod codec;

crate::boot::meta::mods_out! { // _mods, _hidden
    _mods {
        pub use super::{
            access::_all::*,
            codec::_all::*,
        };
    }
    _hidden {
        pub use super::{access::_hidden::*, codec::_hidden::*};
    }
}
