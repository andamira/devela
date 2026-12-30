//
//!
//

// use crate::Mismatch;
#[cfg(any(feature = "std", all(not(feature = "std"), feature = "io")))]
use crate::IoErrorKind;
use crate::ParseIntErrorKind;

#[doc = crate::_tags!(image result)]
/// An image-related result.
#[doc = crate::_doc_meta!{location("media/visual/image", type ImageResult)}]
pub type ImageResult<T> = crate::Result<T, ImageError>;

#[doc = crate::_tags!(image error_composite)]
/// An image-related error.
#[doc = crate::_doc_meta!{
    location("media/visual/image", enum ImageError),
    #[cfg(target_pointer_width = "32")]
    test_size_of(ImageError = 12|96),
    #[cfg(target_pointer_width = "64")]
    test_size_of(ImageError = 24|192),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImageError {
    /// Invalid image size, with an optional width and height.
    // InvalidImageSize(Mismatch<SizeUsize, SizeUsize>), // TODO
    InvalidImageSize(Option<(usize, usize)>), // TEMP

    /// The provided output buffer has fewer bytes than required.
    InsufficientBuffer {
        /// The number of bytes required to complete the operation.
        needed: usize,
        /// The number of bytes available in the provided buffer.
        available: usize,
    },

    /// Invalid pixel value.
    InvalidPixel, // IMPROVE add optional data

    /// Invalid magic number
    InvalidMagicNumber,

    /// Invalid GIF image.
    #[cfg(feature = "gif")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "gif")))]
    Gif(crate::GifError),

    /// Invalid PNG image.
    #[cfg(feature = "png")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "png")))]
    Png(crate::PngError),

    /// Invalid QOI image.
    #[cfg(feature = "qoi")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "qoi")))]
    Qoi(crate::QoiError),

    /* from std */
    ///
    InvalidParsedInteger(ParseIntErrorKind),

    /// A `core::fmt::Error`.
    FmtError,

    /// An `I/O` error.
    #[cfg(any(feature = "std", all(not(feature = "std"), feature = "io")))]
    #[cfg_attr(
        nightly_doc,
        doc(cfg(any(feature = "std", all(not(feature = "std"), feature = "io"))))
    )]
    IoError(IoErrorKind),
}

mod core_impls {
    #[cfg(any(feature = "std", all(not(feature = "std"), feature = "io")))]
    use crate::IoError;
    use crate::{Display, FmtResult, Formatter, ImageError};
    use core::fmt;

    impl crate::Error for ImageError {}

    impl Display for ImageError {
        fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
            use ImageError as E;
            match self {
                E::InvalidImageSize(o) => write!(f, "InvalidImageSize: {o:?}"),
                E::InsufficientBuffer { needed: n, available: a } => {
                    write!(f, "InsufficientBuffer: {{ needed: {n}, available: {a} }}")
                }
                E::InvalidMagicNumber => write!(f, "Invalid magic number."),
                E::InvalidPixel => write!(f, "Invalid pixel."),
                #[cfg(feature = "gif")]
                E::Gif(e) => Display::fmt(e, f),
                #[cfg(feature = "png")]
                E::Png(e) => Display::fmt(e, f),
                #[cfg(feature = "qoi")]
                E::Qoi(e) => Display::fmt(e, f),
                //
                E::InvalidParsedInteger(k) => write!(f, "Invalid parsed integer: {k:?}."),
                E::FmtError => write!(f, "A core::fmt::Error."),
                #[cfg(any(feature = "std", all(not(feature = "std"), feature = "io")))]
                E::IoError(e) => write!(f, "An I/O Error: {e:?}"),
            }
        }
    }

    impl From<crate::ParseIntError> for ImageError {
        fn from(from: crate::ParseIntError) -> Self {
            Self::InvalidParsedInteger(*from.kind())
        }
    }
    // IMPROVE
    impl From<fmt::Error> for ImageError {
        fn from(_: fmt::Error) -> Self {
            Self::FmtError
        }
    }
    #[cfg(any(feature = "std", all(not(feature = "std"), feature = "io")))]
    impl From<IoError> for ImageError {
        fn from(e: IoError) -> Self {
            Self::IoError(e.kind())
        }
    }
}
