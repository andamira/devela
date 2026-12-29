//
//! The gzip file format ([RFC 1952](https://www.rfc-editor.org/rfc/rfc1952)).
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod error; // GzipError
    mod namespace; // Gzip
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{error::*, namespace::*};
    }
}
