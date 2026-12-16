//
//!
//

mod debug;

crate::boot::meta::mods_out! { // _mods
    _mods {
        pub use super::debug::{DebugExt, DebugWith};
    }
}
