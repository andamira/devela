//
#![doc = crate::_tags!(wip)]
#![doc = crate::_DOC_MEDIA_FONT_FORMAT_OTF!()] // public
#![doc = crate::_doc!(modules: crate::media::font::format; otf)]
#![doc = crate::_doc!(flat:"media")]
#![doc = crate::_doc!(hr)]
//!
//! [OpenType](https://learn.microsoft.com/en-us/typography/opentype/spec/)
//! and TrueType fonts are read in place from their bytes, without allocating.
//! Nothing gets copied: an [`Otf`] borrows the font and reads it on request.
//!
//! So far it maps characters to glyphs, streams their outlines, both TrueType
//! and `CFF ` ones, and reads their horizontal metrics, from lone fonts and from
//! collections. Kerning and ligatures are still to come.
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;
    #[cfg(test)]
    mod _test_cff;
    #[cfg(test)]
    mod _test_outline;

    mod cff; //
    mod charstring; //
    mod cmap; //
    mod collection; // OtfCollection
    mod define; // Otf
    mod error; // OtfError
    mod glyf; //
    mod metrics; //
    mod outline; // OtfOutline
    mod tag; // OtfTag
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            collection::OtfCollection,
            define::Otf,
            error::OtfError,
            outline::{OtfOutline, OtfOutlineKind},
            tag::OtfTag,
        };
    }
}
