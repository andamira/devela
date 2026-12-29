//
//! Size-reducing codecs.
//

crate::mods_in! {
    mod mode; // CompressionMode
    #[cfg(feature = "deflate")]
    mod_ deflate; // Deflate
    #[cfg(feature = "gzip")]
    mod_ gzip; // Gzip
    mod pair; // BytePair
    mod runs; // ByteRuns
    #[cfg(feature = "zlib")]
    mod_ zlib; // Zlib

    // mod rle; // WIP Run-length encoding and similar techniques

    // #[cfg(feature = "alloc")]
    // mod lempel_ziv; // WIP
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            mode::CompressionMode,
            pair::BytePair, runs::ByteRuns,
            // rle::*,
        };
        #[cfg(feature = "deflate")]
        pub use super::deflate::_all::*;
        #[cfg(feature = "gzip")]
        pub use super::gzip::_all::*;
        #[cfg(feature = "zlib")]
        pub use super::zlib::_all::*;
        // #[cfg(feature = "alloc")]
        // pub use super::lempel_ziv::*;
    }
}
