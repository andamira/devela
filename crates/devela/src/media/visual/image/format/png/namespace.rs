//
//! Defines [`Png`].
//

use super::super::rgba;
use super::_decode::{self, SIGNATURE};
use super::_encode;
use crate::ImageError::InvalidPixel;
use crate::{Extent2, ImageFrameInfo, ImageInfo, ImageResult, RasterFormat, is, unwrap};

#[doc = crate::_tags!(image codec)]
/// Encoding and decoding for <abbr title="Portable Network Graphics">PNG</abbr> images.
#[doc = crate::_doc_meta!{
    location("media/visual/image/format", struct Png),
    test_size_of2(Png = 0 align 1),
}]
/// The methods work on caller-provided storage, without allocating,
/// and all of them are `const`.
///
/// # Decoding
/// Every color type and bit depth is supported, also interlaced.
/// [`decode_u8`][Png::decode_u8] gives one of these, as
/// [`info`][Png::info] tells beforehand:
///
/// | Color type | Depth | Format | Notes |
/// | --- | --- | --- | --- |
/// | gray | 1, 2, 4, 8 | `GRAY8` | the smaller depths are scaled to 8 bits |
/// | gray | 16 | `GRAY16` | native endianness, as all 16-bit samples |
/// | RGB | 8, 16 | `RGB8`, `RGB16` | |
/// | indexed | 1, 2, 4, 8 | `INDEXED8` | with the [`palette`][Png::palette] |
/// | gray with alpha | 8, 16 | `GRAYA8`, `GRAYA16` | |
/// | RGBA | 8, 16 | `RGBA8`, `RGBA16` | |
///
/// Transparency declared for gray, RGB or indexed images is not applied,
/// but returned by [`transparency`][Png::transparency].
/// Color space information, like the gamma, is ignored.
///
/// The buffer must have [`decode_buffer_len`][Png::decode_buffer_len] bytes,
/// which is more than the decoded length, since it's also used for working.
///
/// # Encoding
/// The encoders write images with 8-bit samples, or with a palette and the fewest
/// bits its length allows. They compress with [`Zlib`][crate::Zlib],
/// looking for repetitions of the previous pixel and of the pixel above,
/// which is very effective for drawings, text and pixel art, and much less for
/// photographs.
///
/// They need a second buffer of [`work_len`][Png::work_len] bytes.
///
/// # Example
/// ```
/// use devela::{Png, RasterFormat};
///
/// // a 2×2 image with a palette of two colors, at one bit per pixel
/// let (palette, indices) = ([[0, 0, 0], [255, 0, 0]], [1, 0, 0, 1]);
/// let mut work = [0; 4];
/// let mut out = [0; 128];
/// let len = Png::encode_indexed8(&indices, 2, 2, &palette, &[], &mut work, &mut out)?;
/// let image = &out[..len];
///
/// assert_eq![Png::info(image)?.format, RasterFormat::INDEXED8];
/// assert_eq![Png::palette(image)?, &palette];
/// let mut pixels = [0; 4];
/// assert_eq![Png::decode_buffer_len(image)?, 4];
/// Png::decode_u8(image, &mut pixels)?;
/// assert_eq![pixels, indices];
/// # Ok::<(), devela::ImageError>(())
/// ```
#[derive(Debug)]
pub struct Png;

/// # Queries
#[rustfmt::skip]
impl Png {
    /// The signature at the start of every image.
    pub const SIGNATURE: [u8; 8] = SIGNATURE;

    /// Returns the image extent declared by the header.
    pub const fn extent(bytes: &[u8]) -> ImageResult<Extent2<usize>> {
        let (header, _) = unwrap![ok? _decode::header(bytes)];
        Ok(Extent2::new([header.width as usize, header.height as usize]))
    }
    /// Returns the metadata of the pixels produced by [`Png::decode_u8`].
    pub const fn info(bytes: &[u8]) -> ImageResult<ImageInfo> {
        let (header, _) = unwrap![ok? _decode::header(bytes)];
        Ok(ImageInfo {
            extent: Extent2::new([header.width, header.height]),
            format: header.format(),
        })
    }
    /// Returns frame metadata for the image.
    ///
    /// The returned frame index is always `0`, even for an animated image,
    /// of which only the default one is decoded.
    pub const fn frame_info(bytes: &[u8]) -> ImageResult<ImageFrameInfo> {
        let image = unwrap![ok? Self::info(bytes)];
        Ok(ImageFrameInfo { image, index: 0 })
    }
    /// Returns the length of the pixels produced by [`Png::decode_u8`].
    pub const fn decoded_len_u8(bytes: &[u8]) -> ImageResult<usize> {
        let (header, _) = unwrap![ok? _decode::header(bytes)];
        header.decoded_len()
    }
    /// Returns the length of the buffer needed by [`Png::decode_u8`].
    pub const fn decode_buffer_len(bytes: &[u8]) -> ImageResult<usize> {
        let (header, _) = unwrap![ok? _decode::header(bytes)];
        header.buffer_len()
    }
    /// Returns the colors of the palette, empty if there's none.
    ///
    /// Images that aren't indexed may have one, as a suggestion for displays.
    pub const fn palette(bytes: &[u8]) -> ImageResult<&[[u8; 3]]> {
        let image = unwrap![ok? _decode::parse(bytes, true)];
        Ok(image.palette)
    }
    /// Returns the transparency data, empty if there's none.
    ///
    /// For indexed images it's the alpha of each palette color, where those
    /// missing at the end are opaque. For gray and RGB images it's the one
    /// color that is fully transparent, with 2 big-endian bytes for each sample,
    /// as stored, without the scaling of the smaller depths.
    pub const fn transparency(bytes: &[u8]) -> ImageResult<&[u8]> {
        let image = unwrap![ok? _decode::parse(bytes, true)];
        Ok(image.transparency)
    }
}

/// # Decoding
impl Png {
    /// Decodes an image into the start of `out`.
    ///
    /// Returns the decoded image extent and channel count. The samples are
    /// stored by rows from the top, in one byte each, or two for 16-bit images.
    /// The rest of `out` is left with unspecified contents.
    ///
    /// # Errors
    /// Returns an [`ImageError`][crate::ImageError] if the image is invalid or
    /// incomplete, if `out` is shorter than
    /// [`decode_buffer_len`][Png::decode_buffer_len] bytes,
    /// or if an index is missing from the palette.
    /// Bytes after the end of the image are ignored.
    pub const fn decode_u8(bytes: &[u8], out: &mut [u8]) -> ImageResult<(Extent2<usize>, u8)> {
        let header = unwrap![ok? _decode::decode(bytes, out)].header;
        let extent = Extent2::new([header.width as usize, header.height as usize]);
        Ok((extent, header.channels()))
    }

    /// Returns the length of the buffer needed by [`Png::decode_rgba8`].
    pub const fn decode_rgba8_buffer_len(bytes: &[u8]) -> ImageResult<usize> {
        let (header, _) = unwrap![ok? _decode::header(bytes)];
        let working = unwrap![ok? header.buffer_len()];
        let rgba = unwrap![ok? rgba::rgba8_len(header.width as usize, header.height as usize)];
        Ok(if working > rgba { working } else { rgba })
    }

    /// Decodes any image into RGBA with 8-bit samples, at the start of `out`.
    ///
    /// Returns the image extent. The palette and the [`transparency`][Png::transparency]
    /// are applied, gray is copied to the three colors, and 16-bit samples are
    /// rounded to 8. The alpha is straight, and color space information is ignored.
    /// The rest of `out` is left with unspecified contents.
    ///
    /// # Errors
    /// Like [`decode_u8`][Png::decode_u8], with a buffer of
    /// [`decode_rgba8_buffer_len`][Png::decode_rgba8_buffer_len] bytes.
    pub const fn decode_rgba8(bytes: &[u8], out: &mut [u8]) -> ImageResult<Extent2<usize>> {
        let needed = unwrap![ok? Self::decode_rgba8_buffer_len(bytes)];
        unwrap![ok? rgba::check_len(out, needed)];
        let image = unwrap![ok? _decode::decode(bytes, out)];
        let (width, height) = (image.header.width as usize, image.header.height as usize);
        rgba::to_rgba8(out, width * height, image.pixels());
        Ok(Extent2::new([width, height]))
    }
}

/// # Encoding
#[rustfmt::skip]
impl Png {
    /// Returns the length of the working buffer needed to encode an image
    /// of the given format: `GRAY8`, `RGB8`, `RGBA8` or `INDEXED8`.
    pub const fn work_len(width: usize, height: usize, format: RasterFormat)
        -> ImageResult<usize> {
        let (color, _) = unwrap![ok? Self::color_type(format)];
        let header = unwrap![ok? _encode::new_header(width, height, color, 8)];
        _encode::work_len(header)
    }
    /// Returns the longest possible encoding of an image of the given format:
    /// `GRAY8`, `RGB8`, `RGBA8` or `INDEXED8`.
    pub const fn max_encoded_len(width: usize, height: usize, format: RasterFormat)
        -> ImageResult<usize> {
        let (color, colors) = unwrap![ok? Self::color_type(format)];
        let header = unwrap![ok? _encode::new_header(width, height, color, 8)];
        _encode::max_len(header, colors, colors)
    }
    /// Returns the color type, and the most palette colors, of an encodable format.
    const fn color_type(format: RasterFormat) -> ImageResult<(u8, usize)> {
        match format {
            RasterFormat::GRAY8 => Ok((0, 0)),
            RasterFormat::RGB8 => Ok((2, 0)),
            RasterFormat::RGBA8 => Ok((6, 0)),
            RasterFormat::INDEXED8 => Ok((3, 256)),
            _ => Err(InvalidPixel),
        }
    }

    /// Encodes gray samples into `out`, returning the number of bytes written.
    ///
    /// # Errors
    /// Returns an [`ImageError`][crate::ImageError] if a dimension is zero,
    /// `pixels` doesn't have `width * height` bytes,
    /// or one of the buffers is too short.
    pub const fn encode_gray8(pixels: &[u8], width: usize, height: usize,
        work: &mut [u8], out: &mut [u8]) -> ImageResult<usize> {
        let header = unwrap![ok? _encode::new_header(width, height, 0, 8)];
        _encode::encode(header, pixels, &[], &[], work, out)
    }
    /// Encodes interleaved RGB samples into `out`, returning the number of bytes written.
    ///
    /// # Errors
    /// Like [`encode_gray8`][Png::encode_gray8],
    /// with `width * height * 3` bytes of `pixels`.
    pub const fn encode_rgb8(pixels: &[u8], width: usize, height: usize,
        work: &mut [u8], out: &mut [u8]) -> ImageResult<usize> {
        let header = unwrap![ok? _encode::new_header(width, height, 2, 8)];
        _encode::encode(header, pixels, &[], &[], work, out)
    }
    /// Encodes interleaved RGBA samples, with straight alpha, into `out`,
    /// returning the number of bytes written.
    ///
    /// # Errors
    /// Like [`encode_gray8`][Png::encode_gray8],
    /// with `width * height * 4` bytes of `pixels`.
    pub const fn encode_rgba8(pixels: &[u8], width: usize, height: usize,
        work: &mut [u8], out: &mut [u8]) -> ImageResult<usize> {
        let header = unwrap![ok? _encode::new_header(width, height, 6, 8)];
        _encode::encode(header, pixels, &[], &[], work, out)
    }
    /// Encodes palette indices into `out`, returning the number of bytes written.
    ///
    /// The `palette` has from 1 to 256 colors, and each index is stored with
    /// 1, 2, 4 or 8 bits, the fewest its length allows. The `alphas` apply to
    /// the first colors of the palette, the rest being opaque. They can be empty.
    ///
    /// # Errors
    /// Like [`encode_gray8`][Png::encode_gray8], and also if an index is missing
    /// from the palette, or the palette or `alphas` have a wrong length.
    pub const fn encode_indexed8(indices: &[u8], width: usize, height: usize,
        palette: &[[u8; 3]], alphas: &[u8], work: &mut [u8], out: &mut [u8])
        -> ImageResult<usize> {
        let colors = palette.len();
        is! { colors == 0 || colors > 256 || alphas.len() > colors, return Err(InvalidPixel) }
        let depth = match colors { 0..=2 => 1, 3..=4 => 2, 5..=16 => 4, _ => 8 };
        let header = unwrap![ok? _encode::new_header(width, height, 3, depth)];
        _encode::encode(header, indices, palette, alphas, work, out)
    }
}
