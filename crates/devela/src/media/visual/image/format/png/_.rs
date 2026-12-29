//
//! The [PNG](https://www.w3.org/TR/png-3/) image format.
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod _decode;
    mod _encode;
    mod error; // PngError
    mod namespace; // Png
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{error::*, namespace::*};
    }
}
