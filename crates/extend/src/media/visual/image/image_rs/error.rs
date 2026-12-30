//
//! Shared image errors.
//

#[doc = crate::_tags!(image error)]
/// Errors from image codecs and the conversion to or from a devela raster.
#[doc = crate::_doc_meta!{
    location("media/visual/image", enum ImageCodecError),
    #[cfg(target_pointer_width = "32")]
    test_size_of(ImageCodecError = 12|96; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(ImageCodecError = 24|192; niche Option),
}]
/// Codec failures retain the underlying
/// [`image::ImageError`](https://docs.rs/image/0.25/image/enum.ImageError.html)
/// as their [source](core::error::Error::source).
#[derive(Debug)]
#[non_exhaustive]
pub enum ImageCodecError {
    /// The codec cannot preserve this channel order, depth or alpha representation.
    UnsupportedFormat,
    /// The storage layout or dimensions cannot be used directly.
    InvalidLayout,
    /// The provided pixel buffer is too short.
    InsufficientBuffer {
        /// Required size in bytes.
        needed: usize,
        /// Supplied size in bytes.
        available: usize,
    },
    /// The underlying codec failed, including errors from the output writer.
    Codec(Box<dyn core::error::Error + Send + Sync>),
}
impl From<::image::ImageError> for ImageCodecError {
    fn from(error: ::image::ImageError) -> Self {
        Self::Codec(Box::new(error))
    }
}
impl core::fmt::Display for ImageCodecError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnsupportedFormat => f.write_str("unsupported raster format"),
            Self::InvalidLayout => f.write_str("invalid or unsupported raster layout"),
            Self::InsufficientBuffer { needed, available } => {
                write!(f, "need {needed} pixel bytes, have {available}")
            }
            Self::Codec(e) => e.fmt(f),
        }
    }
}
impl core::error::Error for ImageCodecError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Codec(e) => Some(e.as_ref()),
            _ => None,
        }
    }
}
