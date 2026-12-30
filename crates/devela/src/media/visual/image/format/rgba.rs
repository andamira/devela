//
//! Conversion of decoded pixels to RGBA with 8-bit samples.
//

use crate::ImageError::{InsufficientBuffer, InvalidImageSize};
use crate::{ImageResult, is, whilst};

/// How the pixels to convert are stored.
#[derive(Clone, Copy)]
pub(super) enum Pixels<'a> {
    /// One bit in each byte, where 1 is black.
    #[cfg(feature = "pnm")]
    Bitmap,
    /// Gray samples from 0 to `max`, and the one that is fully transparent.
    #[cfg(any(feature = "png", feature = "pnm"))]
    Gray { max: u8, key: Option<u8> },
    /// RGB samples from 0 to `max`, and the color that is fully transparent.
    Rgb { max: u8, key: Option<[u8; 3]> },
    /// Gray and alpha.
    #[cfg(feature = "png")]
    GrayAlpha,
    /// RGB and alpha.
    #[cfg(feature = "png")]
    Rgba,
    /// Gray samples of 16 bits in native endianness, as all the following.
    #[cfg(feature = "png")]
    Gray16 { key: Option<u16> },
    #[cfg(feature = "png")]
    Rgb16 { key: Option<[u16; 3]> },
    #[cfg(feature = "png")]
    GrayAlpha16,
    #[cfg(feature = "png")]
    Rgba16,
    /// Indices into the colors, and the alpha of the first ones.
    #[cfg(feature = "png")]
    Indexed { colors: &'a [[u8; 3]], alphas: &'a [u8] },
    /// Keeps the lifetime used without the variant with a palette.
    #[cfg(not(feature = "png"))]
    #[allow(dead_code)]
    Unused(core::marker::PhantomData<&'a ()>),
}

impl Pixels<'_> {
    /// Returns the bytes of each pixel.
    const fn size(self) -> usize {
        match self {
            Self::Rgb { .. } => 3,
            #[cfg(feature = "png")]
            Self::Rgba => 4,
            #[cfg(feature = "png")]
            Self::GrayAlpha | Self::Gray16 { .. } => 2,
            #[cfg(feature = "png")]
            Self::GrayAlpha16 => 4,
            #[cfg(feature = "png")]
            Self::Rgb16 { .. } => 6,
            #[cfg(feature = "png")]
            Self::Rgba16 => 8,
            _ => 1,
        }
    }

    /// Converts the pixel in the first [`size`][Self::size] bytes.
    const fn rgba8(self, p: [u8; 8]) -> [u8; 4] {
        match self {
            #[cfg(feature = "pnm")]
            Self::Bitmap => {
                let v = is![p[0] == 0, 255, 0];
                [v, v, v, 255]
            }
            #[cfg(any(feature = "png", feature = "pnm"))]
            Self::Gray { max, key } => {
                let alpha = match key {
                    Some(key) if key == p[0] => 0,
                    _ => 255,
                };
                let v = rescale(p[0], max);
                [v, v, v, alpha]
            }
            Self::Rgb { max, key } => {
                let alpha = match key {
                    Some([r, g, b]) if r == p[0] && g == p[1] && b == p[2] => 0,
                    _ => 255,
                };
                [rescale(p[0], max), rescale(p[1], max), rescale(p[2], max), alpha]
            }
            #[cfg(feature = "png")]
            Self::Rgba => [p[0], p[1], p[2], p[3]],
            #[cfg(feature = "png")]
            Self::GrayAlpha => [p[0], p[0], p[0], p[1]],
            #[cfg(feature = "png")]
            Self::Gray16 { key } => {
                let gray = u16::from_ne_bytes([p[0], p[1]]);
                let alpha = match key {
                    Some(key) if key == gray => 0,
                    _ => 255,
                };
                let v = narrow(gray);
                [v, v, v, alpha]
            }
            #[cfg(feature = "png")]
            Self::Rgb16 { key } => {
                let r = u16::from_ne_bytes([p[0], p[1]]);
                let g = u16::from_ne_bytes([p[2], p[3]]);
                let b = u16::from_ne_bytes([p[4], p[5]]);
                let alpha = match key {
                    Some([kr, kg, kb]) if kr == r && kg == g && kb == b => 0,
                    _ => 255,
                };
                [narrow(r), narrow(g), narrow(b), alpha]
            }
            #[cfg(feature = "png")]
            Self::GrayAlpha16 => {
                let v = narrow(u16::from_ne_bytes([p[0], p[1]]));
                [v, v, v, narrow(u16::from_ne_bytes([p[2], p[3]]))]
            }
            #[cfg(feature = "png")]
            Self::Rgba16 => [
                narrow(u16::from_ne_bytes([p[0], p[1]])),
                narrow(u16::from_ne_bytes([p[2], p[3]])),
                narrow(u16::from_ne_bytes([p[4], p[5]])),
                narrow(u16::from_ne_bytes([p[6], p[7]])),
            ],
            #[cfg(feature = "png")]
            Self::Indexed { colors, alphas } => {
                let index = p[0] as usize;
                let [r, g, b] = colors[index];
                [r, g, b, is![index < alphas.len(), alphas[index], 255]]
            }
            #[cfg(not(feature = "png"))]
            Self::Unused(_) => [0; 4],
        }
    }
}

/// Scales a sample from `0..=max` to `0..=255`, rounding to the nearest.
const fn rescale(sample: u8, max: u8) -> u8 {
    is! { max == 255, sample, ((sample as u16 * 255 + max as u16 / 2) / max as u16) as u8 }
}

/// Scales a 16-bit sample to 8 bits, rounding to the nearest.
#[cfg(feature = "png")]
const fn narrow(sample: u16) -> u8 {
    ((sample as u32 * 255 + 32_895) >> 16) as u8
}

/// Returns the length of an image in RGBA with 8-bit samples.
pub(super) const fn rgba8_len(width: usize, height: usize) -> ImageResult<usize> {
    let Some(pixels) = width.checked_mul(height) else {
        return Err(InvalidImageSize(None));
    };
    match pixels.checked_mul(4) {
        Some(len) => Ok(len),
        None => Err(InvalidImageSize(None)),
    }
}

/// Checks that `out` has at least `needed` bytes.
pub(super) const fn check_len(out: &[u8], needed: usize) -> ImageResult<()> {
    is! { out.len() < needed, return Err(InsufficientBuffer { needed, available: out.len() }) }
    Ok(())
}

/// Converts in place the `count` pixels at the start of `buf`
/// into as many RGBA ones, which must fit in it.
pub(super) const fn to_rgba8(buf: &mut [u8], count: usize, pixels: Pixels) {
    let size = pixels.size();
    whilst! { i in 0..count; {
        // from the end if the pixels grow, so none is overwritten before it's read
        let n = is![size < 4, count - 1 - i, i];
        let mut p = [0; 8];
        whilst! { k in 0..size; { p[k] = buf[n * size + k]; }}
        let rgba = pixels.rgba8(p);
        whilst! { k in 0..4; { buf[n * 4 + k] = rgba[k]; }}
    }}
}
