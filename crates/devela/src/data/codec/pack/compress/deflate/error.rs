//
//! Defines [`DeflateError`].
//

use crate::{_impl_init, impl_trait};

#[doc = crate::_tags!(codec error)]
/// An error from decoding a [`Deflate`][crate::Deflate] stream.
#[doc = crate::_doc_meta!{
    location("data/codec/pack", enum DeflateError),
    test_size_of2(DeflateError = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DeflateError {
    /// The input ends before the stream does.
    UnexpectedEnd,

    /// The output can't hold the decoded data.
    NotEnoughSpace,

    /// A block has the reserved type.
    InvalidBlockType,

    /// The length of a stored block doesn't match its complement.
    InvalidStoredLength,

    /// The code lengths of a dynamic block don't describe a valid code.
    InvalidCodeLengths,

    /// The bits don't match any code, or match a reserved symbol.
    InvalidSymbol,

    /// A repetition reaches before the start of the data.
    InvalidDistance,

    /// There are bytes left after the end of the stream.
    TrailingData,
}
_impl_init![Self::UnexpectedEnd => DeflateError];
impl_trait![fmt::Display+Error for DeflateError |self, f| match self {
    Self::UnexpectedEnd => f.write_str("unexpected end of compressed data"),
    Self::NotEnoughSpace => f.write_str("not enough space for the decompressed data"),
    Self::InvalidBlockType => f.write_str("invalid deflate block type"),
    Self::InvalidStoredLength => f.write_str("invalid deflate stored block length"),
    Self::InvalidCodeLengths => f.write_str("invalid deflate code lengths"),
    Self::InvalidSymbol => f.write_str("invalid deflate symbol"),
    Self::InvalidDistance => f.write_str("invalid deflate distance"),
    Self::TrailingData => f.write_str("trailing data after the compressed stream"),
}];
