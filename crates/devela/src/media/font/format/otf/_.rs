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
//! So far it reads the table directory and finds the data of each glyph.
//! Character mapping, outlines and metrics are still to come.
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod define; // Otf
    mod error; // OtfError
    mod tag; // OtfTag
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            define::Otf,
            error::OtfError,
            tag::OtfTag,
        };
    }
}
