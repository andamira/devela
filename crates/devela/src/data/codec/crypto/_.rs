//
#![doc = crate::_DOC_DATA_CODEC_CRYPTO!()] // public
#![doc = crate::_doc!(modules: crate::data::codec; crypto)]
#![doc = crate::_doc!(flat:"data")]
#![doc = crate::_doc!(hr)]
//!
//! Cryptographic codecs implement standardized transformations
//! used for digests, authentication, secret sharing,
//! and related security constructions.
//!
//! Their cryptographic suitability depends on the particular algorithm
//! and the protocol in which it is used.
//

crate::mods_in! {
    #[cfg(any(test, feature = "_docs_examples"))]
    mod _test_example; // {Sha1, Sha256, Sha512, Sha224, Sha384…}

    mod _helper; // (_crypto_impl_hmac, _crypto_impl_otp, _hex)

    mod digest; // Digest, digest!
    mod error; // CryptoError
    mod md5; // Md5 TODO (__crypto_impl_md5)
    mod otp; // Otp
    mod sha1; // (__crypto_impl_sha1)
    mod sha2; // (__crypto_impl_sha2)
    mod_ share; // ShareVisual
}
crate::mods_out! { // _mods, crate_internals, _hidden
    _mods {
        #[doc(inline)]
        pub use super::{
            digest::{Digest, digest},
            error::*,
            otp::Otp,
            share::_all::*,
        };
        #[cfg(any(test, feature = "_docs_examples"))]
        pub use super::_test_example::*;
    }
    _crate_internals {
        pub(crate) use super::{
            _helper::_hex,
        };
    }
    _hidden {
        #[doc(hidden)]
        pub use super::{
            _helper::{__crypto_impl_hmac, __crypto_impl_otp},
            md5::__crypto_impl_md5,
            sha1::__crypto_impl_sha1,
            sha2::{__crypto_impl_sha2, __SHA2_64_K, __SHA2_32_K},
        };
    }
}
