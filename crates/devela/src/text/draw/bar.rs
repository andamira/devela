//
//! Defines [`TextBar`].
//
// TOC
// - struct TextBar
// - impl presets
// - impl core
// - tests

use crate::{Slice, Str, is, unwrap};

#[doc = crate::_tags!(text symb)]
/// A run of text cells filled in proportion to `done / total`.
#[doc = crate::_doc_meta!{
    location("text/draw", struct TextBar),
    #[cfg(target_pointer_width = "32")]
    test_size_of(TextBar = 16|128; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(TextBar = 24|192; niche Option),
}]
/// Its glyphs play three roles:
/// - `fill`: a completely filled cell.
/// - `track`: a completely empty cell.
/// - `partial`: the glyphs of the boundary cell, in ascending order.
///   `partial[k]` shows when the boundary cell is filled by at least
///   `k / partial.len()` and by less than `(k + 1) / partial.len()`.
///
/// Including the track glyph as `partial[0]` gives a proportional ramp, where nothing
/// shows until the first step ([`EIGHTHS`][Self::EIGHTHS], [`DIGITS`][Self::DIGITS]).
/// Leaving it out gives a head that is always visible ([`ARROW`][Self::ARROW]).
/// An empty `partial` fills whole cells only ([`SHADE`][Self::SHADE]).
/// A vertical ramp over a single cell is a gauge ([`LEVELS`][Self::LEVELS]).
///
/// The fill rounds down, so the run is full only when `done >= total`.
/// A `done` above `total` counts as `total`, and a `total` of zero counts as complete.
///
/// Every glyph is assumed to take one terminal column. Some fonts and terminals
/// draw block elements and braille as two columns (East Asian Ambiguous width).
///
/// # Example
/// ```
/// # use devela::TextBar;
/// let mut buf = [0u8; 64];
/// assert_eq!(TextBar::EIGHTHS.to_str(&mut buf, 4, 13, 32), Ok("█▋  "));
/// assert_eq!(TextBar::DIGITS.to_str(&mut buf, 5, 47, 100), Ok("##3  "));
/// assert_eq!(TextBar::ARROW.to_str(&mut buf, 6, 3, 6), Ok("===>  "));
/// ```
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextBar<'a> {
    fill: char,
    track: char,
    partial: &'a [char],
}

/// # Presets
impl TextBar<'static> {
    /// Left eighth blocks over a blank track: `███▍    `.
    pub const EIGHTHS: Self = Self::new('█', ' ', &[' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉']);

    /// ASCII digits over a blank track: `###4    `.
    ///
    /// The ASCII fallback of Python's `tqdm`.
    pub const DIGITS: Self =
        Self::new('#', ' ', &[' ', '1', '2', '3', '4', '5', '6', '7', '8', '9']);

    /// An ASCII arrow head over a blank track: `===>    `.
    pub const ARROW: Self = Self::new('=', ' ', &['>']);

    /// Whole full blocks over a shaded track: `███░░░░░`.
    pub const SHADE: Self = Self::new('█', '░', &[]);

    /// Lower eighth blocks, for a single cell: ` ▁▂▃▄▅▆▇█`.
    pub const LEVELS: Self = Self::new('█', ' ', &[' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇']);
}

#[rustfmt::skip]
impl<'a> TextBar<'a> {
    /// Returns a bar from its fill, track and boundary glyphs.
    pub const fn new(fill: char, track: char, partial: &'a [char]) -> Self {
        Self { fill, track, partial }
    }

    /// Returns the glyph of a full cell.
    #[must_use]
    pub const fn fill(&self) -> char { self.fill }
    /// Returns the glyph of an empty cell.
    #[must_use]
    pub const fn track(&self) -> char { self.track }
    /// Returns the glyphs of the boundary cell, in ascending order.
    #[must_use]
    pub const fn partial(&self) -> &'a [char] { self.partial }

    /// Returns `self` with another glyph for full cells.
    pub const fn with_fill(self, fill: char) -> Self { Self { fill, ..self } }
    /// Returns `self` with another glyph for empty cells.
    pub const fn with_track(self, track: char) -> Self { Self { track, ..self } }
    /// Returns `self` with other glyphs for the boundary cell.
    pub const fn with_partial<'b>(self, partial: &'b [char]) -> TextBar<'b> {
        TextBar { fill: self.fill, track: self.track, partial }
    }

    /// Returns the number of fill positions per cell.
    ///
    /// This is the length of `partial`, or 1 if it is empty.
    #[must_use]
    pub const fn steps(&self) -> u64 {
        if self.partial.is_empty() { 1 } else { self.partial.len() as u64 }
    }

    /// Returns the number of full cells and the index of the boundary glyph.
    ///
    /// The index is `None` when the run is full, or when `partial` is empty.
    #[must_use]
    pub const fn split(&self, cells: u16, done: u64, total: u64) -> (u16, Option<usize>) {
        is! { cells == 0, return (0, None) }
        // the same remap as `Scale::mul_div_floor`, in u128 so it can't overflow
        let steps = self.steps() as u128;
        let units = cells as u128 * steps;
        let filled = if total == 0 || done >= total {
            units
        } else {
            done as u128 * units / total as u128
        };
        let full = (filled / steps) as u16;
        is! { full >= cells || self.partial.is_empty(), return (full, None) }
        (full, Some((filled % steps) as usize))
    }

    /// Returns the glyph of cell `index` in a run of `cells`.
    #[must_use]
    pub const fn glyph_at(&self, index: u16, cells: u16, done: u64, total: u64) -> char {
        let (full, boundary) = self.split(cells, done, total);
        self.glyph_of(index, full, boundary)
    }

    /// Returns the number of UTF-8 bytes in a run of `cells`.
    #[must_use]
    pub const fn len(&self, cells: u16, done: u64, total: u64) -> usize {
        let (full, boundary) = self.split(cells, done, total);
        let mut len = 0;
        let mut i = 0;
        while i < cells {
            len += self.glyph_of(i, full, boundary).len_utf8();
            i += 1;
        }
        len
    }

    /// Writes a run of `cells` into `buf`, as UTF-8.
    ///
    /// Returns the number of bytes written.
    ///
    /// # Errors
    /// Returns the required length if `buf` is too small, writing nothing.
    pub const fn write_to(&self, buf: &mut [u8], cells: u16, done: u64, total: u64)
        -> Result<usize, usize> {
        let needed = self.len(cells, done, total);
        is! { buf.len() < needed, return Err(needed) }
        let (full, boundary) = self.split(cells, done, total);
        let mut pos = 0;
        let mut i = 0;
        while i < cells {
            let glyph = self.glyph_of(i, full, boundary);
            let (_, rest) = buf.split_at_mut(pos);
            pos += glyph.encode_utf8(rest).len();
            i += 1;
        }
        Ok(pos)
    }

    /// Writes a run of `cells` into `buf`.
    ///
    /// Returns the written string slice.
    ///
    /// # Errors
    /// Returns the required length if `buf` is too small, writing nothing.
    pub const fn to_str<'b>(&self, buf: &'b mut [u8], cells: u16, done: u64, total: u64)
        -> Result<&'b str, usize> {
        let len = unwrap![ok? self.write_to(buf, cells, done, total)];
        let slice = Slice::range_to(buf, len);
        cfg_select! {
            all(feature = "unsafe_str", not(feature = "safe_text")) => {
                // SAFETY: `write_to` only writes whole UTF-8 encoded scalars.
                unsafe { Ok(Str::from_utf8_unchecked(slice)) }
            }
            _ => Ok(unwrap![ok_guaranteed_or_ub Str::from_utf8(slice)]),
        }
    }

    /* private */

    const fn glyph_of(&self, index: u16, full: u16, boundary: Option<usize>) -> char {
        if index < full {
            self.fill
        } else if index == full {
            match boundary { Some(k) => self.partial[k], None => self.track }
        } else {
            self.track
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::TextBar;

    /// Asserts the run of a bar, written into a stack buffer.
    macro_rules! assert_bar {
        ($bar:expr, $cells:expr, $done:expr, $total:expr, $expected:expr) => {
            let mut buf = [0u8; 256];
            assert_eq!($bar.to_str(&mut buf, $cells, $done, $total), Ok($expected));
        };
    }

    #[test]
    fn eighths() {
        let b = TextBar::EIGHTHS;
        assert_bar!(b, 4, 0, 32, "    ");
        assert_bar!(b, 4, 1, 32, "▏   ");
        assert_bar!(b, 4, 7, 32, "▉   ");
        assert_bar!(b, 4, 8, 32, "█   ");
        assert_bar!(b, 4, 13, 32, "█▋  ");
        assert_bar!(b, 4, 31, 32, "███▉");
        assert_bar!(b, 4, 32, 32, "████");
    }
    #[test]
    fn never_full_before_done() {
        let b = TextBar::EIGHTHS;
        assert_bar!(b, 10, u64::MAX - 1, u64::MAX, "█████████▉");
        assert_bar!(b, 10, 999_999, 1_000_000, "█████████▉");
    }
    #[test]
    fn clamps_and_empty_total() {
        let b = TextBar::DIGITS;
        assert_bar!(b, 3, 9, 3, "###");
        assert_bar!(b, 3, 0, 0, "###");
        assert_bar!(b, 0, 1, 2, "");
    }
    #[test]
    fn heads_and_whole_cells() {
        assert_bar!(TextBar::DIGITS, 5, 47, 100, "##3  ");
        assert_bar!(TextBar::ARROW, 6, 0, 6, ">     ");
        assert_bar!(TextBar::ARROW, 6, 3, 6, "===>  ");
        assert_bar!(TextBar::ARROW, 6, 6, 6, "======");
        assert_bar!(TextBar::SHADE, 6, 5, 6, "█████░");
    }
    #[test]
    fn one_cell_gauge() {
        let expected = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        for (done, glyph) in expected.into_iter().enumerate() {
            assert_eq!(TextBar::LEVELS.glyph_at(0, 1, done as u64, 8), glyph);
        }
    }
    #[test]
    fn customized() {
        let b = TextBar::ARROW.with_fill('-').with_track('.').with_partial(&['o']);
        assert_bar!(b, 5, 2, 5, "--o..");
        assert_eq!(b.steps(), 1);
        assert_eq!(TextBar::SHADE.steps(), 1);
        assert_eq!(TextBar::EIGHTHS.steps(), 8);
    }
    #[test]
    fn write_needs_room() {
        let mut buf = [b'!'; 5];
        assert_eq!(TextBar::EIGHTHS.len(2, 2, 2), 6);
        assert_eq!(TextBar::EIGHTHS.write_to(&mut buf, 2, 2, 2), Err(6));
        assert_eq!(&buf, b"!!!!!");
        assert_eq!(TextBar::EIGHTHS.write_to(&mut buf, 1, 2, 2), Ok(3));
    }
    #[test]
    fn split() {
        let b = TextBar::EIGHTHS;
        assert_eq!(b.split(4, 13, 32), (1, Some(5)));
        assert_eq!(b.split(4, 32, 32), (4, None));
        assert_eq!(TextBar::SHADE.split(4, 3, 4), (3, None));
    }
    const _CONST: Result<usize, usize> = {
        let mut buf = [0u8; 8];
        TextBar::ARROW.write_to(&mut buf, 4, 1, 2)
    };
}
