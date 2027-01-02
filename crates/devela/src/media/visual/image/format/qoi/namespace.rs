//
//! Defines [`Qoi`].
//

use super::super::rgba::{self, Pixels};
use super::_decode::{self, SIGNATURE};
use super::_encode;
use crate::ImageError::InvalidPixel;
use crate::{Extent2, ImageFrameInfo, ImageInfo, ImageResult, RasterFormat, unwrap};

#[doc = crate::_tags!(image codec)]
/// Encoding and decoding for <abbr title="Quite OK Image">QOI</abbr> images.
#[doc = crate::_doc_meta!{
    location("media/visual/image/format", struct Qoi),
    test_size_of2(Qoi = 0 align 1),
}]
/// A lossless format for RGB and RGBA images with 8-bit samples, much simpler
/// and usually faster than PNG.
///
/// The methods work on caller-provided storage, without allocating,
/// and all of them are `const`. They read or write the pixels in a single pass,
/// and need no other buffer.
///
/// # Formats
/// The header declares the channels and the color space,
/// which together give one of these formats:
///
/// | Channels | sRGB | Linear |
/// | --- | --- | --- |
/// | 3 | `RGB8` | `RGB_LIN8` |
/// | 4 | `RGBA8` | `RGBA_LIN8` |
///
/// The alpha is straight, and always linear.
///
/// # Example
/// ```
/// use devela::{Qoi, RasterFormat};
///
/// let pixels = [255, 0, 0, 255, 0, 0, 254, 1, 0];
/// let mut out = [0; 40];
/// let len = Qoi::encode_rgb8(&pixels, 3, 1, &mut out)?;
/// let image = &out[..len];
///
/// assert_eq![Qoi::info(image)?.format, RasterFormat::RGB8];
/// let mut decoded = [0; 9];
/// Qoi::decode_u8(image, &mut decoded)?;
/// assert_eq![decoded, pixels];
/// # Ok::<(), devela::ImageError>(())
/// ```
#[derive(Debug)]
pub struct Qoi;

/// # Queries
#[rustfmt::skip]
impl Qoi {
    /// The signature at the start of every image.
    pub const SIGNATURE: [u8; 4] = SIGNATURE;

    /// Returns the image extent declared by the header.
    pub const fn extent(bytes: &[u8]) -> ImageResult<Extent2<usize>> {
        let header = unwrap![ok? _decode::header(bytes)];
        Ok(Extent2::new([header.width as usize, header.height as usize]))
    }
    /// Returns the metadata of the pixels produced by [`Qoi::decode_u8`].
    pub const fn info(bytes: &[u8]) -> ImageResult<ImageInfo> {
        let header = unwrap![ok? _decode::header(bytes)];
        Ok(ImageInfo {
            extent: Extent2::new([header.width, header.height]),
            format: header.format(),
        })
    }
    /// Returns frame metadata for the image. The frame index is always `0`.
    pub const fn frame_info(bytes: &[u8]) -> ImageResult<ImageFrameInfo> {
        let image = unwrap![ok? Self::info(bytes)];
        Ok(ImageFrameInfo { image, index: 0 })
    }
    /// Returns the length of the pixels produced by [`Qoi::decode_u8`].
    pub const fn decoded_len_u8(bytes: &[u8]) -> ImageResult<usize> {
        let header = unwrap![ok? _decode::header(bytes)];
        header.decoded_len()
    }
}

/// # Decoding
impl Qoi {
    /// Decodes an image into the start of `out`.
    ///
    /// Returns the decoded image extent and channel count.
    /// The samples are stored by rows from the top.
    ///
    /// # Errors
    /// Returns an [`ImageError`][crate::ImageError] if the image is invalid or
    /// incomplete, or if `out` is shorter than
    /// [`decoded_len_u8`][Qoi::decoded_len_u8] bytes.
    /// Bytes after the end marker are ignored.
    pub const fn decode_u8(bytes: &[u8], out: &mut [u8]) -> ImageResult<(Extent2<usize>, u8)> {
        let header = unwrap![ok? _decode::decode(bytes, out)];
        let extent = Extent2::new([header.width as usize, header.height as usize]);
        Ok((extent, header.channels))
    }

    /// Returns the length of the buffer needed by [`Qoi::decode_rgba8`].
    pub const fn decode_rgba8_buffer_len(bytes: &[u8]) -> ImageResult<usize> {
        let header = unwrap![ok? _decode::header(bytes)];
        rgba::rgba8_len(header.width as usize, header.height as usize)
    }

    /// Decodes an image into RGBA with 8-bit samples, at the start of `out`.
    ///
    /// Returns the image extent. Images without alpha are opaque.
    /// Linear samples are kept linear.
    ///
    /// # Errors
    /// Like [`decode_u8`][Qoi::decode_u8], with a buffer of
    /// [`decode_rgba8_buffer_len`][Qoi::decode_rgba8_buffer_len] bytes.
    pub const fn decode_rgba8(bytes: &[u8], out: &mut [u8]) -> ImageResult<Extent2<usize>> {
        let needed = unwrap![ok? Self::decode_rgba8_buffer_len(bytes)];
        unwrap![ok? rgba::check_len(out, needed)];
        let header = unwrap![ok? _decode::decode(bytes, out)];
        let (width, height) = (header.width as usize, header.height as usize);
        if header.channels == 3 {
            rgba::to_rgba8(out, width * height, Pixels::Rgb { max: 255, key: None });
        }
        Ok(Extent2::new([width, height]))
    }
}

/// # Encoding
#[rustfmt::skip]
impl Qoi {
    /// Returns the longest possible encoding of an image of the given format:
    /// `RGB8`, `RGBA8`, `RGB_LIN8` or `RGBA_LIN8`.
    pub const fn max_encoded_len(width: usize, height: usize, format: RasterFormat)
        -> ImageResult<usize> {
        let (channels, linear) = unwrap![ok? Self::channels(format)];
        let header = unwrap![ok? _encode::new_header(width, height, channels, linear)];
        _encode::max_len(header)
    }

    /// Encodes interleaved samples into `out`, returning the number of bytes written.
    ///
    /// The `format` is `RGB8`, `RGBA8`, `RGB_LIN8` or `RGBA_LIN8`.
    ///
    /// # Errors
    /// Returns an [`ImageError`][crate::ImageError] if a dimension is zero,
    /// the format is another one, `pixels` doesn't have the length of the image,
    /// or `out` is too short.
    pub const fn encode(pixels: &[u8], width: usize, height: usize, format: RasterFormat,
        out: &mut [u8]) -> ImageResult<usize> {
        let (channels, linear) = unwrap![ok? Self::channels(format)];
        let header = unwrap![ok? _encode::new_header(width, height, channels, linear)];
        _encode::encode(header, pixels, out)
    }
    /// Encodes interleaved sRGB samples, returning the number of bytes written.
    ///
    /// # Errors
    /// Like [`encode`][Qoi::encode], with `width * height * 3` bytes of `pixels`.
    pub const fn encode_rgb8(pixels: &[u8], width: usize, height: usize, out: &mut [u8])
        -> ImageResult<usize> {
        Self::encode(pixels, width, height, RasterFormat::RGB8, out)
    }
    /// Encodes interleaved sRGB samples with straight alpha,
    /// returning the number of bytes written.
    ///
    /// # Errors
    /// Like [`encode`][Qoi::encode], with `width * height * 4` bytes of `pixels`.
    pub const fn encode_rgba8(pixels: &[u8], width: usize, height: usize, out: &mut [u8])
        -> ImageResult<usize> {
        Self::encode(pixels, width, height, RasterFormat::RGBA8, out)
    }

    /// Returns the channels of an encodable format, and whether it's linear.
    const fn channels(format: RasterFormat) -> ImageResult<(u8, bool)> {
        match format {
            RasterFormat::RGB8 => Ok((3, false)),
            RasterFormat::RGBA8 => Ok((4, false)),
            RasterFormat::RGB_LIN8 => Ok((3, true)),
            RasterFormat::RGBA_LIN8 => Ok((4, true)),
            _ => Err(InvalidPixel),
        }
    }
}
