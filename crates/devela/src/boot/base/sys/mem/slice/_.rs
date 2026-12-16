//
//!
//

mod copy;
mod core;
mod define;
mod eq;
mod r#macro;
mod range;

crate::boot::meta::mods_out! { // _mods
    _mods {
        pub use super::{
            define::Slice,
            r#macro::slice,
        };
    }
}
