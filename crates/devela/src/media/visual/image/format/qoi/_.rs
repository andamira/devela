//
//! The [QOI](https://qoiformat.org) image format.
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod _decode;
    mod _encode;
    mod error; // QoiError
    mod namespace; // Qoi
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{error::*, namespace::*};
    }
}
