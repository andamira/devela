//
//! Defines [`SpectrumPixelCanvas`].
//

#[cfg(feature = "image")]
use crate::CanvasRaster;
use crate::{Canvas, CanvasRead, Extent2, Position2, RegionS2, is, whilst};
use crate::{SpectrumAttrCanvas, SpectrumAttribute};

#[doc = crate::_tags!(hw image)]
/// A [`Canvas`] over the 256×192 pixels of a ZX Spectrum display, and its attributes.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum", struct SpectrumPixelCanvas),
    #[cfg(target_pointer_width = "16")]
    test_size_of(SpectrumPixelCanvas<'_> = 4|32; niche Option),
    #[cfg(target_pointer_width = "32")]
    test_size_of(SpectrumPixelCanvas<'_> = 8|64; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(SpectrumPixelCanvas<'_> = 16|128; niche Option),
}]
/// The display has two resolutions: a pixel only chooses between ink and paper,
/// and an attribute gives both colors to the 8×8 pixels of its cell.
/// - As a canvas its colors are `bool`: `true` for ink. It never changes the attributes.
/// - [`attrs`][Self::attrs] is the canvas of the attributes. It never changes the pixels.
/// - [`set_cell`][Self::set_cell] and [`paint_cells`][Self::paint_cells] change both.
/// - [`paint_levels`][Self::paint_levels] fills the display with smooth dithered colors.
///
/// Writes are ordinary memory writes. Pixels and cells outside the display are ignored.
///
/// # Example
/// ```
/// use devela_micros::{SpectrumAttribute as Attr, SpectrumColor as Color, SpectrumPixelCanvas};
///
/// let mut screen = [0_u8; 6912]; // a .scr image: bitmap, then attributes
/// let mut canvas = SpectrumPixelCanvas::new(&mut screen);
/// canvas.attrs().fill(Attr::new(Color::White, Color::Black));
/// canvas.set(9, 1, true);
/// canvas.set_cell(31, 23, [0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55]);
/// assert_eq!((canvas.get(9, 1), canvas.get(10, 1)), (Some(true), Some(false)));
/// assert_eq!((canvas.get(254, 191), canvas.get(255, 191)), (Some(false), Some(true)));
/// ```
#[derive(Debug)]
pub struct SpectrumPixelCanvas<'a> {
    bitmap: &'a mut [u8; 6144],
    attrs: &'a mut [u8; 768],
}

impl<'a> SpectrumPixelCanvas<'a> {
    /// The width in pixels.
    pub const WIDTH: u16 = 256;
    /// The height in pixels.
    pub const HEIGHT: u8 = 192;

    /// Borrows a whole display: the 6144-byte bitmap, then the attributes.
    ///
    /// It can be the display itself (see `ComputerSpectrum48::screen_mut`),
    /// a `.scr` image, or any other buffer.
    #[must_use]
    pub const fn new(screen: &'a mut [u8; 6912]) -> Self {
        if let Some((bitmap, attrs)) = screen.split_first_chunk_mut::<6144>()
            && let Some(attrs) = attrs.first_chunk_mut::<768>()
        {
            return Self { bitmap, attrs };
        }
        unreachable!()
    }

    /// Returns the bitmap bytes, in the order of the display memory.
    #[must_use]
    pub const fn bitmap(&self) -> &[u8; 6144] {
        self.bitmap
    }
    /// Returns the bitmap bytes, in the order of the display memory, for direct writes.
    #[must_use]
    pub const fn bitmap_mut(&mut self) -> &mut [u8; 6144] {
        self.bitmap
    }
    /// Returns the canvas of the 32×24 attributes.
    #[must_use]
    pub const fn attrs(&mut self) -> SpectrumAttrCanvas<'_> {
        SpectrumAttrCanvas::new(self.attrs)
    }

    /* pixels */

    /// Returns whether the pixel at `x`, `y` is ink, or `None` outside the display.
    #[must_use]
    pub const fn get(&self, x: u8, y: u8) -> Option<bool> {
        is! { y >= Self::HEIGHT, return None }
        Some(self.bitmap[Self::offset(x >> 3, y)] & (0x80 >> (x & 7)) != 0)
    }
    /// Sets the pixel at `x`, `y` to ink or paper. Pixels outside the display are ignored.
    pub const fn set(&mut self, x: u8, y: u8, ink: bool) {
        is! { y >= Self::HEIGHT, return }
        let (byte, mask) = (&mut self.bitmap[Self::offset(x >> 3, y)], 0x80 >> (x & 7));
        *byte = is![ink, *byte | mask, *byte & !mask];
    }
    /// Sets every pixel to ink or paper.
    pub const fn fill(&mut self, ink: bool) {
        let byte = is![ink, 0xFF, 0];
        whilst! { i in 0..6144; { self.bitmap[i] = byte; }}
    }

    /* cells */

    /// Sets the pixels of the cell at `column`, `row`, from top to bottom.
    ///
    /// The highest bit is the pixel at the left. Cells outside the display are ignored.
    pub const fn set_cell(&mut self, column: u8, row: u8, lines: [u8; 8]) {
        is! { column >= 32 || row >= 24, return }
        // Consecutive lines of a cell are 256 bytes apart.
        let mut i = Self::offset(column, row << 3);
        whilst! { y in 0..8; {
            self.bitmap[i] = lines[y];
            i += 256;
        }}
    }
    /// Sets the pixels and the attribute of every cell from its `column` and `row`, row by row.
    pub fn paint_cells(&mut self, mut paint: impl FnMut(u8, u8) -> ([u8; 8], SpectrumAttribute)) {
        let (mut column, mut row) = (0, 0);
        whilst! { i in 0..768; {
            let (lines, attr) = paint(column, row);
            self.set_cell(column, row, lines);
            self.attrs[i] = attr.to_u8();
            column += 1;
            is! { column == 32, { column = 0; row += 1; } }
        }}
    }

    /// Paints smooth levels over the whole display, mixing the two colors of each cell.
    ///
    /// The colors form a cycle of 16. A level has a color in its high 4 bits, and how much
    /// of the next one to mix in its low 4 bits.
    ///
    /// - `level` receives the `column` and `row` of a corner between cells, from `(0, 0)` to
    ///   `(32, 24)`, and returns its level. It's called 825 times, in order, row by row.
    /// - `attr` receives the `column`, `row` and lower color of a cell, and returns
    ///   its attribute, with the lower color as the paper and the next one as the ink.
    ///
    /// The levels of the pixels are interpolated from the corners of their cell, so they
    /// only cost a few additions, and turned into ink or paper with an ordered dithering.
    ///
    /// The levels aren't cyclic between corners: the way from 255 to 0 goes through all the
    /// colors. In a cell only two can be shown, those in the middle of its levels, so the levels
    /// should vary slowly. Differences over 200 in the same cell give wrong pixels.
    ///
    /// # Example
    /// ```
    /// use devela_micros::{SpectrumAttribute as Attr, SpectrumColor as Color, SpectrumPixelCanvas};
    ///
    /// let mut screen = [0_u8; 6912];
    /// // from black at the left to bright blue at the right
    /// SpectrumPixelCanvas::new(&mut screen).paint_levels(
    ///     |column, _| column / 2,
    ///     |_, _, _| Attr::new(Color::Blue, Color::Black).bright(),
    /// );
    /// let ink = |bytes: &[u8]| bytes.iter().map(|b| b.count_ones()).sum::<u32>();
    /// assert_eq!([ink(&screen[..1]), ink(&screen[31..32])], [0, 8]);
    /// ```
    #[allow(clippy::explicit_counter_loop, reason = "counting in u8 is cheaper than in usize")]
    pub fn paint_levels(
        &mut self,
        mut level: impl FnMut(u8, u8) -> u8,
        mut attr: impl FnMut(u8, u8, u8) -> SpectrumAttribute,
    ) {
        // The levels of the corners over the current row of cells.
        let mut above = [0; 33];
        let mut column = 0;
        for corner in &mut above {
            *corner = level(column, 0);
            column += 1;
        }
        let mut i = 0;
        let mut row = 0;
        while row < 24 {
            let mut left = [above[0], level(0, row + 1)];
            let mut column = 0;
            while column < 32 {
                // The corners below replace those above, once these are used.
                above[column as usize] = left[1];
                column += 1;
                let right = [above[column as usize], level(column, row + 1)];
                let (color, lines) = Self::dither([left[0], right[0], left[1], right[1]]);
                self.set_cell(column - 1, row, lines);
                self.attrs[i] = attr(column - 1, row, color).to_u8();
                i += 1;
                left = right;
            }
            above[32] = left[1];
            row += 1;
        }
    }

    /// Dithers a cell from the levels of its corners, in reading order.
    ///
    /// Returns the lower of the two colors it mixes, and its pixels.
    /// See [`paint_levels`][Self::paint_levels].
    #[must_use]
    pub const fn dither(corners: [u8; 4]) -> (u8, [u8; 8]) {
        /// The thresholds of a 4×4 ordered dithering (Bayer).
        const BAYER: [[i8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

        // The extremes of an interpolated cell are in its corners.
        let (mut low, mut high) = (corners[0], corners[0]);
        whilst! { i in 1..4; {
            is! { corners[i] < low, low = corners[i] }
            is! { corners[i] > high, high = corners[i] }
        }}
        // The two colors with the middle level between them.
        let paper = (low + ((high - low) >> 1)) & 0xF0;

        // The levels over the paper, and their steps, with 8 bits of fraction,
        // so that comparing a level only needs its high byte.
        let [a, b, c, d] = corners;
        let mut start = ((a.wrapping_sub(paper) as u16) << 8 | 0x80) as i16;
        let mut step = (b as i16 - a as i16) << 5;
        let start_step = (c as i16 - a as i16) << 5;
        let step_step = ((d as i16 - c as i16) - (b as i16 - a as i16)) << 2;

        let mut lines = [0; 8];
        whilst! { y in 0..8; {
            let thresholds = &BAYER[y & 3];
            let (mut level, mut line) = (start, 0);
            let mut half = 0_u8;
            while half < 2 {
                whilst! { x in 0..4; {
                    line = line << 1 | ((level >> 8) as i8 > thresholds[x]) as u8;
                    level = level.wrapping_add(step);
                }}
                half += 1;
            }
            lines[y] = line;
            start = start.wrapping_add(start_step);
            step = step.wrapping_add(step_step);
        }}
        (paper >> 4, lines)
    }

    /// The offset of a bitmap byte. Expects `column < 32` and `y < 192`.
    const fn offset(column: u8, y: u8) -> usize {
        // The high byte is the third and the line of the cell, and the low byte the rest.
        let high = (y & 0xC0) >> 3 | (y & 7);
        let low = (y & 0x38) << 2 | column;
        u16::from_be_bytes([high, low]) as usize
    }
}

impl Canvas for SpectrumPixelCanvas<'_> {
    type Unit = u32;
    type Color = bool;
    type Error = !;

    fn canvas_extent(&self) -> Extent2<u32> {
        Extent2::new([Self::WIDTH as u32, Self::HEIGHT as u32])
    }
    fn canvas_clear(&mut self, ink: bool) -> Result<(), !> {
        self.fill(ink);
        Ok(())
    }
    fn canvas_set_color(&mut self, pos: Position2<u32>, ink: bool) -> Result<(), !> {
        if pos.x() < Self::WIDTH as u32 && pos.y() < Self::HEIGHT as u32 {
            self.set(pos.x() as u8, pos.y() as u8, ink);
        }
        Ok(())
    }
    fn canvas_fill_region(&mut self, region: RegionS2<u32>, ink: bool) -> Result<(), !> {
        let (w, h) = (Self::WIDTH as u32, Self::HEIGHT as u32);
        let (x0, x1) = (region.x().min(w) as u16, region.x().saturating_add(region.w()).min(w));
        let (y0, y1) = (region.y().min(h) as u8, region.y().saturating_add(region.h()).min(h));
        is! { x0 >= x1 as u16, return Ok(()) }
        // The first and last bytes can be partial.
        let (first, last) = ((x0 >> 3) as u8, ((x1 - 1) >> 3) as u8);
        let (first_mask, last_mask) = (0xFF_u8 >> (x0 & 7), 0xFF_u8 << (7 - ((x1 - 1) & 7)));
        whilst! { y in y0,..y1 as u8; {
            let start = Self::offset(0, y);
            whilst! { column in first,..last + 1; {
                let mut mask = 0xFF;
                is! { column == first, mask &= first_mask }
                is! { column == last, mask &= last_mask }
                let byte = &mut self.bitmap[start + column as usize];
                *byte = is![ink, *byte | mask, *byte & !mask];
            }}
        }}
        Ok(())
    }
}
impl CanvasRead for SpectrumPixelCanvas<'_> {
    fn canvas_get_color(&self, pos: Position2<u32>) -> Result<bool, !> {
        if pos.x() < Self::WIDTH as u32 && pos.y() < Self::HEIGHT as u32 {
            Ok(self.get(pos.x() as u8, pos.y() as u8) == Some(true))
        } else {
            Ok(false) // outside the display reads as paper
        }
    }
}
#[cfg(feature = "image")]
impl CanvasRaster for SpectrumPixelCanvas<'_> {}

#[cfg(all(test, feature = "image", feature = "spectrum48"))]
mod _test {
    use super::*;
    use crate::{ComputerSpectrum48 as S, SpectrumColor as Color};
    use devela::{CanvasRasterExt, pos, region};

    const ATTR: SpectrumAttribute = SpectrumAttribute::new(Color::White, Color::Black);

    #[test]
    fn pixels_and_layout() {
        for (column, y) in [(0, 0), (31, 191), (5, 77), (17, 130)] {
            let offset = SpectrumPixelCanvas::offset(column, y);
            assert_eq!(Some(offset as u16), S::bitmap_offset(column, y));
        }
        let mut screen = [0; 6912];
        let mut canvas = SpectrumPixelCanvas::new(&mut screen);
        canvas.attrs().fill(ATTR);
        let Ok(()) = canvas.canvas_set_color(pos![200, 100], true);
        let Ok(()) = canvas.canvas_set_color(pos![256, 0], true); // outside
        assert_eq!(canvas.canvas_get_color(pos![200, 100]), Ok(true));
        assert_eq!(canvas.canvas_get_color(pos![0, 1]), Ok(false));
        canvas.set_cell(32, 0, [0xFF; 8]); // outside
        let mut line = [[0; 3]; 256];
        assert!(S::screen_line_rgb8(&screen, 100, false, &mut line));
        for (x, color) in line.into_iter().enumerate() {
            assert_eq!(color == Color::White.to_rgb8(false), x == 200);
        }
        assert_eq!(screen[..6144].iter().map(|b| b.count_ones()).sum::<u32>(), 1);
    }

    #[test]
    fn regions_agree_with_pixels() {
        let regions = [
            region!(0, 0, 256, 192),
            region!(3, 5, 2, 9),
            region!(6, 60, 11, 10),
            region!(8, 0, 8, 1),
            region!(250, 180, 100, 100),
            region!(256, 0, 1, 1),
            region!(9, 9, 0, 4),
            region!(3, 200, 4, 4),
        ];
        for region in regions {
            let (mut a, mut b) = ([0x5A; 6912], [0x5A; 6912]);
            for ink in [true, false] {
                let Ok(()) = SpectrumPixelCanvas::new(&mut a).canvas_fill_region(region, ink);
                let mut canvas = SpectrumPixelCanvas::new(&mut b);
                for y in region.y()..region.y() + region.h() {
                    for x in region.x()..region.x() + region.w() {
                        let Ok(()) = canvas.canvas_set_color(pos![x, y], ink);
                    }
                }
                assert_eq!(a, b, "{region:?}");
            }
        }
        let mut screen = [0; 6912];
        let mut canvas = SpectrumPixelCanvas::new(&mut screen);
        let Ok(()) = canvas.canvas_draw_line(pos![0, 0], pos![191, 191], true);
        assert!((0..192).all(|i| canvas.get(i, i) == Some(true)));
    }

    #[test]
    fn dither_mixes_in_proportion() {
        let ink = |lines: [u8; 8]| lines.iter().map(|b| b.count_ones()).sum::<u32>();
        // a flat cell: 4 pixels of ink for each step
        for level in 0..=255_u8 {
            let (color, lines) = SpectrumPixelCanvas::dither([level; 4]);
            assert_eq!(u32::from(level), u32::from(color) * 16 + ink(lines) / 4);
        }
        // steep cells keep the direction, and leave out what is over or under
        let (color, lines) = SpectrumPixelCanvas::dither([0, 200, 0, 200]);
        assert_eq!((color, lines.map(|l| l & 0xE1)), (6, [1; 8]));
    }

    #[test]
    fn levels_visit_corners_and_cells_in_order() {
        let mut screen = [0; 6912];
        let (mut corners, mut cells) = (0_u16, 0_u16);
        let level = |column: u8, row: u8| (column * 3).wrapping_add(row * 4) + 20;
        SpectrumPixelCanvas::new(&mut screen).paint_levels(
            |column, row| {
                corners += 1;
                level(column, row)
            },
            |column, row, color| {
                assert_eq!(cells, u16::from(row) * 32 + u16::from(column));
                cells += 1;
                SpectrumAttribute::from_u8(color)
            },
        );
        assert_eq!((corners, cells), (825, 768));
        // each cell gets its own corners
        let mut expected = [0; 6912];
        SpectrumPixelCanvas::new(&mut expected).paint_cells(|x, y| {
            let corners = [level(x, y), level(x + 1, y), level(x, y + 1), level(x + 1, y + 1)];
            let (color, lines) = SpectrumPixelCanvas::dither(corners);
            (lines, SpectrumAttribute::from_u8(color))
        });
        assert_eq!(screen, expected);
    }
}
