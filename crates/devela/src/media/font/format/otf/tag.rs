//
//! Defines [`OtfTag`].
//

use crate::{Debug, FmtResult, Formatter, impl_trait, whilst, word};

#[doc = crate::_tags!(font codec)]
/// The four-byte name of a table or feature in an OpenType font.
#[doc = crate::_doc_meta!{
    location("media/font/format/otf", struct OtfTag),
    test_size_of(OtfTag = 4 align 1; niche !Option),
}]
#[must_use]
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OtfTag([u8; 4]);

impl OtfTag {
    /// Compact font format outlines.
    pub const CFF: Self = Self(*b"CFF ");
    /// Which glyph stands for each character.
    pub const CMAP: Self = Self(*b"cmap");
    /// The metrics common to all glyphs in horizontal text.
    pub const HHEA: Self = Self(*b"hhea");
    /// The horizontal metrics of each glyph.
    pub const HMTX: Self = Self(*b"hmtx");
    /// TrueType outlines.
    pub const GLYF: Self = Self(*b"glyf");
    /// The font header.
    pub const HEAD: Self = Self(*b"head");
    /// Where each glyph starts within `glyf`.
    pub const LOCA: Self = Self(*b"loca");
    /// The limits of the font, like its number of glyphs.
    pub const MAXP: Self = Self(*b"maxp");

    /// Creates a tag from its bytes, as in `OtfTag::new(*b"name")`.
    pub const fn new(bytes: [u8; 4]) -> Self {
        Self(bytes)
    }
    /// Returns the bytes of the tag.
    #[must_use]
    pub const fn bytes(self) -> [u8; 4] {
        self.0
    }
}

word! { impl OtfTag([u8; 4]); }

// as text, escaping what isn't printable ASCII
impl_trait![fmt::Display for OtfTag |self, f| {
    whilst! { i in 0..4; {
        write!(f, "{}", self.0[i].escape_ascii())?;
    }}
    Ok(())
}];
impl Debug for OtfTag {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "OtfTag(\"{self}\")")
    }
}
