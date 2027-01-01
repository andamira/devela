//
#![doc = crate::_DOC_CODE_SOURCE!()] // public
#![doc = crate::_doc!(modules: crate::code; source)]
#![doc = crate::_doc!(flat: "code")]
#![doc = crate::_doc!(hr)]
//!
//! Source provenance is kept separate from the semantics of the code itself.
//! [`CodeLocation`] and [`CodeSpan`] identify where code originates,
//! [`Version`] describes revision state, and the inclusion macros connect source
//! files and modules at compile time.
//!
//! Token manipulation and generated Rust structure belong to
//! [`util::token`][crate::code::util::token] and
//! [`util::synth`][crate::code::util::synth], respectively.
//

crate::mods_in! {
    #[cfg(feature = "source")]
    mod include; // include_from!, mod_from!, mod_path!
    #[cfg(feature = "source")]
    mod location; // CodeLocation
    #[cfg(feature = "source")]
    mod span; // CodeSpan
    mod version; // Version, VersionFull (parsing types live in text/parse/version*.rs)
}
crate::mods_out! { // _mods, _reexports
    _mods {
        pub use super::{
            version::{Version, VersionFull},
        };
        #[cfg(feature = "parse")]
        pub use crate::text::parse::version::{
            VersionParseError, VersionParseErrorKind, VersionSpelled, VersionSuffix,
        };
        #[cfg(feature = "parse")]
        pub use crate::text::parse::version_req::{
            VersionComparator, VersionComparators, VersionOp, VersionReq,
        };
        #[cfg(feature = "source")]
        pub use super::{
            include::{include_from, mod_from, mod_path},
            location::CodeLocation,
            span::CodeSpan,
        };
    }
    _reexports {
        pub use crate::boot::rust::code::source::*;
    }
}
