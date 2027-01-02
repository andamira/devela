//
//! Horizontal metrics: the `hhea` and `hmtx` tables.
//

use super::define::u16_at;
use crate::{FontGlyphId, Otf, is};

/// # Metrics
///
/// In font units, as the font states them for horizontal text.
impl Otf<'_> {
    /// Returns the height of the font above the baseline.
    #[must_use]
    pub const fn ascent(&self) -> i16 {
        self.ascender
    }
    /// Returns the depth of the font below the baseline, usually positive.
    #[must_use]
    pub const fn descent(&self) -> i16 {
        self.descender.saturating_neg()
    }
    /// Returns the distance between the baselines of consecutive lines.
    #[must_use]
    pub const fn line_advance(&self) -> i32 {
        self.ascender as i32 - self.descender as i32 + self.line_gap as i32
    }

    /// Returns the distance from the origin of a glyph to that of the next one.
    ///
    /// Returns `None` if there's no such glyph.
    #[must_use]
    pub const fn advance_x(&self, glyph: FontGlyphId) -> Option<u16> {
        is! { glyph.get() >= self.count, return None }
        // the last full entry also stands for the glyphs after it
        let last = self.long_metrics - 1;
        let index = is![glyph.get() < last, glyph.get(), last];
        u16_at(self.hmtx, index as usize * 4)
    }

    /// Returns the distance from the origin of a glyph to its left side.
    ///
    /// Fonts usually make it match the left of the [`bounds`] of the outline.
    /// Where they differ in a TrueType font, shift the outline by their
    /// difference. [`CFF`][crate::OtfOutlineKind::Cff] outlines are already in
    /// place.
    ///
    /// Returns `None` if there's no such glyph, or the table lacks it.
    ///
    /// [`bounds`]: crate::OtfOutline::bounds
    #[must_use]
    pub const fn side_bearing_x(&self, glyph: FontGlyphId) -> Option<i16> {
        is! { glyph.get() >= self.count, return None }
        let (index, full) = (glyph.get() as u64, self.long_metrics as u64);
        // after the full entries, there's only one bearing for each glyph
        let at = is![index < full, index * 4 + 2, full * 4 + (index - full) * 2];
        is! { at + 2 > self.hmtx.len() as u64, return None }
        match u16_at(self.hmtx, at as usize) {
            Some(bearing) => Some(bearing.cast_signed()),
            None => None,
        }
    }
}
