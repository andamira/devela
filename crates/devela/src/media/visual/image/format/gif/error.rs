//
//! Defines [`GifError`].
//

#[doc = crate::_tags!(image error)]
/// An error of reading or writing a GIF image.
#[doc = crate::_doc_meta!{
    location("media/visual/image/format", enum GifError),
    test_size_of2(GifError = 1 align 1),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GifError {
    /// The data ends before the image does.
    UnexpectedEnd,
    /// The size of the screen is zero.
    InvalidHeader,
    /// An unknown block, or one with invalid contents.
    InvalidBlock,
    /// There's no image.
    MissingImage,
    /// An image has no palette.
    MissingPalette,
    /// The compressed data is invalid.
    InvalidCode,
    /// The compressed data ends before filling the image.
    InvalidDataLength,
}

mod core_impls {
    use crate::{Display, FmtResult, Formatter, GifError};

    impl crate::Error for GifError {}

    impl Display for GifError {
        fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
            f.write_str(match self {
                Self::UnexpectedEnd => "Unexpected end of GIF data.",
                Self::InvalidHeader => "Invalid GIF header.",
                Self::InvalidBlock => "Invalid GIF block.",
                Self::MissingImage => "The GIF has no image.",
                Self::MissingPalette => "A GIF image has no palette.",
                Self::InvalidCode => "Invalid GIF compressed data.",
                Self::InvalidDataLength => "Not enough GIF pixel data.",
            })
        }
    }
}
