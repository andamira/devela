//
//! Defines [`Pnm`].
//

use super::super::rgba::{self, Pixels};
use super::{PnmCursor, PnmFormat};
use crate::ImageError::{InsufficientBuffer, InvalidImageSize, InvalidPixel};
use crate::{Extent2, ImageFrameInfo, ImageInfo, ImageResult, RasterFormat, slice, unwrap};
use PnmFormat::{P1, P2, P3, P4, P5, P6};

#[doc = crate::_tags!(image codec)]
/// Encoding and decoding for <abbr title="Portable anymap format">PNM</abbr> images.
#[doc = crate::_doc_meta!{
    location("media/visual/image/format", struct Pnm),
    test_size_of2(Pnm = 0 align 1),
}]
/// PNM is the classic Netpbm family of simple bitmap formats:
/// - PBM: portable bitmap, monochrome.
/// - PGM: portable graymap, grayscale.
/// - PPM: portable pixmap, RGB color.
///
/// Each family has an ASCII form and a raw form:
///
/// | Magic | Family | Encoding | Decoded samples | Encoder |
/// | --- | --- | --- | --- | --- |
/// | `P1` | PBM | ASCII | unpacked `0`/`1` bytes | [`Pnm::encode_p1_bitmap`] |
/// | `P2` | PGM | ASCII | one grayscale byte per pixel | [`Pnm::encode_p2_gray8`] |
/// | `P3` | PPM | ASCII | interleaved RGB bytes | [`Pnm::encode_p3_rgb8`] |
/// | `P4` | PBM | raw | unpacked `0`/`1` bytes | [`Pnm::encode_p4_bitmap`] |
/// | `P5` | PGM | raw | one grayscale byte per pixel | [`Pnm::encode_p5_gray8`] |
/// | `P6` | PPM | raw | interleaved RGB bytes | [`Pnm::encode_p6_rgb8`] |
///
/// Decoding supports P1 through P6 into caller-provided `u8` storage.
/// Encoding supports all classic PNM forms from caller-provided `u8` samples.
///
/// Comments and ASCII whitespace are accepted in headers and ASCII rasters.
/// Raw P4 rows are byte-padded independently.
///
/// Current limitations:
/// - Decoding into `u8` supports only images with `max_value <= 255`.
/// - Sample values are preserved, not rescaled.
/// - P2, P3, P5 and P6 encoders always write `max_value = 255`.
#[derive(Debug)]
pub struct Pnm;

#[rustfmt::skip]
impl Pnm {
    /* queries */

    /// Returns the image extent declared by the PNM header.
    ///
    /// Supports P1 through P6.
    pub const fn extent(bytes: &[u8]) -> ImageResult<Extent2<usize>> {
        let h = unwrap![ok? Self::read_header(bytes)];
        Ok(Extent2::new([h.width, h.height]))
    }
    /// Returns frame metadata for the first PNM image.
    ///
    /// The returned frame index is always `0`.
    pub const fn frame_info(bytes: &[u8]) -> ImageResult<ImageFrameInfo> {
        let h = unwrap![ok? Self::read_header(bytes)];
        Ok(ImageFrameInfo { image: unwrap![ok? h.info()], index: 0 })
    }
    /// Returns image metadata declared by the first PNM header.
    ///
    /// Supports P1 through P6.
    pub const fn info(bytes: &[u8]) -> ImageResult<ImageInfo> {
        let h = unwrap![ok? Self::read_header(bytes)];
        h.info()
    }

    /// Returns the raster format produced by [`Pnm::decode_u8`].
    ///
    /// P1/P2/P4/P5 decode to `GRAY8`; P3/P6 decode to `RGB8`.
    pub const fn decoded_format_u8(bytes: &[u8]) -> ImageResult<RasterFormat> {
        let h = unwrap![ok? Self::read_header(bytes)];
        Ok(h.decoded_raster_format_u8())
    }
    /// Returns the number of `u8` samples produced by [`Pnm::decode_u8`].
    ///
    /// This is `width * height * channels`, where PBM and PGM produce one
    /// sample per pixel and PPM produces three interleaved RGB samples per pixel.
    pub const fn decoded_len_u8(bytes: &[u8]) -> ImageResult<usize> {
        let h = unwrap![ok? Self::read_header(bytes)];
        h.sample_len()
    }
    /// Returns metadata for the raster produced by [`Pnm::decode_u8`].
    pub const fn decoded_info_u8(bytes: &[u8]) -> ImageResult<ImageInfo> {
        let h = unwrap![ok? Self::read_header(bytes)];
        Ok(ImageInfo {
            extent: h.extent_u32(),
            format: h.decoded_raster_format_u8(),
        })
    }

    /* decode */

    /// Decodes a PNM image into unpacked `u8` samples.
    ///
    /// Returns the decoded image extent and channel count.
    ///
    /// - P1/P4 produce one byte per pixel, either `0` or `1`.
    /// - P2/P5 produce one grayscale byte per pixel.
    /// - P3/P6 produce three interleaved RGB bytes per pixel.
    ///
    /// Sample values are preserved, not rescaled. For example, a PGM image
    /// with `max_value = 15` decodes samples in `0..=15`.
    ///
    /// This method currently supports only images with `max_value <= 255`.
    pub const fn decode_u8(bytes: &[u8], out: &mut [u8]) -> ImageResult<(Extent2<usize>, u8)> {
        let header = unwrap![ok? Self::read_header(bytes)];
        let needed = unwrap![ok? header.sample_len()];
        if out.len() < needed { return Err(InsufficientBuffer { needed, available: out.len() }); }
        if header.max_value > 255 { return Err(InvalidPixel); }
        // the decoders fill all of what they're given
        let out = slice![mut out, ..needed];
        match header.format {
            P1 | P2 | P3 => unwrap![ok? Self::decode_ascii_u8(bytes, header, out)],
            P4 => unwrap![ok? Self::decode_p4_u8(bytes, header, out)],
            P5 | P6 => unwrap![ok? Self::decode_raw_u8(bytes, header, out)],
        }
        Ok((header.extent(), header.format.channels()))
    }

    /// Returns the length of the buffer needed by [`Pnm::decode_rgba8`].
    pub const fn decode_rgba8_buffer_len(bytes: &[u8]) -> ImageResult<usize> {
        let header = unwrap![ok? Self::read_header(bytes)];
        rgba::rgba8_len(header.width, header.height)
    }

    /// Decodes a PNM image into RGBA with 8-bit samples, at the start of `out`.
    ///
    /// Returns the image extent. Unlike [`decode_u8`][Pnm::decode_u8], the samples
    /// are scaled from the maximum value of the image to 255, and bitmaps
    /// become black (`1`) and white (`0`). Every pixel is opaque.
    ///
    /// # Errors
    /// Like [`decode_u8`][Pnm::decode_u8], with a buffer of
    /// [`decode_rgba8_buffer_len`][Pnm::decode_rgba8_buffer_len] bytes.
    pub const fn decode_rgba8(bytes: &[u8], out: &mut [u8]) -> ImageResult<Extent2<usize>> {
        let header = unwrap![ok? Self::read_header(bytes)];
        let needed = unwrap![ok? rgba::rgba8_len(header.width, header.height)];
        unwrap![ok? rgba::check_len(out, needed)];
        let _ = unwrap![ok? Self::decode_u8(bytes, out)];
        // checked by the decoder to be at most 255
        let max = header.max_value as u8;
        let pixels = match header.format {
            P1 | P4 => Pixels::Bitmap,
            P2 | P5 => Pixels::Gray { max, key: None },
            P3 | P6 => Pixels::Rgb { max, key: None },
        };
        rgba::to_rgba8(out, header.width * header.height, pixels);
        Ok(header.extent())
    }

    /* encode P1...P6 */

    /// Encodes unpacked bitmap samples as ASCII PBM P1 into caller-provided storage.
    ///
    /// The input must contain exactly `width * height` samples,
    /// each being either `0` or `1`.
    ///
    /// Returns the number of bytes written to `out`
    pub const fn encode_p1_bitmap(bits: &[u8], width: usize, height: usize, out: &mut [u8])
        -> ImageResult<usize> {
        let samples = unwrap![some_ok_or? width.checked_mul(height), InvalidImageSize(None)];
        if bits.len() != samples { return Err(InvalidImageSize(Some((width, height)))); }
        unwrap![ok? Self::validate_bitmap_u8(bits)];
        let needed = unwrap![ok? Self::encoded_len_p1_bitmap(width, height, samples)];
        if out.len() < needed { return Err(InsufficientBuffer { needed, available: out.len() }); }
        let mut wr = PnmCursor::writer(out);
        unwrap![ok? wr.header(*b"P1", width, height)];
        unwrap![ok? wr.byte(b'\n')];
        unwrap![ok? wr.raster_ascii_bitmap(bits, width)];
        Ok(wr.pos())
    }
    /// Encodes grayscale bytes as ASCII PGM P2 into caller-provided storage.
    ///
    /// The input must contain exactly `width * height` samples.
    /// The written image uses `max_value = 255`.
    ///
    /// Returns the number of bytes written to `out`.
    pub const fn encode_p2_gray8(gray: &[u8], width: usize, height: usize, out: &mut [u8])
        -> ImageResult<usize> {
        let samples = unwrap![some_ok_or? width.checked_mul(height), InvalidImageSize(None)];
        if gray.len() != samples { return Err(InvalidImageSize(Some((width, height)))); }
        let needed = unwrap![ok? Self::encoded_len_ascii_u8(gray, width, height)];
        if out.len() < needed { return Err(InsufficientBuffer { needed, available: out.len() }); }
        let mut wr = PnmCursor::writer(out);
        unwrap![ok? wr.header(*b"P2", width, height)];
        unwrap![ok? wr.max255()];
        unwrap![ok? wr.raster_ascii_u8(gray, width, 1)];
        Ok(wr.pos())
    }
    /// Encodes RGB bytes as ASCII PPM P3 into caller-provided storage.
    ///
    /// The input must contain exactly `width * height * 3` samples,
    /// stored as interleaved RGB bytes.
    /// The written image uses `max_value = 255`.
    ///
    /// Returns the number of bytes written to `out`.
    pub const fn encode_p3_rgb8(rgb: &[u8], width: usize, height: usize, out: &mut [u8])
        -> ImageResult<usize> {
        let pixels = unwrap![some_ok_or? width.checked_mul(height), InvalidImageSize(None)];
        let samples = unwrap![some_ok_or? pixels.checked_mul(3), InvalidImageSize(None)];
        if rgb.len() != samples { return Err(InvalidImageSize(Some((width, height)))); }
        let needed = unwrap![ok? Self::encoded_len_ascii_u8(rgb, width, height)];
        if out.len() < needed { return Err(InsufficientBuffer { needed, available: out.len() }); }
        let mut wr = PnmCursor::writer(out);
        unwrap![ok? wr.header(*b"P3", width, height)];
        unwrap![ok? wr.max255()];
        unwrap![ok? wr.raster_ascii_u8(rgb, width, 3)];
        Ok(wr.pos())
    }
    /// Encodes unpacked bitmap samples as raw PBM P4 into caller-provided storage.
    ///
    /// The input must contain exactly `width * height` samples,
    /// each being either `0` or `1`.
    ///
    /// Bits are packed most-significant-bit first, with each row padded to a byte boundary.
    ///
    /// Returns the number of bytes written to `out`.
    pub const fn encode_p4_bitmap(bits: &[u8], width: usize, height: usize, out: &mut [u8])
        -> ImageResult<usize> {
        let samples = unwrap![some_ok_or? width.checked_mul(height), InvalidImageSize(None)];
        if bits.len() != samples { return Err(InvalidImageSize(Some((width, height)))); }
        unwrap![ok? Self::validate_bitmap_u8(bits)];
        let needed = unwrap![ok? Self::encoded_len_p4_bitmap(width, height)];
        if out.len() < needed { return Err(InsufficientBuffer { needed, available: out.len() }); }
        let mut wr = PnmCursor::writer(out);
        unwrap![ok? wr.header(*b"P4", width, height)];
        unwrap![ok? wr.byte(b'\n')];
        unwrap![ok? wr.raster_p4_bitmap(bits, width, height)];
        Ok(wr.pos())
    }
    /// Encodes grayscale bytes as raw PGM P5 into caller-provided storage.
    ///
    /// The input must contain exactly `width * height` samples.
    /// The written image uses `max_value = 255`.
    ///
    /// Returns the number of bytes written to `out`.
    pub const fn encode_p5_gray8(gray: &[u8], width: usize, height: usize, out: &mut [u8])
        -> ImageResult<usize> {
        let samples = unwrap![some_ok_or? width.checked_mul(height), InvalidImageSize(None)];
        if gray.len() != samples { return Err(InvalidImageSize(Some((width, height)))); }
        let needed = unwrap![ok? Self::encoded_len_raw8(width, height, samples)];
        if out.len() < needed { return Err(InsufficientBuffer { needed, available: out.len() }); }
        let mut wr = PnmCursor::writer(out);
        unwrap![ok? wr.header(*b"P5", width, height)];
        unwrap![ok? wr.max255()];
        unwrap![ok? wr.bytes(gray)];
        Ok(wr.pos())
    }
    /// Encodes RGB bytes as raw PPM P6 into caller-provided storage.
    ///
    /// The input must contain exactly `width * height * 3` samples,
    /// stored as interleaved RGB bytes.
    /// The written image uses `max_value = 255`.
    ///
    /// Returns the number of bytes written to `out`.
    pub const fn encode_p6_rgb8(rgb: &[u8], width: usize, height: usize, out: &mut [u8])
        -> ImageResult<usize> {
        let pixels = unwrap![some_ok_or? width.checked_mul(height), InvalidImageSize(None)];
        let samples = unwrap![some_ok_or? pixels.checked_mul(3), InvalidImageSize(None)];
        if rgb.len() != samples { return Err(InvalidImageSize(Some((width, height)))); }
        let needed = unwrap![ok? Self::encoded_len_raw8(width, height, samples)];
        if out.len() < needed { return Err(InsufficientBuffer { needed, available: out.len() }); }
        let mut wr = PnmCursor::writer(out);
        unwrap![ok? wr.header(*b"P6", width, height)];
        unwrap![ok? wr.max255()];
        unwrap![ok? wr.bytes(rgb)];
        Ok(wr.pos())
    }
}
