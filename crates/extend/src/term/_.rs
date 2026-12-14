//
//! Crossterm terminal host.
//

mod cross;
mod input;

crate::mods_out! {
    _mods {
        pub use super::{
            cross::*,
            input::*,
        };
    }
    _crate_internals {
        pub(crate) use super::{
            cross::size,
        };
    }
}
