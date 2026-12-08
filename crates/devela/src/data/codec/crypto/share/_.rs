//
//! Secret sharing.
//!
//! Splits a secret into shares, so that only enough of them together reveal it.
//

crate::mods_in! {
    mod visual; // ShareVisual
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            visual::ShareVisual,
        };
    }
}
