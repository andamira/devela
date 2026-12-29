//
//! The zlib compressed data format ([RFC 1950](https://www.rfc-editor.org/rfc/rfc1950)).
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod error; // ZlibError
    mod namespace; // Zlib
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{error::*, namespace::*};
    }
}
