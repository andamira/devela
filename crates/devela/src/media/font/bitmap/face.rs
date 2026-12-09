//
//! Defines [`FontBitmap`].
//

use crate::{FontBitmapView, FontBitmapWord, is};

#[doc = crate::_tags!(font)]
/// A monochrome bitmap font that measures and rasterizes its own glyphs.
#[doc = crate::_doc_meta!{
    location("media/font", trait FontBitmap),
}]
/// It gives every bitmap-font representation the same contract, so text can be
/// measured and drawn without knowing how the glyphs are stored.
///
/// All values are in font pixels. Positions are relative to the line top of
/// the glyph's pen position: `x` grows rightward from the pen, `y` grows
/// downward from the line top, and the baseline lies [`ascent`] below the line top.
/// One line box spans [`line_advance`] from its top.
///
/// Advances are given per glyph, so fixed-metric and proportional fonts share
/// the same contract. [`fixed_advance`] tells them apart.
///
/// The trait is object safe, so different font representations can be selected
/// at runtime through `&dyn FontBitmap`.
///
/// [`ascent`]: Self::ascent
/// [`line_advance`]: Self::line_advance
/// [`fixed_advance`]: Self::fixed_advance
pub trait FontBitmap {
    /// Returns the distance from the line top to the baseline.
    fn ascent(&self) -> u16;

    /// Returns the distance between consecutive line tops.
    ///
    /// This is the height of one line box, including any gap before the next line.
    fn line_advance(&self) -> u16;

    /// Returns the horizontal advance of the glyph that draws `c`.
    ///
    /// Characters without a glyph advance like the glyph drawn in their place.
    fn advance(&self, c: char) -> u16;

    /// Returns the advance shared by every glyph, or `None` if advances vary.
    fn fixed_advance(&self) -> Option<u16>;

    /// Calls `pixel(x, y)` for each set pixel of the glyph that draws `c`.
    ///
    /// Characters without a glyph use the font's fallback glyph.
    /// Returns `false` if there is no glyph to draw.
    fn glyph_pixels(&self, c: char, pixel: &mut dyn FnMut(i32, i32)) -> bool;
}

/// The ascent is the number of glyph rows above the baseline row,
/// and the line box spans `advance_y` rows.
///
/// Characters without a glyph are drawn with the `'?'` glyph, when present.
impl<T: Copy + Into<u64>> FontBitmap for FontBitmapWord<'_, T> {
    fn ascent(&self) -> u16 {
        self.baseline() as u16
    }
    fn line_advance(&self) -> u16 {
        self.advance_y() as u16
    }
    fn advance(&self, _c: char) -> u16 {
        self.advance_x() as u16
    }
    fn fixed_advance(&self) -> Option<u16> {
        Some(self.advance_x() as u16)
    }
    fn glyph_pixels(&self, c: char, pixel: &mut dyn FnMut(i32, i32)) -> bool {
        let Some(glyph) = self.glyph(c).or_else(|| self.glyph('?')) else {
            return false;
        };
        let mut bits: u64 = glyph.into();
        let bits_len = self.glyph_bits();
        is! { bits_len < 64, bits &= (1_u64 << bits_len) - 1 }
        let width = self.width() as u32;
        while bits != 0 {
            let bit = bits.trailing_zeros();
            bits &= bits - 1;
            pixel((bit % width) as i32, (bit / width) as i32);
        }
        true
    }
}

/// The glyph bitmap is placed by its bounds, relative to the font-wide ascent.
///
/// Characters without a glyph are drawn with the font's default character.
impl FontBitmap for FontBitmapView<'_> {
    fn ascent(&self) -> u16 {
        FontBitmapView::ascent(self)
    }
    fn line_advance(&self) -> u16 {
        FontBitmapView::line_advance(self)
    }
    fn advance(&self, _c: char) -> u16 {
        self.advance_x()
    }
    fn fixed_advance(&self) -> Option<u16> {
        Some(self.advance_x())
    }
    fn glyph_pixels(&self, c: char, pixel: &mut dyn FnMut(i32, i32)) -> bool {
        let Some(glyph) = self.glyph_or_default(c) else {
            return false;
        };
        let x0 = self.bounds().x() as i32;
        let y0 = FontBitmapView::ascent(self) as i32 - self.baseline_from_top();
        let width = glyph.width() as usize;
        for row in 0..glyph.height() as usize {
            let Some(bytes) = glyph.row(row) else { break };
            for col in 0..width {
                if bytes[col / 8] & (0x80 >> (col % 8)) != 0 {
                    pixel(x0 + col as i32, y0 + row as i32);
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use crate::Fonts;

    /// Collects the set pixels of a glyph into a `W×H` mask.
    fn mask<const W: usize, const H: usize>(font: &dyn FontBitmap, c: char) -> [[bool; W]; H] {
        let mut grid = [[false; W]; H];
        font.glyph_pixels(c, &mut |x, y| {
            if (0..W as i32).contains(&x) && (0..H as i32).contains(&y) {
                grid[y as usize][x as usize] = true;
            }
        });
        grid
    }

    #[test]
    fn word_metrics_span_the_line_box() {
        let font = Fonts::BIT_3_5;
        assert_eq!((font.ascent(), font.line_advance()), (4, 6));
        assert_eq!((font.advance('A'), font.fixed_advance()), (4, Some(4)));
        let font = Fonts::BIT_5_6;
        assert_eq!((font.ascent(), font.line_advance()), (5, 8));
    }
    #[test]
    fn word_glyph_pixels_match_the_glyph_bits() {
        let font = Fonts::BIT_3_5;
        let bits: u64 = font.glyph('1').unwrap().into();
        let mut expected = [[false; 3]; 5];
        for bit in 0..15 {
            expected[bit / 3][bit % 3] = bits & (1 << bit) != 0;
        }
        assert_eq!(mask::<3, 5>(&font, '1'), expected);
    }
    #[test]
    fn word_falls_back_to_the_question_mark() {
        let font = Fonts::BIT_3_5;
        assert_eq!(mask::<3, 5>(&font, '\u{F1}'), mask::<3, 5>(&font, '?'));
        assert_eq!(font.advance('\u{F1}'), font.advance('?'));
    }
    #[test]
    #[cfg(feature = "dvbf")]
    fn view_glyph_pixels_match_is_set() {
        let font = Fonts::TERMIVELA_8_16;
        assert_eq!((FontBitmap::ascent(&font), FontBitmap::line_advance(&font)), (12, 16));
        let glyph = font.glyph('A').unwrap();
        let mut expected = [[false; 8]; 16];
        for (y, row) in expected.iter_mut().enumerate() {
            for (x, set) in row.iter_mut().enumerate() {
                *set = glyph.is_set(x, y) == Some(true);
            }
        }
        assert_eq!(mask::<8, 16>(&font, 'A'), expected);
    }
}
