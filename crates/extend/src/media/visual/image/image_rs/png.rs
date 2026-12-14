//
//! PNG encoding and decoding.
//

use super::ImageCodecError::{self as Error, *};
use ::image::codecs::png::{PngDecoder, PngEncoder};
use ::image::{ColorType, ImageDecoder, ImageEncoder, Limits};
use devela::{ImageInfo, IoWrite, RasterByteSlice, RasterFormat, RasterLayout, ext};
use std::io::Cursor;

#[doc = crate::_tags!(image namespace)]
/// PNG operations on dense, top-down 8-bit rasters.
#[doc = crate::_doc_meta!{
    location("media/visual/image", struct ImagePng),
    test_size_of(ImagePng = 0),
}]
/// Uses [`PngDecoder`](https://docs.rs/image/0.25/image/codecs/png/struct.PngDecoder.html)
/// and [`PngEncoder`](https://docs.rs/image/0.25/image/codecs/png/struct.PngEncoder.html)
/// at runtime.
/// For const Netpbm operations on caller-provided buffers, see
/// `Pnm` in [`devela::media::visual::image::format`][format] (feature `devela/pnm`).
///
/// [format]: https://andamira.github.io/devela/wip/devela/media/visual/image/format/
///
/// Supports GRAY8, GRAYA8, RGB8 and straight RGBA8. Decoding uses the first
/// image and assumes sRGB. Color profiles and animation are not preserved.
/// The codec may allocate scratch space even with caller-owned pixel storage.
#[derive(Debug)]
pub struct ImagePng;

impl ImagePng {
    /// Returns the raster description after PNG palette and low-bit-depth expansion.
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
        let (decoder, info, needed) = Self::decoder(bytes)?;
        let available = out.len();
        let pixels = out.get_mut(..needed).ok_or(InsufficientBuffer { needed, available })?;
        decoder.read_image(pixels)?;
        RasterByteSlice::dense(info.format, info.extent, pixels).ok_or(InvalidLayout)
    }

    /// Writes a PNG to a stream, vector or mutable byte slice.
    /// Rejects padded or inverted rows. Ignores unused storage after the last row.
    pub fn encode(raster: RasterByteSlice<&[u8]>, out: impl IoWrite) -> Result<(), Error> {
        let color = match raster.format() {
            RasterFormat::GRAY8 => ColorType::L8,
            RasterFormat::GRAYA8 => ColorType::La8,
            RasterFormat::RGB8 => ColorType::Rgb8,
            RasterFormat::RGBA8 => ColorType::Rgba8,
            _ => return Err(UnsupportedFormat),
        };
        let [w, h] = raster.extent().dim;
        let dense = RasterLayout::dense_interleaved(raster.extent(), color.bytes_per_pixel());
        if w == 0 || h == 0 || dense != Some(raster.layout()) {
            return Err(InvalidLayout);
        }
        let needed = raster.layout().min_len_bytes().ok_or(InvalidLayout)?;
        let bytes = raster.bytes();
        let pixels =
            bytes.get(..needed).ok_or(InsufficientBuffer { needed, available: bytes.len() })?;
        PngEncoder::new(out).write_image(pixels, w, h, color.into())?;
        Ok(())
    }

    fn decoder(bytes: &[u8]) -> Result<(PngDecoder<Cursor<&[u8]>>, ImageInfo, usize), Error> {
        let decoder = PngDecoder::with_limits(Cursor::new(bytes), Limits::default())?;
        let (w, h) = decoder.dimensions();
        let extent = ext![w, h];
        let color = decoder.color_type();
        let format = match color {
            ColorType::L8 => RasterFormat::GRAY8,
            ColorType::La8 => RasterFormat::GRAYA8,
            ColorType::Rgb8 => RasterFormat::RGB8,
            ColorType::Rgba8 => RasterFormat::RGBA8,
            _ => return Err(UnsupportedFormat),
        };
        let len = RasterLayout::dense_interleaved(extent, color.bytes_per_pixel())
            .and_then(|layout| layout.min_len_bytes())
            .ok_or(InvalidLayout)?;
        Ok((decoder, ImageInfo { extent, format }, len))
    }
}
