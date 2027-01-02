//
//! Defines [`PngError`].
//

use crate::{_impl_init, ZlibError, impl_trait};

#[doc = crate::_tags!(image error)]
/// What is wrong with a [`Png`][crate::Png] image.
#[doc = crate::_doc_meta!{
    location("media/visual/image/format", enum PngError),
    test_size_of2(PngError = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PngError {
    /// The image ends before it should.
    UnexpectedEnd,

    /// A chunk doesn't match its checksum.
    ChecksumMismatch,

    /// The header declares something invalid or unknown.
    InvalidHeader,

    /// The palette is missing, or it or its transparency has a wrong length.
    InvalidPalette,

    /// A chunk is repeated, out of order, or critical and unknown.
    InvalidChunk,

    /// A row starts with an unknown filter type.
    InvalidFilter,

    /// The compressed data doesn't have the length the header asks for.
    InvalidDataLength,

    /// The compressed data couldn't be decoded.
    Zlib(ZlibError),
}
_impl_init![Self::UnexpectedEnd => PngError];
impl_trait![fmt::Display+Error for PngError |self, f| match self {
    Self::UnexpectedEnd => f.write_str("unexpected end of the PNG image"),
    Self::ChecksumMismatch => f.write_str("PNG chunk checksum mismatch"),
    Self::InvalidHeader => f.write_str("invalid PNG header"),
    Self::InvalidPalette => f.write_str("invalid PNG palette"),
    Self::InvalidChunk => f.write_str("unexpected PNG chunk"),
    Self::InvalidFilter => f.write_str("invalid PNG row filter"),
    Self::InvalidDataLength => f.write_str("wrong length of the PNG image data"),
    Self::Zlib(error) => crate::Display::fmt(error, f),
}];
