//
//! Defines [`SpectrumAttribute`].
//

use crate::{SpectrumColor, is, whilst};

#[doc = crate::_tags!(hw color)]
/// One ZX Spectrum display attribute byte.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum", struct SpectrumAttribute),
    test_size_of(SpectrumAttribute = 1|8; niche !Option),
}]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SpectrumAttribute(u8);

impl SpectrumAttribute {
    /// Attribute mask for the ink colour.
    pub const INK_MASK: u8 = 0x07;
    /// Attribute mask for the paper colour.
    pub const PAPER_MASK: u8 = 0x38;
    /// Attribute mask for bright colours.
    pub const BRIGHT_MASK: u8 = 0x40;
    /// Attribute mask for flashing ink and paper.
    pub const FLASH_MASK: u8 = 0x80;

    /// Creates an attribute with the given ink and paper colours.
    #[must_use]
    pub const fn new(ink: SpectrumColor, paper: SpectrumColor) -> Self {
        Self((paper as u8) << 3 | ink as u8)
    }

    /// Creates the attribute closest to an ink and a paper in RGB.
    ///
    /// Both share the brightness, so it is the one that suits them better together.
    /// If they end up alike, the ink becomes black or white to stay visible.
    #[must_use]
    pub const fn nearest_rgb8(ink: [u8; 3], paper: [u8; 3]) -> Self {
        let (ink0, paper0) =
            (SpectrumColor::nearest_rgb8(ink, false), SpectrumColor::nearest_rgb8(paper, false));
        let (ink1, paper1) =
            (SpectrumColor::nearest_rgb8(ink, true), SpectrumColor::nearest_rgb8(paper, true));
        let bright = ink1.1 + paper1.1 < ink0.1 + paper0.1;
        let (mut ink, paper) = is! { bright, (ink1.0, paper1.0), (ink0.0, paper0.0) };
        if ink as u8 == paper as u8 {
            ink = is! { paper as u8 >= 4, SpectrumColor::Black, SpectrumColor::White };
        }
        Self::new(ink, paper).with_bright(bright)
    }

    /// Creates a solid attribute, with the same ink and paper.
    ///
    /// The cell shows `color` whatever its bitmap holds.
    #[must_use]
    pub const fn solid(color: SpectrumColor, bright: bool) -> Self {
        Self::new(color, color).with_bright(bright)
    }

    /// Creates the solid attribute closest to an RGB color.
    ///
    /// Chooses among the 15 distinct Spectrum colors, bright ones included.
    /// Reads a 512-byte table built at compile time, indexed by the top 3 bits of each
    /// channel, so it takes a few shifts instead of the distances of
    /// [`nearest_rgb8`][Self::nearest_rgb8]: cheap enough to color every cell of a frame.
    #[must_use]
    pub const fn solid_rgb8(rgb: [u8; 3]) -> Self {
        let [r, g, b] = rgb;
        // Two pages of 256, with the index in a single byte, avoid 16-bit shifts and bound checks.
        let i = (r & 0xE0) | (g >> 3 & 0x1C) | b >> 6;
        let page = is! { b & 0x20 != 0, &SOLID_RGB8[1], &SOLID_RGB8[0] };
        Self(page[i as usize])
    }

    /// Creates an attribute from its raw byte representation.
    #[must_use]
    pub const fn from_u8(value: u8) -> Self {
        Self(value)
    }
    /// Returns the raw attribute byte.
    #[must_use]
    pub const fn to_u8(self) -> u8 {
        self.0
    }

    /// Returns the ink colour.
    #[must_use]
    pub const fn ink(self) -> SpectrumColor {
        SpectrumColor::from_u8(self.0 & Self::INK_MASK)
    }
    /// Returns this attribute with a different ink colour.
    #[must_use]
    pub const fn with_ink(self, color: SpectrumColor) -> Self {
        Self((self.0 & !Self::INK_MASK) | color as u8)
    }

    /// Returns the paper colour.
    #[must_use]
    pub const fn paper(self) -> SpectrumColor {
        SpectrumColor::from_u8((self.0 & Self::PAPER_MASK) >> 3)
    }
    /// Returns this attribute with a different paper colour.
    #[must_use]
    pub const fn with_paper(self, color: SpectrumColor) -> Self {
        Self((self.0 & !Self::PAPER_MASK) | (color as u8) << 3)
    }

    /// Returns this attribute with brightness enabled.
    #[must_use]
    pub const fn bright(self) -> Self {
        Self(self.0 | Self::BRIGHT_MASK)
    }
    /// Returns this attribute with flashing enabled.
    #[must_use]
    pub const fn flash(self) -> Self {
        Self(self.0 | Self::FLASH_MASK)
    }

    /// Returns this attribute with brightness changed.
    #[must_use]
    pub const fn with_bright(self, enabled: bool) -> Self {
        is! { enabled, Self(self.0 | Self::BRIGHT_MASK), Self(self.0 & !Self::BRIGHT_MASK) }
    }
    /// Returns this attribute with flashing changed.
    #[must_use]
    pub const fn with_flash(self, enabled: bool) -> Self {
        is! { enabled, Self(self.0 | Self::FLASH_MASK), Self(self.0 & !Self::FLASH_MASK) }
    }

    /// Returns whether brightness is enabled.
    #[must_use]
    pub const fn is_bright(self) -> bool {
        self.0 & Self::BRIGHT_MASK != 0
    }
    /// Returns whether flashing is enabled.
    #[must_use]
    pub const fn is_flash(self) -> bool {
        self.0 & Self::FLASH_MASK != 0
    }
}

/// Solid attributes for the centers of 8×8×8 RGB buckets, for [`SpectrumAttribute::solid_rgb8`].
///
/// The page is the lowest of the 3 blue bits, and the index is `RRRGGGBB`, with the other two.
const SOLID_RGB8: [[u8; 256]; 2] = {
    let mut table = [[0; 256]; 2];
    whilst! { page in 0..2; { whilst! { i in 0..256; {
        let i8 = i as u8;
        let rgb = [
            i8 & 0xE0 | 0x10,
            (i8 & 0x1C) << 3 | 0x10,
            i8 << 6 | (page as u8) << 5 | 0x10,
        ];
        let (normal, bright) =
            (SpectrumColor::nearest_rgb8(rgb, false), SpectrumColor::nearest_rgb8(rgb, true));
        let is_bright = bright.1 < normal.1;
        let color = is! { is_bright, bright.0, normal.0 };
        table[page][i] = SpectrumAttribute::solid(color, is_bright).0;
    }}}}
    table
};

#[cfg(test)]
mod _test {
    use super::*;

    #[test]
    fn nearest_rgb8() {
        use SpectrumColor::*;
        const A: SpectrumAttribute = SpectrumAttribute::nearest_rgb8([0xFF; 3], [0, 0, 0xD7]);
        assert_eq!((A.ink(), A.paper()), (White, Blue));
        // Exact pairs come back, except for the invisible ones.
        for value in 0..0x80 {
            let a = SpectrumAttribute::from_u8(value);
            let (ink, paper) = (a.ink(), a.paper());
            let rgb = |color: SpectrumColor| color.to_rgb8(a.is_bright());
            let found = SpectrumAttribute::nearest_rgb8(rgb(ink), rgb(paper));
            assert_eq!(found.paper(), paper);
            assert_eq!(found.ink() == ink, ink != paper);
        }
    }

    #[test]
    fn solid_rgb8() {
        // every exact color comes back
        for bright in [false, true] {
            for color in (0..8).map(SpectrumColor::from_u8) {
                let found = SpectrumAttribute::solid_rgb8(color.to_rgb8(bright));
                assert_eq!((found.ink(), found.paper()), (color, color));
                // bright black is plain black
                assert_eq!(found.is_bright(), bright && color != SpectrumColor::Black);
            }
        }
        // the center of every bucket agrees with the exact search
        for i in 0..512_u16 {
            let rgb = [i >> 6, i >> 3 & 7, i & 7].map(|bits| (bits as u8) << 5 | 0x10);
            let (normal, bright) =
                (SpectrumColor::nearest_rgb8(rgb, false), SpectrumColor::nearest_rgb8(rgb, true));
            let is_bright = bright.1 < normal.1;
            let color = is! { is_bright, bright.0, normal.0 };
            assert_eq!(
                SpectrumAttribute::solid_rgb8(rgb),
                SpectrumAttribute::solid(color, is_bright)
            );
        }
        // other colors
        for (rgb, color) in [
            ([200, 30, 20], SpectrumColor::Red),
            ([90, 90, 250], SpectrumColor::Blue),
            ([240, 230, 60], SpectrumColor::Yellow),
            ([40, 40, 40], SpectrumColor::Black),
        ] {
            assert_eq!(SpectrumAttribute::solid_rgb8(rgb).paper(), color);
        }
    }
}
