//
//! Defines [`TermTile`].
//

use crate::{BrailleByte, Extent2, Octant, Quadrant, Sextant, is, unwrap};

#[doc = crate::_tags!(term image)]
/// A way of dividing a terminal cell into pixels.
#[doc = crate::_doc_meta!{
    location("sys/os/term/grid", enum TermTile),
    test_size_of2(TermTile = 1 align 1; niche Option),
}]
/// The pixels of a cell can only have two colors: its foreground and its background.
///
/// Cells are usually twice as tall as they're wide, so the pixels are
/// about square with `Half`, `Octant` and `Braille`.
///
/// See [`TermGrid::draw_indexed`][crate::TermGrid::draw_indexed].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TermTile {
    /// 1×2 pixels, as half blocks: `▀▄█`.
    ///
    /// It never loses colors, and practically every font has them.
    Half,
    /// 2×2 pixels, as quadrants: `▚`.
    Quadrant,
    /// 2×3 pixels, as sextants: `🬗`. They need Unicode 13.
    Sextant,
    /// 2×4 pixels, as octants: `𜶪`. They need Unicode 16.
    Octant,
    /// 2×4 pixels, as separate dots: `⢕`.
    ///
    /// The dots don't fill the cell, so the background is always left as it was.
    Braille,
}
impl TermTile {
    /// Returns the number of pixels of a cell, across and down.
    pub const fn pixels(self) -> Extent2<u32> {
        Extent2::new(match self {
            Self::Half => [1, 2],
            Self::Quadrant => [2, 2],
            Self::Sextant => [2, 3],
            Self::Octant | Self::Braille => [2, 4],
        })
    }
    /// Returns the bit of the pixel at column `x` and row `y` of the cell.
    pub(super) const fn bit(self, x: u32, y: u32) -> u8 {
        let [width, height] = self.pixels().dim;
        1 << ((width - 1 - x) * height + (height - 1 - y))
    }
    /// Returns the character with the given pixels in the foreground.
    pub(super) const fn encode(self, pattern: u8) -> char {
        match self {
            Self::Half => match pattern {
                0 => ' ',
                1 => '▄',
                2 => '▀',
                _ => '█',
            },
            Self::Quadrant => unwrap![some Quadrant::encode(pattern & 0xF)],
            Self::Sextant => unwrap![some Sextant::encode(pattern & 0x3F)],
            Self::Octant => Octant::encode(pattern),
            // A blank pattern isn't a space.
            Self::Braille => is! { pattern == 0, ' ', BrailleByte::encode(pattern) },
        }
    }
}
