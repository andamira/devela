//
//! Character to glyph mapping: the `cmap` table.
//

use super::define::{u16_at, u32_at};
use crate::{FontGlyphId, Otf, OtfError, OtfTag, is, whilst};

impl<'a> Otf<'a> {
    /// Returns the glyph that stands for `c`, if the font maps it.
    ///
    /// A font draws [`FontGlyphId::NOTDEF`] for what it lacks.
    ///
    /// For now it only knows the characters up to `U+FFFF`.
    #[must_use]
    pub const fn glyph_id(&self, c: char) -> Option<FontGlyphId> {
        is! { c as u32 > 0xFFFF, return None }
        let code = c as u16;
        // Safe: `find_cmap` checked that the four arrays of `segments` fit.
        let table = self.cmap;
        let Some(segments) = u16_at(table, 6) else { return None };
        let segments = segments as usize / 2;

        // segments are sorted: find the first one that ends at or after `code`
        let (mut low, mut high) = (0, segments);
        while low < high {
            let middle = low + (high - low) / 2;
            match u16_at(table, 14 + middle * 2) {
                Some(end) if end < code => low = middle + 1,
                Some(_) => high = middle,
                None => return None,
            }
        }
        is! { low == segments, return None }

        let starts = 16 + segments * 2;
        let deltas = starts + segments * 2;
        let ranges = deltas + segments * 2;
        let (Some(start), Some(delta), Some(range)) = (
            u16_at(table, starts + low * 2),
            u16_at(table, deltas + low * 2),
            u16_at(table, ranges + low * 2),
        ) else {
            return None;
        };
        is! { code < start, return None }

        let glyph = if range == 0 {
            code.wrapping_add(delta)
        } else {
            // the range offset counts from where it is stored
            let at = (ranges + low * 2) as u64 + range as u64 + (code - start) as u64 * 2;
            is! { at + 2 > table.len() as u64, return None }
            match u16_at(table, at as usize) {
                Some(0) | None => return None,
                Some(glyph) => glyph.wrapping_add(delta),
            }
        };
        is! { glyph == 0 || glyph >= self.glyphs.count, return None }
        Some(FontGlyphId::new(glyph))
    }

    /// Returns the Unicode subtable in format 4, checking that its segments fit,
    /// or an empty slice if the font has none.
    pub(super) const fn find_cmap(&self) -> Result<&'a [u8], OtfError> {
        let bad = OtfError::BadTable(OtfTag::CMAP);
        let table = match self.required(OtfTag::CMAP, 4) {
            Ok(table) => table,
            Err(OtfError::MissingTable(_)) => return Ok(&[]),
            Err(e) => return Err(e),
        };
        let Some(records) = u16_at(table, 2) else { return Err(bad) };
        is! { 4 + records as u64 * 8 > table.len() as u64, return Err(bad) }

        let (mut chosen, mut best): (&[u8], u8) = (&[], 0);
        whilst! { i in 0..records as usize; {
            let at = 4 + i * 8;
            let (Some(platform), Some(encoding), Some(offset)) =
                (u16_at(table, at), u16_at(table, at + 2), u32_at(table, at + 4))
            else {
                return Err(bad);
            };
            // prefer the Windows Unicode subtable, then any Unicode one
            let rank = match (platform, encoding) {
                (3, 1) => 2,
                (0, _) => 1,
                _ => 0,
            };
            if rank > best {
                is! { offset as u64 > table.len() as u64, return Err(bad) }
                let (_, subtable) = table.split_at(offset as usize);
                if matches!(u16_at(subtable, 0), Some(4)) {
                    (chosen, best) = (subtable, rank);
                }
            }
        }}

        if !chosen.is_empty() {
            let Some(segments_x2) = u16_at(chosen, 6) else { return Err(bad) };
            // a header, a padding value, and four arrays of `segments` values
            let needed = 16 + segments_x2 as u64 / 2 * 8;
            is! { segments_x2 == 0 || segments_x2 % 2 != 0 || needed > chosen.len() as u64,
            return Err(bad) }
        }
        Ok(chosen)
    }
}
