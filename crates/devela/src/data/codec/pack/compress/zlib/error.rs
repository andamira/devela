//
//! Defines [`ZlibError`].
//

use crate::{_impl_init, DeflateError, impl_trait};

#[doc = crate::_tags!(codec error)]
/// An error from decoding a [`Zlib`][crate::Zlib] stream.
#[doc = crate::_doc_meta!{
    location("data/codec/pack", enum ZlibError),
    test_size_of2(ZlibError = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ZlibError {
    /// The header is not that of a zlib stream with DEFLATE compression.
    InvalidHeader,

    /// The stream needs a preset dictionary, which isn't supported.
    PresetDictionary,

    /// The decoded data doesn't match its checksum.
    ChecksumMismatch,

    /// The compressed data couldn't be decoded.
    ///
    /// This includes a stream cut short at the header or the checksum,
    /// and bytes left after it.
    Deflate(DeflateError),
}
_impl_init![Self::InvalidHeader => ZlibError];
impl_trait![fmt::Display+Error for ZlibError |self, f| match self {
    Self::InvalidHeader => f.write_str("invalid zlib header"),
    Self::PresetDictionary => f.write_str("unsupported zlib preset dictionary"),
    Self::ChecksumMismatch => f.write_str("zlib checksum mismatch"),
    Self::Deflate(error) => crate::Display::fmt(error, f),
}];
