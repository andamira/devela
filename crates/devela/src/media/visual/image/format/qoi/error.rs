//
//! Defines [`QoiError`].
//

use crate::{_impl_init, impl_trait};

#[doc = crate::_tags!(image error)]
/// What is wrong with a [`Qoi`][crate::Qoi] image.
#[doc = crate::_doc_meta!{
    location("media/visual/image/format", enum QoiError),
    test_size_of2(QoiError = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum QoiError {
    /// The image ends before it should.
    UnexpectedEnd,

    /// The header declares something invalid or unknown.
    InvalidHeader,

    /// A run goes past the last pixel.
    InvalidDataLength,

    /// The last pixel isn't followed by the end marker.
    InvalidEndMarker,
}
_impl_init![Self::UnexpectedEnd => QoiError];
impl_trait![fmt::Display+Error for QoiError |self, f| f.write_str(match self {
    Self::UnexpectedEnd => "unexpected end of the QOI image",
    Self::InvalidHeader => "invalid QOI header",
    Self::InvalidDataLength => "too many pixels in the QOI image data",
    Self::InvalidEndMarker => "missing end marker of the QOI image",
})];
