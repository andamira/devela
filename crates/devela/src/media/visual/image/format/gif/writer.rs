//
//! Defines [`GifWriter`].
//

use super::_encode;
use crate::ImageError::{InvalidImageSize, InvalidPixel};
use crate::{GifFrame, ImageResult, is, unwrap, whilst};

#[doc = crate::_tags!(image codec)]
/// Writes a GIF, frame by frame, into caller-provided storage.
#[doc = crate::_doc_meta!{
    location("media/visual/image/format", struct GifWriter),
    #[cfg(target_pointer_width = "32")]
    test_size_of(GifWriter<'_> = 20|160; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(GifWriter<'_> = 40|320; niche Option),
}]
/// All the frames share the same palette. See [`Gif`][crate::Gif] for an example.
///
/// An animation that only redraws what changes can write smaller frames,
/// with a transparent index for the pixels that stay.
///
/// After an error the output is incomplete, and the writer must be discarded.
#[derive(Debug)]
pub struct GifWriter<'a> {
    out: &'a mut [u8],
    /// The bytes written.
    len: usize,
    width: u16,
    height: u16,
    colors: usize,
}

impl<'a> GifWriter<'a> {
    /// Writes the header of an image of the given screen size and palette.
    ///
    /// With `loop_count` the animation is repeated that many times, or forever
    /// if it's 0. Without it, it plays once.
    ///
    /// # Errors
    /// Returns an [`ImageError`][crate::ImageError] if a dimension is zero,
    /// the palette is empty or has over 256 colors, or `out` is too short.
    pub const fn new(
        out: &'a mut [u8],
        width: u16,
        height: u16,
        palette: &[[u8; 3]],
        loop_count: Option<u16>,
    ) -> ImageResult<Self> {
        let size = Some((width as usize, height as usize));
        is! { width == 0 || height == 0, return Err(InvalidImageSize(size)) }
        is! { palette.is_empty() || palette.len() > 256, return Err(InvalidPixel) }
        let mut len = 0;
        unwrap![ok? _encode::header(out, &mut len, width, height, palette, loop_count)];
        Ok(Self { out, len, width, height, colors: palette.len() })
    }

    /// Writes a frame with its palette indices, stored by rows from the top.
    ///
    /// # Errors
    /// Returns an [`ImageError`][crate::ImageError] if the frame is empty or
    /// doesn't fit in the screen, `indices` doesn't have its length or has one
    /// outside the palette, or the output is too short.
    pub const fn write_frame(&mut self, frame: GifFrame, indices: &[u8]) -> ImageResult<()> {
        let (width, height) = (frame.width as usize, frame.height as usize);
        if width == 0
            || height == 0
            || frame.left as usize + width > self.width as usize
            || frame.top as usize + height > self.height as usize
        {
            return Err(InvalidImageSize(Some((width, height))));
        }
        is! { indices.len() as u64 != width as u64 * height as u64,
        return Err(InvalidImageSize(Some((width, height)))) }
        whilst! { i in 0..indices.len(); {
            is! { indices[i] as usize >= self.colors, return Err(InvalidPixel) }
        }}
        _encode::frame(self.out, &mut self.len, frame, self.colors, indices)
    }

    /// Writes the end of the image, returning the number of bytes written.
    ///
    /// # Errors
    /// Returns an [`ImageError`][crate::ImageError] if the output is too short.
    pub const fn finish(mut self) -> ImageResult<usize> {
        unwrap![ok? _encode::put(self.out, &mut self.len, &[0x3B])];
        Ok(self.len)
    }
}
