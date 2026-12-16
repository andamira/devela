//
//!
//

#[path = "fmt/_.rs"]
mod fmt;

crate::boot::meta::mods_out! { // _mods
    _mods {
        pub use super::fmt::_all::*;
    }
}
