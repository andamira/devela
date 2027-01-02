//
//! Defines [`GzipError`].
//

use crate::{_impl_init, DeflateError, impl_trait};

#[doc = crate::_tags!(codec error)]
/// An error from decoding a [`Gzip`][crate::Gzip] stream.
#[doc = crate::_doc_meta!{
    location("data/codec/pack", enum GzipError),
    test_size_of2(GzipError = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GzipError {
    /// The header is not that of a gzip member with DEFLATE compression.
    InvalidHeader,

    /// The header doesn't match its own checksum.
    HeaderChecksumMismatch,

    /// The decoded data doesn't match its checksum.
    ChecksumMismatch,

    /// The decoded data doesn't have the recorded length.
    LengthMismatch,

    /// The compressed data couldn't be decoded.
    ///
    /// This includes a stream cut short at the header or the trailer,
    /// and bytes after it that don't start another member.
    Deflate(DeflateError),
}
_impl_init![Self::InvalidHeader => GzipError];
impl_trait![fmt::Display+Error for GzipError |self, f| match self {
    Self::InvalidHeader => f.write_str("invalid gzip header"),
    Self::HeaderChecksumMismatch => f.write_str("gzip header checksum mismatch"),
    Self::ChecksumMismatch => f.write_str("gzip checksum mismatch"),
    Self::LengthMismatch => f.write_str("gzip length mismatch"),
    Self::Deflate(error) => crate::Display::fmt(error, f),
}];
