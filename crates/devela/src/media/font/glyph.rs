//
//! Defines [`FontGlyphId`].
//

#[doc = crate::_tags!(font)]
/// The index of a glyph within a font.
#[doc = crate::_doc_meta!{
    location("media/font", struct FontGlyphId),
    test_size_of2(FontGlyphId = { _: 2 align 2, 16a1: 2 align 1 }; niche !Option),
}]
/// A glyph is a shape, not a character: a font maps characters to glyphs,
/// and an index only means something within the font it came from.
#[must_use]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FontGlyphId(u16);

impl FontGlyphId {
    /// The glyph shown for characters that a font lacks.
    pub const NOTDEF: Self = Self(0);

    /// Creates a glyph id from its index.
    pub const fn new(index: u16) -> Self {
        Self(index)
    }
    /// Returns the index.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}
