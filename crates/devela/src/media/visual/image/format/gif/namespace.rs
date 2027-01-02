//
//! Defines [`Gif`].
//

use super::{_decode, _encode, frames::canvas_len};
use crate::ImageError::InsufficientBuffer;
use crate::{Extent2, GifFrame, GifFrames, GifWriter, ImageFrameInfo, ImageInfo};
use crate::{ImageResult, RasterFormat, is, unwrap, whilst};

#[doc = crate::_tags!(image codec)]
/// Encoding and decoding for <abbr title="Graphics Interchange Format">GIF</abbr> images,
/// still or animated.
#[doc = crate::_doc_meta!{
    location("media/visual/image/format", struct Gif),
    test_size_of2(Gif = 0 align 1),
}]
/// The methods work on caller-provided storage, without allocating,
/// and all of them are `const`.
///
/// # Decoding
/// Images are composed into RGBA with 8-bit samples, as browsers show them:
/// the screen starts transparent, and clearing an area leaves it transparent.
/// [`decode_rgba8`][Gif::decode_rgba8] gives the first image, and
/// [`frames`][Gif::frames] all of them. Decompressing takes 20 KiB of stack.
///
/// # Encoding
/// The encoder writes pixels that are already indices into a palette of up to
/// 256 colors. [`encode_indexed8`][Gif::encode_indexed8] writes a still image,
/// and a [`GifWriter`] an animation. Compressing takes 32 KiB of stack.
///
/// # Example
/// ```
/// use devela::{Gif, GifFrame, GifWriter};
///
/// // two frames of 2×1 pixels, shown for half a second each, forever
/// let palette = [[0, 0, 0], [255, 0, 0]];
/// let mut out = [0; 128];
/// let mut writer = GifWriter::new(&mut out, 2, 1, &palette, Some(0))?;
/// let frame = GifFrame { delay: 50, ..GifFrame::new(2, 1) };
/// writer.write_frame(frame, &[0, 1])?;
/// writer.write_frame(frame, &[1, 0])?;
/// let len = writer.finish()?;
///
/// let mut frames = Gif::frames(&out[..len])?;
/// assert_eq![(frames.len(), frames.loop_count()), (2, Some(0))];
/// let mut canvas = [0; 8];
/// assert_eq![frames.decode_next(&mut canvas)?, Some(frame)];
/// assert_eq![canvas, [0, 0, 0, 255, 255, 0, 0, 255]];
/// assert_eq![frames.decode_next(&mut canvas)?, Some(frame)];
/// assert_eq![canvas, [255, 0, 0, 255, 0, 0, 0, 255]];
/// assert_eq![frames.decode_next(&mut canvas)?, None];
/// # Ok::<(), devela::ImageError>(())
/// ```
#[derive(Debug)]
pub struct Gif;

/// # Queries
#[rustfmt::skip]
impl Gif {
    /// Returns the size of the screen declared by the header.
    pub const fn extent(bytes: &[u8]) -> ImageResult<Extent2<usize>> {
        let screen = unwrap![ok? _decode::screen(bytes)];
        Ok(Extent2::new([screen.width as usize, screen.height as usize]))
    }
    /// Returns the metadata of the pixels produced by [`Gif::decode_rgba8`].
    pub const fn info(bytes: &[u8]) -> ImageResult<ImageInfo> {
        let screen = unwrap![ok? _decode::screen(bytes)];
        Ok(ImageInfo {
            extent: Extent2::new([screen.width as u32, screen.height as u32]),
            format: RasterFormat::RGBA8,
        })
    }
    /// Returns frame metadata for the first image. The frame index is `0`.
    pub const fn frame_info(bytes: &[u8]) -> ImageResult<ImageFrameInfo> {
        let image = unwrap![ok? Self::info(bytes)];
        Ok(ImageFrameInfo { image, index: 0 })
    }
}

/// # Decoding
impl Gif {
    /// Returns the length of the buffer needed by [`Gif::decode_rgba8`].
    pub const fn decode_rgba8_buffer_len(bytes: &[u8]) -> ImageResult<usize> {
        let screen = unwrap![ok? _decode::screen(bytes)];
        canvas_len(screen.width, screen.height)
    }

    /// Decodes the first image into RGBA with 8-bit samples, at the start of `out`.
    ///
    /// Returns the extent of the screen. What the image doesn't cover is transparent.
    ///
    /// # Errors
    /// Returns an [`ImageError`][crate::ImageError] if the image is invalid or
    /// incomplete, or if `out` is shorter than
    /// [`decode_rgba8_buffer_len`][Gif::decode_rgba8_buffer_len] bytes.
    /// What follows the first image is not read.
    pub const fn decode_rgba8(bytes: &[u8], out: &mut [u8]) -> ImageResult<Extent2<usize>> {
        let screen = unwrap![ok? _decode::screen(bytes)];
        let needed = unwrap![ok? canvas_len(screen.width, screen.height)];
        let available = out.len();
        is! { available < needed, return Err(InsufficientBuffer { needed, available }) }
        let Some(image) = unwrap![ok? _decode::next_image(&screen, screen.blocks)] else {
            return Err(crate::ImageError::Gif(crate::GifError::MissingImage));
        };
        whilst! { i in 0..needed; { out[i] = 0; }}
        let size = (screen.width as usize, screen.height as usize);
        unwrap![ok? _decode::draw(&image, size, out)];
        Ok(Extent2::new([size.0, size.1]))
    }

    /// Returns the frames of the image, after reading all its blocks.
    ///
    /// # Errors
    /// Returns an [`ImageError`][crate::ImageError] if the structure of the file
    /// is invalid or incomplete. The compressed data is checked later,
    /// frame by frame.
    pub const fn frames(bytes: &[u8]) -> ImageResult<GifFrames<'_>> {
        GifFrames::new(bytes)
    }
}

/// # Encoding
impl Gif {
    /// Returns the longest possible encoding of `frames` frames of the given size.
    pub const fn max_encoded_len(width: usize, height: usize, frames: usize) -> ImageResult<usize> {
        _encode::max_len(width, height, frames)
    }

    /// Encodes a still image into `out`, returning the number of bytes written.
    ///
    /// # Errors
    /// Returns an [`ImageError`][crate::ImageError] if a dimension is zero or over
    /// 65535, the palette is empty or has over 256 colors, `indices` doesn't have
    /// the length of the image or has one outside the palette, or `out` is too short.
    pub const fn encode_indexed8(
        indices: &[u8],
        width: usize,
        height: usize,
        palette: &[[u8; 3]],
        transparent: Option<u8>,
        out: &mut [u8],
    ) -> ImageResult<usize> {
        let max = u16::MAX as usize;
        is! { width > max || height > max,
        return Err(crate::ImageError::InvalidImageSize(Some((width, height)))) }
        let (width, height) = (width as u16, height as u16);
        let mut writer = unwrap![ok? GifWriter::new(out, width, height, palette, None)];
        let frame = GifFrame { transparent, ..GifFrame::new(width, height) };
        unwrap![ok? writer.write_frame(frame, indices)];
        writer.finish()
    }
}
