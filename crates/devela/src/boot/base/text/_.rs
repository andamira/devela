//
//!
//

#[path = "fmt/_.rs"]
mod fmt;
#[path = "str/_.rs"]
mod str;

crate::boot::meta::mods_out! { // _mods
    _mods {
        pub use super::{
            fmt::_all::*,
            str::_all::*,
        };
    }
}
