//
//! Defines [`Spectrum48Picture`].
//

use crate::{ComputerSpectrum48 as S, Spectrum48BorderFrame, SpectrumAttribute, is};

#[doc = crate::_tags!(hw image)]
/// The picture that a television shows: the display and its border, in 16 colors.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct Spectrum48Picture),
    test_size_of(Spectrum48Picture = 101_376),
}]
/// Each pixel is an index in [`SpectrumColor::PALETTE_RGB8`][crate::SpectrumColor::PALETTE_RGB8].
/// It's 352×288, with the 256×192 pixels of the display in the middle.
///
/// # Example
/// ```
/// use devela_micros::{Spectrum48BorderFrame, Spectrum48Picture, SpectrumColor};
///
/// let mut picture = Spectrum48Picture::new();
/// let mut screen = [0; 6912]; // a .scr image
/// screen[0] = 0x80;
/// screen[6144] = 0b0100_0010; // bright red ink over black
/// assert!(picture.draw(&screen, &Spectrum48BorderFrame::new(SpectrumColor::Blue), false));
/// assert_eq!(picture.index_at(0, 0), Some(8 + SpectrumColor::Red as u8));
/// assert_eq!(picture.index_at(-1, 0), Some(SpectrumColor::Blue as u8));
/// assert_eq!(picture.index_at(-49, 0), None);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spectrum48Picture {
    pixels: [[u8; Self::WIDTH as usize]; Self::HEIGHT as usize],
}

impl Default for Spectrum48Picture {
    fn default() -> Self {
        Self::new()
    }
}

impl Spectrum48Picture {
    /// The width of the border at each side, and its height above and below.
    pub const BORDER: u16 = 48;
    /// The width in pixels.
    pub const WIDTH: u16 = S::SCREEN_WIDTH + Self::BORDER * 2;
    /// The height in pixels.
    pub const HEIGHT: u16 = S::SCREEN_HEIGHT + Self::BORDER * 2;

    /// Returns a black picture.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            pixels: [[0; Self::WIDTH as usize]; Self::HEIGHT as usize],
        }
    }

    /// Returns the rows of pixels, from top to bottom.
    #[must_use]
    pub const fn rows(&self) -> &[[u8; Self::WIDTH as usize]; Self::HEIGHT as usize] {
        &self.pixels
    }

    /// Returns the color at a position relative to the display,
    /// or `None` outside the picture.
    #[must_use]
    pub fn index_at(&self, x: i32, y: i32) -> Option<u8> {
        let border = i32::from(Self::BORDER);
        let row = self.pixels.get(usize::try_from(y + border).ok()?)?;
        row.get(usize::try_from(x + border).ok()?).copied()
    }

    /// Draws a screen in display memory order and its border, returning whether anything changed.
    ///
    /// Set `flash` during the half of the cycle where the ink and paper of the cells
    /// with that attribute are swapped.
    pub fn draw(
        &mut self,
        screen: &[u8; S::SCREEN_LEN as usize],
        border: &Spectrum48BorderFrame,
        flash: bool,
    ) -> bool {
        const LEFT: usize = Spectrum48Picture::BORDER as usize;
        const RIGHT: usize = LEFT + S::SCREEN_WIDTH as usize;
        let mut changed = false;
        for (i, row) in self.pixels.iter_mut().enumerate() {
            let mut line = [0; Self::WIDTH as usize];
            let y = i as i32 - i32::from(Self::BORDER);
            // the border has the same color in groups of 8 pixels
            for (group, pixels) in line.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                let x = (group * 8) as i32 - i32::from(Self::BORDER);
                pixels.fill(border.color_at(x, y).map_or(0, |color| color as u8));
            }
            if (0..i32::from(S::SCREEN_HEIGHT)).contains(&y) {
                draw_line(screen, y as u8, flash, &mut line[LEFT..RIGHT]);
            }
            is! { *row != line, { *row = line; changed = true; } }
        }
        changed
    }
}

/// Draws a line of the display.
fn draw_line(screen: &[u8; S::SCREEN_LEN as usize], y: u8, flash: bool, out: &mut [u8]) {
    let (Some(bitmap), Some(attrs)) = (S::bitmap_offset(0, y), S::attribute_offset(0, y >> 3))
    else {
        return;
    };
    let attrs = usize::from(S::SCREEN_BITMAP_LEN + attrs);
    for (column, pixels) in out.as_chunks_mut::<8>().0.iter_mut().enumerate() {
        let attr = SpectrumAttribute::from_u8(screen[attrs + column]);
        let bright = u8::from(attr.is_bright()) << 3;
        let colors = [attr.paper() as u8 | bright, attr.ink() as u8 | bright];
        let mut bits = screen[usize::from(bitmap) + column];
        is! { flash && attr.is_flash(), bits = !bits }
        for (i, pixel) in pixels.iter_mut().enumerate() {
            *pixel = colors[usize::from(bits >> (7 - i) & 1)];
        }
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use crate::SpectrumColor;

    #[test]
    fn same_as_the_rgb_lines() {
        let mut seed = 1_u32;
        let screen = core::array::from_fn(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 24) as u8
        });
        let mut picture = Spectrum48Picture::new();
        let border = Spectrum48BorderFrame::new(SpectrumColor::Cyan);
        for flash in [false, true] {
            assert!(picture.draw(&screen, &border, flash));
            assert!(!picture.draw(&screen, &border, flash));
            let mut line = [[0; 3]; 256];
            for y in 0..192 {
                assert!(S::screen_line_rgb8(&screen, y, flash, &mut line));
                for (x, rgb) in line.iter().enumerate() {
                    let index = picture.index_at(x as i32, i32::from(y)).unwrap();
                    assert_eq!(SpectrumColor::PALETTE_RGB8[usize::from(index)], *rgb);
                }
            }
        }
        for (x, y) in [(-48, -48), (303, 239), (-1, 100), (256, 0), (0, 192)] {
            assert_eq!(picture.index_at(x, y), Some(SpectrumColor::Cyan as u8));
        }
        assert_eq!([picture.index_at(304, 0), picture.index_at(0, 240)], [None; 2]);
    }
}
