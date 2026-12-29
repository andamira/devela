//
//! The DEFLATE compressed data format ([RFC 1951](https://www.rfc-editor.org/rfc/rfc1951)).
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod _decode;
    mod _encode;
    mod _tables;
    mod error; // DeflateError
    mod namespace; // Deflate

    // mod stream; // MAYBE: incremental coding over chunks
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{error::*, namespace::*};
    }
}

// for the zlib streams split across the chunks of PNG
#[cfg(feature = "png")]
pub(super) use _decode::{BitReader, inflate_blocks};
