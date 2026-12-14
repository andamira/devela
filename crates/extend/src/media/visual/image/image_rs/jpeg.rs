//
//! JPEG encoding and decoding.
//

use super::ImageCodecError as Error;
use ::image::ImageEncoder;
use ::image::codecs::jpeg::{JpegDecoder, JpegEncoder};
use devela::{ImageInfo, IoWrite, RasterByteSlice};
use std::io::Cursor;

#[doc = crate::_tags!(image namespace)]
/// Lossy JPEG operations on dense, top-down GRAY8 and RGB8 rasters.
#[doc = crate::_doc_meta!{
    location("media/visual/image", struct ImageJpeg),
    test_size_of(ImageJpeg = 0),
}]
/// Uses [`JpegDecoder`](https://docs.rs/image/0.25/image/codecs/jpeg/struct.JpegDecoder.html)
/// and [`JpegEncoder`](https://docs.rs/image/0.25/image/codecs/jpeg/struct.JpegEncoder.html).
/// The decoder buffers the compressed input even for metadata queries.
/// Pixels retain their stored orientation. No ICC conversion or EXIF rotation is applied.
/// Composite alpha explicitly before encoding, or use PNG to preserve it.
#[derive(Debug)]
pub struct ImageJpeg;

impl ImageJpeg {
    /// Returns the raster description.
    pub fn decoded_info_u8(bytes: &[u8]) -> Result<ImageInfo, Error> {
        Self::decoder(bytes).map(|(_, info, _)| info)
    }

    /// Returns the number of pixel bytes required by [`Self::decode_into`].
    pub fn decoded_len_u8(bytes: &[u8]) -> Result<usize, Error> {
        Self::decoder(bytes).map(|(_, _, len)| len)
    }

    /// Decodes into the used prefix of `out` and returns a view borrowing it.
    pub fn decode_into<'a>(
        bytes: &[u8],
        out: &'a mut [u8],
    ) -> Result<RasterByteSlice<&'a [u8]>, Error> {
        super::raster::decode(Self::decoder(bytes)?, out)
    }

    /// Encodes at quality 75. Even quality 100 is lossy.
    pub fn encode(raster: RasterByteSlice<&[u8]>, out: impl IoWrite) -> Result<(), Error> {
        Self::encode_with_quality(raster, 75, out)
    }

    /// Encodes with quality clamped to 1..=100. Rejects alpha and padded or inverted rows.
    pub fn encode_with_quality(
        raster: RasterByteSlice<&[u8]>,
        quality: u8,
        out: impl IoWrite,
    ) -> Result<(), Error> {
        let (pixels, w, h, color) = super::raster::input(raster)?;
        if color.has_alpha() {
            return Err(Error::UnsupportedFormat);
        }
        if w > u16::MAX as u32 || h > u16::MAX as u32 {
            return Err(Error::InvalidLayout);
        }
        JpegEncoder::new_with_quality(out, quality.clamp(1, 100)).write_image(
            pixels,
            w,
            h,
            color.into(),
        )?;
        Ok(())
    }

    fn decoder(bytes: &[u8]) -> Result<(JpegDecoder<Cursor<&[u8]>>, ImageInfo, usize), Error> {
        super::raster::describe(JpegDecoder::new(Cursor::new(bytes))?)
    }
}
