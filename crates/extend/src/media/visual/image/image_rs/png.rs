//
//! PNG encoding and decoding.
//

use super::ImageCodecError as Error;
use ::image::codecs::png::{PngDecoder, PngEncoder};
use ::image::{ImageEncoder, Limits};
use devela::{ImageInfo, IoWrite, RasterByteSlice};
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
        super::raster::decode(Self::decoder(bytes)?, out)
    }

    /// Writes a PNG to a stream, vector or mutable byte slice.
    /// Rejects padded or inverted rows. Ignores unused storage after the last row.
    pub fn encode(raster: RasterByteSlice<&[u8]>, out: impl IoWrite) -> Result<(), Error> {
        let (pixels, w, h, color) = super::raster::input(raster)?;
        PngEncoder::new(out).write_image(pixels, w, h, color.into())?;
        Ok(())
    }

    fn decoder(bytes: &[u8]) -> Result<(PngDecoder<Cursor<&[u8]>>, ImageInfo, usize), Error> {
        let decoder = PngDecoder::with_limits(Cursor::new(bytes), Limits::default())?;
        super::raster::describe(decoder)
    }
}
