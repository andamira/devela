//
//! Defines [`SpectrumColor`].
//

use crate::{is, whilst};

#[allow(missing_docs)]
#[doc = crate::_tags!(hw color)]
/// The 3-bit base colors used by the Sinclair ZX Spectrum.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum", enum SpectrumColor),
    test_size_of(SpectrumColor = 1|8; niche Option),
}]
/// These values encode ink, paper, and border colors.
/// Display brightness is controlled separately by the `BRIGHT` attribute bit.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpectrumColor {
    Black = 0,
    Blue = 1,
    Red = 2,
    Magenta = 3,
    Green = 4,
    Cyan = 5,
    Yellow = 6,
    White = 7,
}

impl SpectrumColor {
    /// The RGB values of the 8 colors, followed by the bright ones.
    pub const PALETTE_RGB8: [[u8; 3]; 16] = {
        let mut palette = [[0; 3]; 16];
        whilst! { i in 0..16; {
            palette[i] = Self::from_u8(i as u8).to_rgb8(i >= 8);
        }}
        palette
    };

    /// Returns the Spectrum color encoded by the low 3 bits of `value`.
    ///
    /// Defaults to `White` for any `value` >=7.
    #[must_use]
    pub const fn from_u8(value: u8) -> Self {
        match value & 0x07 {
            0 => Self::Black,
            1 => Self::Blue,
            2 => Self::Red,
            3 => Self::Magenta,
            4 => Self::Green,
            5 => Self::Cyan,
            6 => Self::Yellow,
            _ => Self::White,
        }
    }
    /// Returns the usual RGB value of the color, as seen on a screen.
    #[must_use]
    pub const fn to_rgb8(self, bright: bool) -> [u8; 3] {
        let (bits, level) = (self as u8, if bright { 0xFF } else { 0xD7 });
        [(bits >> 1 & 1) * level, (bits >> 2) * level, (bits & 1) * level]
    }
    /// Returns the color closest to an RGB value, and its squared distance.
    #[must_use]
    pub const fn nearest_rgb8(rgb: [u8; 3], bright: bool) -> (Self, u32) {
        let (mut nearest, mut distance) = (Self::Black, u32::MAX);
        whilst! { value in 0u8..8; {
            let color = Self::from_u8(value);
            let (other, mut sum) = (color.to_rgb8(bright), 0);
            whilst! { i in 0..3; {
                let d = rgb[i].abs_diff(other[i]) as u32;
                sum += d * d;
            }}
            is! { sum < distance, (nearest, distance) = (color, sum) }
        }}
        (nearest, distance)
    }
}

#[cfg(test)]
mod _test {
    use super::SpectrumColor;

    #[test]
    fn rgb8() {
        assert_eq!(SpectrumColor::Yellow.to_rgb8(true), [0xFF, 0xFF, 0]);
        assert_eq!(SpectrumColor::Blue.to_rgb8(false), [0, 0, 0xD7]);
        for bright in [false, true] {
            for color in (0..8).map(SpectrumColor::from_u8) {
                let rgb = color.to_rgb8(bright);
                assert_eq!(SpectrumColor::nearest_rgb8(rgb, bright), (color, 0));
            }
        }
        const DARK: SpectrumColor = SpectrumColor::nearest_rgb8([0x1C, 0x24, 0x31], false).0;
        assert_eq!(DARK, SpectrumColor::Black);
    }
}
