//
#![doc = crate::_DOC_DATA_CODEC_INTEGRITY!()] // public
#![doc = crate::_doc!(modules: crate::data::codec; integrity)]
#![doc = crate::_doc!(flat:"data")]
#![doc = crate::_doc!(hr)]
//!
//! Integrity codes derive compact values
//! used to detect changes or corruption in represented data.
//!
//! They verify structural fidelity rather than identity or authenticity.
//!
//! Methods are `const` by default. Those ending in `_accel` give the same
//! results at runtime, using CPU specific instructions when the `unsafe_hint`
//! feature allows it: AVX2 for Adler-32, and PCLMULQDQ or the AArch64 CRC
//! instructions for CRC-32. The CPU is checked at runtime with the `std` feature,
//! and at compile time otherwise.
//

crate::mods_in! {
    #[cfg(any(feature = "adler", feature = "crc"))]
    mod accel; // Runtime accelerated routines
    #[cfg(feature = "adler")]
    mod adler; // Adler-32 checksum
    #[cfg(feature = "crc")]
    mod crc; // Cyclic redundancy checks
}
crate::mods_out! { // _mods
    _mods {
        #[cfg(feature = "adler")]
        pub use super::adler::Adler32;
        #[cfg(feature = "crc")]
        pub use super::crc::Crc;
    }
}
