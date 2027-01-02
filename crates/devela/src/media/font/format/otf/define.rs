//
//! Defines [`Otf`].
//

use crate::{ByteCursor, FontGlyphId, OtfError, OtfTag, Point2, is, whilst};

/// Reads from shared bytes, which `ByteCursor::at` alone can't infer.
type Cursor<'a> = ByteCursor<&'a [u8]>;

/// The bytes before the table records.
const HEADER_LEN: usize = 12;
/// The bytes of each table record.
const RECORD_LEN: usize = 16;

#[doc = crate::_tags!(font codec)]
/// An OpenType or TrueType font, borrowed from its bytes.
#[doc = crate::_doc_meta!{
    location("media/font/format/otf", struct Otf),
    test_size_of(Otf<'_> = {
        64: 112 align 8, 32: 64 align 4, 16a1: 43 align 1, 16a2: 44 align 2,
    }; niche Option),
}]
/// [`parse`][Self::parse] checks what every later query relies on,
/// so that a damaged font fails there instead of misbehaving afterwards.
/// No input makes it panic.
///
/// Positions are in the units of the font, [`units_per_em`] of them to the em,
/// with `y` growing upwards.
///
/// A character becomes a glyph with [`glyph_id`][Self::glyph_id], and a glyph a
/// path with [`outline`][Self::outline].
///
/// For now it reads fonts with TrueType outlines.
///
/// [`units_per_em`]: Self::units_per_em
#[must_use]
#[derive(Clone, Copy, Debug)]
pub struct Otf<'a> {
    /// The whole font: table offsets count from its start.
    data: &'a [u8],
    pub(super) glyphs: Glyphs<'a>,
    pub(super) hmtx: &'a [u8],
    /// The character map in format 4, empty if the font has none.
    pub(super) cmap: &'a [u8],
    tables: u16,
    /// The glyphs with a full entry in `hmtx`, at least one.
    pub(super) long_metrics: u16,
    pub(super) ascender: i16,
    pub(super) descender: i16,
    pub(super) line_gap: i16,
    units_per_em: u16,
    /// `x_min, y_min, x_max, y_max`.
    bounds: [i16; 4],
}

/// Where the data of each glyph is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Glyphs<'a> {
    loca: &'a [u8],
    glyf: &'a [u8],
    pub(super) count: u16,
    /// Whether `loca` holds `u32` offsets, instead of halved `u16` ones.
    long_loca: bool,
}

impl<'a> Glyphs<'a> {
    /// Returns the `glyf` data of the glyph at `glyph`, if it can be found.
    pub(super) const fn data(&self, glyph: FontGlyphId) -> Option<&'a [u8]> {
        is! { glyph.get() >= self.count, return None }
        let index = glyph.get() as usize;
        let (start, end) = if self.long_loca {
            match (u32_at(self.loca, index * 4), u32_at(self.loca, index * 4 + 4)) {
                (Some(start), Some(end)) => (start, end),
                _ => return None,
            }
        } else {
            match (u16_at(self.loca, index * 2), u16_at(self.loca, index * 2 + 2)) {
                (Some(start), Some(end)) => (start as u32 * 2, end as u32 * 2),
                _ => return None,
            }
        };
        is! { start > end, return None }
        slice_at(self.glyf, start, end - start)
    }
}

impl<'a> Otf<'a> {
    /// Reads the font in `data`.
    ///
    /// It needs the `head`, `maxp`, `loca`, `glyf`, `hhea` and `hmtx` tables,
    /// and reads `cmap` if it's there.
    pub const fn parse(data: &'a [u8]) -> Result<Self, OtfError> {
        let mut cursor = Cursor::new(data);
        let Some(version) = cursor.take_4() else { return Err(OtfError::NotSfnt) };
        match &version {
            [0, 1, 0, 0] | b"true" => {}
            b"OTTO" | b"ttcf" => return Err(OtfError::Unsupported),
            _ => return Err(OtfError::NotSfnt),
        }
        let Some(tables) = cursor.take_u16_be() else {
            return Err(OtfError::Truncated);
        };
        // in `u64` since it can overflow a 16-bit `usize`
        let directory = HEADER_LEN as u64 + tables as u64 * RECORD_LEN as u64;
        is! { (data.len() as u64) < directory, return Err(OtfError::Truncated) }

        let mut font = Self {
            data,
            glyphs: Glyphs { loca: &[], glyf: &[], count: 0, long_loca: false },
            hmtx: &[],
            cmap: &[],
            tables,
            long_metrics: 0,
            ascender: 0,
            descender: 0,
            line_gap: 0,
            units_per_em: 0,
            bounds: [0; 4],
        };

        /* head */

        let head = match font.required(OtfTag::HEAD, 54) {
            Ok(table) => table,
            Err(e) => return Err(e),
        };
        let bad_head = OtfError::BadTable(OtfTag::HEAD);
        is! { !matches!(u32_at(head, 12), Some(0x5F0F_3CF5)), return Err(bad_head) }
        font.units_per_em = match u16_at(head, 18) {
            Some(units @ 16..=16_384) => units,
            _ => return Err(bad_head),
        };
        whilst! { i in 0..4; {
            let Some(bound) = u16_at(head, 36 + i * 2) else { return Err(bad_head) };
            font.bounds[i] = bound.cast_signed();
        }}
        font.glyphs.long_loca = match u16_at(head, 50) {
            Some(0) => false,
            Some(1) => true,
            _ => return Err(bad_head),
        };

        /* maxp */

        let maxp = match font.required(OtfTag::MAXP, 6) {
            Ok(table) => table,
            Err(e) => return Err(e),
        };
        font.glyphs.count = match u16_at(maxp, 4) {
            Some(glyphs @ 1..) => glyphs,
            _ => return Err(OtfError::BadTable(OtfTag::MAXP)),
        };

        /* loca, glyf */

        // one offset per glyph, and one more to end the last
        let entry = is![font.glyphs.long_loca, 4, 2];
        let loca_len = (font.glyphs.count as u64 + 1) * entry;
        is! { loca_len > usize::MAX as u64, return Err(OtfError::BadTable(OtfTag::LOCA)) }
        font.glyphs.loca = match font.required(OtfTag::LOCA, loca_len as usize) {
            Ok(table) => table,
            Err(e) => return Err(e),
        };
        font.glyphs.glyf = match font.required(OtfTag::GLYF, 0) {
            Ok(table) => table,
            Err(e) => return Err(e),
        };

        /* hhea, hmtx */

        let hhea = match font.required(OtfTag::HHEA, 36) {
            Ok(table) => table,
            Err(e) => return Err(e),
        };
        let bad_hhea = OtfError::BadTable(OtfTag::HHEA);
        let (Some(ascender), Some(descender), Some(line_gap), Some(long_metrics @ 1..)) =
            (u16_at(hhea, 4), u16_at(hhea, 6), u16_at(hhea, 8), u16_at(hhea, 34))
        else {
            return Err(bad_hhea);
        };
        font.ascender = ascender.cast_signed();
        font.descender = descender.cast_signed();
        font.line_gap = line_gap.cast_signed();
        font.long_metrics = long_metrics;
        let metrics_len = long_metrics as u64 * 4;
        is! { metrics_len > usize::MAX as u64, return Err(OtfError::BadTable(OtfTag::HMTX)) }
        font.hmtx = match font.required(OtfTag::HMTX, metrics_len as usize) {
            Ok(table) => table,
            Err(e) => return Err(e),
        };

        /* cmap */

        font.cmap = match font.find_cmap() {
            Ok(subtable) => subtable,
            Err(e) => return Err(e),
        };
        Ok(font)
    }

    /* tables */

    /// Returns the number of tables in the font.
    #[must_use]
    pub const fn table_count(&self) -> u16 {
        self.tables
    }
    /// Returns the tag of the table at `index` in the directory.
    #[must_use]
    pub const fn table_tag(&self, index: u16) -> Option<OtfTag> {
        is! { index >= self.tables, return None }
        let mut cursor = Cursor::at(self.data, HEADER_LEN + index as usize * RECORD_LEN);
        match cursor.take_4() {
            Some(bytes) => Some(OtfTag::new(bytes)),
            None => None,
        }
    }
    /// Returns the bytes of the table named `tag`.
    ///
    /// Returns `None` if the font lacks it, or it reaches past the data.
    #[must_use]
    pub const fn table(&self, tag: OtfTag) -> Option<&'a [u8]> {
        match self.required(tag, 0) {
            Ok(table) => Some(table),
            Err(_) => None,
        }
    }

    /* metrics */

    /// Returns the number of glyphs, which is at least one.
    #[must_use]
    pub const fn glyph_count(&self) -> u16 {
        self.glyphs.count
    }
    /// Returns the size of the em square in font units, from `16` to `16384`.
    #[must_use]
    pub const fn units_per_em(&self) -> u16 {
        self.units_per_em
    }
    /// Returns the lower left and upper right corners
    /// of the box that holds every glyph, as the font states it.
    pub const fn bounds(&self) -> [Point2<i16>; 2] {
        let [x_min, y_min, x_max, y_max] = self.bounds;
        [Point2::new([x_min, y_min]), Point2::new([x_max, y_max])]
    }

    /* glyphs */

    /// Returns the `glyf` data of a glyph, which is empty for a blank one,
    /// like a space.
    ///
    /// Returns `None` if there's no such glyph, or its offsets make no sense.
    #[must_use]
    pub const fn glyph_data(&self, glyph: FontGlyphId) -> Option<&'a [u8]> {
        self.glyphs.data(glyph)
    }

    /* private */

    /// Returns the table named `tag`, with at least `min_len` bytes.
    pub(super) const fn required(&self, tag: OtfTag, min_len: usize) -> Result<&'a [u8], OtfError> {
        let [a, b, c, d] = tag.bytes();
        whilst! { i in 0..self.tables as usize; {
            let mut cursor = Cursor::at(self.data, HEADER_LEN + i * RECORD_LEN);
            // tag, checksum, offset, length
            let (Some(found), Some(_), Some(offset), Some(len)) = (
                cursor.take_4(),
                cursor.take_u32_be(),
                cursor.take_u32_be(),
                cursor.take_u32_be(),
            ) else {
                return Err(OtfError::Truncated);
            };
            if found[0] == a && found[1] == b && found[2] == c && found[3] == d {
                return match slice_at(self.data, offset, len) {
                    Some(table) if table.len() >= min_len => Ok(table),
                    _ => Err(OtfError::BadTable(tag)),
                };
            }
        }}
        Err(OtfError::MissingTable(tag))
    }
}

/* helpers */

pub(super) const fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Cursor::at(bytes, at).take_u16_be()
}
pub(super) const fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Cursor::at(bytes, at).take_u32_be()
}
/// Returns `len` bytes from `offset`, if they all exist.
const fn slice_at(bytes: &[u8], offset: u32, len: u32) -> Option<&[u8]> {
    // in `u64` so that nothing overflows, whatever the pointer width
    is! { offset as u64 + len as u64 > bytes.len() as u64, return None }
    let (_, rest) = bytes.split_at(offset as usize);
    let (slice, _) = rest.split_at(len as usize);
    Some(slice)
}
