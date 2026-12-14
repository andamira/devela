//
//! Validate dense raster storage at the image codec boundary.
//

use super::ImageCodecError::{self as Error, *};
use ::image::{ColorType, ImageDecoder};
use devela::{ImageInfo, RasterByteSlice, RasterFormat, RasterLayout, ext};

pub(super) fn input(raster: RasterByteSlice<&[u8]>) -> Result<(&[u8], u32, u32, ColorType), Error> {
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
    Ok((pixels, w, h, color))
}

pub(super) fn describe<D: ImageDecoder>(decoder: D) -> Result<(D, ImageInfo, usize), Error> {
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

pub(super) fn decode<D: ImageDecoder>(
    (decoder, info, needed): (D, ImageInfo, usize),
    out: &mut [u8],
) -> Result<RasterByteSlice<&[u8]>, Error> {
    let available = out.len();
    let pixels = out.get_mut(..needed).ok_or(InsufficientBuffer { needed, available })?;
    decoder.read_image(pixels)?;
    RasterByteSlice::dense(info.format, info.extent, pixels).ok_or(InvalidLayout)
}
