//
//! Defines [`OtfError`].
//

use crate::{FontGlyphId, OtfTag, impl_trait};

#[doc = crate::_tags!(font error)]
/// Why a font, or a part of it, couldn't be read.
#[doc = crate::_doc_meta!{
    location("media/font", enum OtfError),
    test_size_of(OtfError = { _: 6 align 2, 16a1: 5 align 1 }; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OtfError {
    /// The data doesn't start like an OpenType or TrueType font.
    ///
    /// Compressed web fonts (WOFF) are among these.
    NotSfnt,
    /// The data is a collection of fonts: read it with
    /// [`OtfCollection`][crate::OtfCollection].
    Collection,
    /// The data doesn't start like a collection of fonts.
    NotCollection,
    /// There's no font at that index of the collection.
    MissingFont,
    /// Something that can't be read: the variable `CFF2` outlines, or what very
    /// few fonts use, which [`Otf::outline`][crate::Otf::outline] lists.
    Unsupported,
    /// The data ends before a header or the table directory does.
    Truncated,
    /// A required table is absent.
    MissingTable(OtfTag),
    /// A table reaches past the data, is too short, or holds impossible values.
    BadTable(OtfTag),
    /// A glyph that the font lacks, or that is damaged.
    BadGlyph(FontGlyphId),
}
impl_trait![fmt::Display+Error for OtfError |self, f| match self {
    Self::NotSfnt => f.write_str("not an OpenType or TrueType font"),
    Self::Collection => f.write_str("a collection of fonts, not a single one"),
    Self::NotCollection => f.write_str("not a collection of fonts"),
    Self::MissingFont => f.write_str("no such font in the collection"),
    Self::Unsupported => f.write_str("font feature not supported yet"),
    Self::Truncated => f.write_str("truncated font"),
    Self::MissingTable(tag) => write!(f, "missing font table `{tag}`"),
    Self::BadTable(tag) => write!(f, "bad font table `{tag}`"),
    Self::BadGlyph(glyph) => write!(f, "bad or missing font glyph {}", glyph.get()),
}];
